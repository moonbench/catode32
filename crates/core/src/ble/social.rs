//! Pet-to-pet social on the BLE thread. A session runs in one of two
//! modes:
//!
//! * **Broadcast**, for finding other pets and inviting them: a passive
//!   scanner and a non-connectable advertiser side by side (see
//!   [`super::social_wire`] for the air format). Nothing is acknowledged,
//!   so what's sent this way either repeats (hellos, invites) or has a
//!   fallback (see the social scene's handshake).
//! * **Link**, for a playdate: the two pets connect and every frame goes
//!   over an L2CAP channel, which the radio acknowledges and resends, so
//!   nothing is lost while the link holds. The inviter connects (central);
//!   the invitee waits for it (peripheral), advertising connectable in the
//!   meantime, saying it's waiting, which also tells an inviter that
//!   missed the answer that it was yes. A dropped link reconnects; the visit's
//!   own silence timeout ends it if the peer is really gone. Scanning and
//!   advertising stop while linked, so pets outside the playdate aren't
//!   heard and don't hear us.
//!
//! The game thread never blocks on it. It posts frames into a shared
//! [`Outbox`], reads received frames from a small inbox and says which
//! link it wants ([`set_link`]); the session moves frames on and off the
//! air in whichever mode that calls for.

use core::cell::{Cell, RefCell};
use core::pin::pin;
use core::sync::atomic::{AtomicBool, Ordering};

use bt_hci::cmd::le::{
    LeAddDeviceToFilterAcceptList, LeClearFilterAcceptList, LeCreateConn, LeSetAdvData, LeSetScanParams,
    LeSetScanResponseData,
};
use bt_hci::controller::{ControllerCmdAsync, ControllerCmdSync};
use bt_hci::param::{FilterDuplicates, LeAdvEventKind, LeAdvReportsIter};
use embassy_futures::select::{select, select3, Either};
use embassy_sync::{
    blocking_mutex::{raw::CriticalSectionRawMutex, Mutex},
    signal::Signal,
};
use embassy_time::{Duration, Instant, Timer};
use heapless::Deque;
use trouble_host::prelude::*;

use crate::social_msg::TAG_VWAIT;

use super::social_wire::{
    decode_adv, dest_id, encode_adv, encode_connectable_adv, link_carries, BleAddr, Dedup, InFrame, LinkRole, LinkTarget, OutFrame, Outbox,
    Queued, ADV_MAX, BROADCAST, FRAME_MAX,
};

/// Received frames held until the game reads them; past this the oldest is
/// dropped. Holds a whole room of the host's plants (a seed and up to 8
/// plant frames) arriving while the guest is between rooms.
pub const INBOX_CAPACITY: usize = 16;

/// Advertising interval while a frame is on the air. Under 100 ms needs a
/// BT 5 controller, which all our chips have.
const ADV_MIN_MS: u64 = 40;
const ADV_MAX_MS: u64 = 50;
/// How long each frame stays on the air: about five advertising events
/// for a state frame, eight for an event.
const STATE_DWELL_MS: u64 = 250;
const EVENT_DWELL_MS: u64 = 400;
/// How long the last frame keeps repeating once there's nothing new, so a
/// pet that missed it still hears it.
const LINGER_MS: u64 = 1_000;

/// The L2CAP service playdate links open (in the dynamic range).
const LINK_SPSM: u16 = 0x00C1;
/// Largest frame on a link: one app frame. 23 is also L2CAP's minimum.
const LINK_MTU: u16 = FRAME_MAX as u16;
/// Link timing: a frame waits at most one interval to go out. The link
/// counts as lost after the supervision timeout without hearing the peer.
const LINK_INTERVAL_MIN_MS: u64 = 30;
const LINK_INTERVAL_MAX_MS: u64 = 50;
const LINK_SUPERVISION_MS: u64 = 4_000;
/// How long one connection attempt scans for the peer before starting
/// over.
const CONNECT_TRY_MS: u64 = 5_000;
/// After the last frame is handed to the radio, how long a hang-up or
/// stop waits for it to be delivered (a few connection intervals).
const LINK_SETTLE_MS: u64 = 300;
/// Longest a hang-up waits for queued frames (a goodbye) to go out.
const LINK_FLUSH_MS: u64 = 1_000;

/// How a session scans. One scan window listens on one advertising
/// channel; the share of time listening trades power for how likely each
/// frame is caught.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct ScanTiming {
    pub window_ms: u16,
    pub interval_ms: u16,
}

/// Social menu and the debug screen: catch nearly every frame.
pub const INTERACTIVE: ScanTiming = ScanTiming { window_ms: 60, interval_ms: 120 };
/// Pets idling Outside or in the Treehouse: listen a fifth of the time,
/// enough to hear a neighbour's call most times.
pub const PASSIVE: ScanTiming = ScanTiming { window_ms: 60, interval_ms: 300 };

pub struct SocialConfig {
    /// Our static random address; see [`super::static_address`].
    pub address: BleAddr,
    pub scan: ScanTiming,
    /// The playdate link to keep up from the start, if any.
    pub link: Option<LinkTarget>,
}

// --- Shared with the game loop -----------------------------------------

static OUTBOX: Mutex<CriticalSectionRawMutex, RefCell<Outbox>> = Mutex::new(RefCell::new(Outbox::new()));
static OUT_WAKE: Signal<CriticalSectionRawMutex, ()> = Signal::new();
static INBOX: Mutex<CriticalSectionRawMutex, RefCell<Deque<InFrame, INBOX_CAPACITY>>> =
    Mutex::new(RefCell::new(Deque::new()));
static SCAN: Mutex<CriticalSectionRawMutex, Cell<ScanTiming>> = Mutex::new(Cell::new(INTERACTIVE));
static SCAN_CHANGED: Signal<CriticalSectionRawMutex, ()> = Signal::new();
static LINK: Mutex<CriticalSectionRawMutex, Cell<Option<LinkTarget>>> = Mutex::new(Cell::new(None));
static LINK_CHANGED: Signal<CriticalSectionRawMutex, ()> = Signal::new();
/// The playdate link is connected and its channel open.
static LINK_UP: AtomicBool = AtomicBool::new(false);
/// A frame is being sent (its dwell, or its delivery on a link, isn't
/// over).
static ON_AIR: AtomicBool = AtomicBool::new(false);

/// Queue an event frame (sent in order).
pub fn post_event(frame: OutFrame) {
    OUTBOX.lock(|o| o.borrow_mut().push_event(frame));
    OUT_WAKE.signal(());
}

/// Set the latest-wins frame for `slot`, replacing one not yet sent.
pub fn post_state(slot: usize, frame: OutFrame) {
    OUTBOX.lock(|o| o.borrow_mut().set_state(slot, frame));
    OUT_WAKE.signal(());
}

/// The oldest received frame, if any.
pub fn recv() -> Option<InFrame> {
    INBOX.lock(|q| q.borrow_mut().pop_front())
}

/// Change how the session scans while broadcasting.
pub fn set_scan(timing: ScanTiming) {
    SCAN.lock(|s| s.set(timing));
    SCAN_CHANGED.signal(());
}

/// Keep up a playdate link to this peer, or (`None`) go back to
/// broadcasting once queued frames have gone out.
pub fn set_link(target: Option<LinkTarget>) {
    LINK.lock(|l| l.set(target));
    LINK_CHANGED.signal(());
}

/// The playdate link is up.
pub fn link_up() -> bool {
    LINK_UP.load(Ordering::Acquire)
}

/// Everything posted has finished going out.
pub fn is_idle() -> bool {
    !ON_AIR.load(Ordering::Acquire) && OUTBOX.lock(|o| o.borrow().is_empty())
}

/// Forget queued and received frames. Called around each session so a
/// new one never sends or delivers stale traffic.
pub(super) fn reset() {
    OUTBOX.lock(|o| o.borrow_mut().clear());
    INBOX.lock(|q| q.borrow_mut().clear());
    ON_AIR.store(false, Ordering::Release);
    LINK_UP.store(false, Ordering::Release);
    LINK.lock(|l| l.set(None));
    OUT_WAKE.reset();
    SCAN_CHANGED.reset();
    LINK_CHANGED.reset();
}

fn push_inbox(frame: InFrame) {
    INBOX.lock(|q| {
        let mut q = q.borrow_mut();
        if q.is_full() {
            q.pop_front();
        }
        let _ = q.push_back(frame);
    });
}

fn take_next() -> Option<(OutFrame, Queued)> {
    OUTBOX.lock(|o| o.borrow_mut().take_next())
}

// --- The session ---------------------------------------------------------

type Pool = DefaultPacketPool;

/// Run until `stop` fires or the host fails. The caller drops the
/// controller afterwards, which powers the radio down.
pub(super) async fn session<C>(controller: C, config: &SocialConfig, stop: &Signal<CriticalSectionRawMutex, ()>)
where
    C: Controller
        + ControllerCmdSync<LeSetScanParams>
        + ControllerCmdSync<LeSetAdvData>
        + ControllerCmdSync<LeSetScanResponseData>
        + ControllerCmdSync<LeClearFilterAcceptList>
        + ControllerCmdSync<LeAddDeviceToFilterAcceptList>
        + ControllerCmdAsync<LeCreateConn>,
{
    SCAN.lock(|s| s.set(config.scan));
    LINK.lock(|l| l.set(config.link));
    // One connection (the playdate), and channel storage for its L2CAP
    // channel plus one more while a dropped one is torn down.
    let mut resources: HostResources<C, Pool, 1, 2, 1, 0> = HostResources::new();
    let stack = trouble_host::new(controller, &mut resources)
        .set_random_address(Address::random(config.address))
        .register_l2cap_spsm(LINK_SPSM)
        .build();
    let mut runner = stack.runner();
    let receiver = Receiver {
        own: config.address,
        own_id: dest_id(&config.address),
        dedup: RefCell::new(Dedup::new()),
    };

    // A host error ends the session rather than restarting the runner: a
    // restart resets the controller while the scanner, advertiser and
    // link still think they're running.
    let run = async {
        if let Err(e) = runner.run_with_handler(&receiver).await {
            println!("[BLE] social host error: {:?}", e);
        }
    };
    let modes = async {
        loop {
            LINK_CHANGED.reset();
            match LINK.lock(Cell::get) {
                None => {
                    select(broadcast(&stack), LINK_CHANGED.wait()).await;
                }
                Some(target) => {
                    let mut link = pin!(link(&stack, target));
                    loop {
                        select(link.as_mut(), LINK_CHANGED.wait()).await;
                        if LINK.lock(Cell::get) != Some(target) {
                            break;
                        }
                    }
                    // Let what's queued (a goodbye) reach the peer before
                    // hanging up, which dropping the link does.
                    select(link.as_mut(), flushed()).await;
                    LINK_UP.store(false, Ordering::Release);
                }
            }
        }
    };
    select3(run, modes, stop.wait()).await;
}

/// Wait until everything queued has gone out, or [`LINK_FLUSH_MS`].
async fn flushed() {
    let idle = async {
        while !is_idle() {
            Timer::after_millis(20).await;
        }
    };
    select(idle, Timer::after_millis(LINK_FLUSH_MS)).await;
}

// --- Broadcast mode ------------------------------------------------------

async fn broadcast<C>(stack: &Stack<'_, C, Pool>)
where
    C: Controller
        + ControllerCmdSync<LeSetScanParams>
        + ControllerCmdSync<LeSetAdvData>
        + ControllerCmdSync<LeSetScanResponseData>,
{
    select(scan_loop(stack), advertise_loop(stack)).await;
}

async fn scan_loop<C>(stack: &Stack<'_, C, Pool>)
where
    C: Controller + ControllerCmdSync<LeSetScanParams>,
{
    let mut scanner = Scanner::new(stack.central());
    loop {
        SCAN_CHANGED.reset();
        let timing = SCAN.lock(Cell::get);
        let config = ScanConfig {
            active: false,
            interval: Duration::from_millis(timing.interval_ms.into()),
            window: Duration::from_millis(timing.window_ms.into()),
            // Off, or the controller would report each pet only once and
            // hide every frame after its first.
            filter_duplicates: FilterDuplicates::Disabled,
            ..Default::default()
        };
        match scanner.scan(&config).await {
            // Scanning lasts while the session handle lives; dropping it
            // stops the scan so it can restart with new timing.
            Ok(_session) => SCAN_CHANGED.wait().await,
            Err(e) => {
                // Sending still works; there is just nothing to hear.
                println!("[BLE] social scan failed: {:?}", e);
                core::future::pending::<()>().await;
            }
        }
    }
}

async fn advertise_loop<C>(stack: &Stack<'_, C, Pool>)
where
    C: Controller + ControllerCmdSync<LeSetAdvData> + ControllerCmdSync<LeSetScanResponseData>,
{
    let mut peripheral = stack.peripheral();
    let params = adv_params();
    // Start mid-range so a quick restart doesn't repeat sequence numbers
    // the other pets still remember.
    let mut seq = Instant::now().as_ticks() as u8;
    let mut advertiser = None;
    let mut linger_until = None;
    ON_AIR.store(false, Ordering::Release);
    // Let the scanner go first: every scan start clears the controller's
    // filter accept list, which is safest while nothing advertises.
    Timer::after_millis(20).await;
    loop {
        let Some((frame, queued)) = take_next() else {
            ON_AIR.store(false, Ordering::Release);
            // Nothing new to say: keep repeating the last frame for a
            // little while (a pet that missed it gets another chance;
            // the rest drop the repeats), then stop advertising, which
            // dropping the advertiser does, until the game posts more.
            if advertiser.is_some() {
                let until = *linger_until.get_or_insert(Instant::now() + Duration::from_millis(LINGER_MS));
                if let Either::First(()) = select(OUT_WAKE.wait(), Timer::at(until)).await {
                    continue;
                }
            }
            advertiser = None;
            linger_until = None;
            OUT_WAKE.wait().await;
            continue;
        };
        linger_until = None;
        ON_AIR.store(true, Ordering::Release);
        if !put_on_air(&mut peripheral, &params, &mut advertiser, &mut seq, &frame).await {
            Timer::after_millis(500).await;
            continue;
        }
        let dwell = Duration::from_millis(match queued {
            Queued::Event => EVENT_DWELL_MS,
            Queued::State(_) => STATE_DWELL_MS,
        });
        let mut until = Instant::now() + dwell;
        // Wait out the dwell. A newer value of the same state replaces
        // this one on the air straight away rather than queueing behind
        // it; anything else waits its turn.
        while let Either::Second(()) = select(Timer::at(until), OUT_WAKE.wait()).await {
            let Queued::State(slot) = queued else {
                continue;
            };
            let Some(newer) = OUTBOX.lock(|o| o.borrow_mut().take_state(slot)) else {
                continue;
            };
            if !put_on_air(&mut peripheral, &params, &mut advertiser, &mut seq, &newer).await {
                break;
            }
            until = Instant::now() + dwell;
        }
    }
}

fn adv_params() -> AdvertisementParameters {
    AdvertisementParameters {
        interval_min: Duration::from_millis(ADV_MIN_MS),
        interval_max: Duration::from_millis(ADV_MAX_MS),
        ..Default::default()
    }
}

/// Advertise `frame` under a fresh sequence number: swapped into the
/// running advertisement in place (it takes effect at the next advertising
/// event), or starting one. False if the controller refused.
async fn put_on_air<'s, C>(
    peripheral: &mut Peripheral<'s, C, Pool>,
    params: &AdvertisementParameters,
    advertiser: &mut Option<Advertiser<'s, C, Pool>>,
    seq: &mut u8,
    frame: &OutFrame,
) -> bool
where
    C: Controller + ControllerCmdSync<LeSetAdvData> + ControllerCmdSync<LeSetScanResponseData>,
{
    *seq = seq.wrapping_add(1);
    let mut buf = [0u8; ADV_MAX];
    let len = encode_adv(*seq, frame, &mut buf);
    let data = Advertisement::NonconnectableNonscannableUndirected { adv_data: &buf[..len] };
    let sent = if advertiser.is_some() {
        peripheral.update_adv_data(data).await
    } else {
        peripheral.advertise(params, data).await.map(|a| *advertiser = Some(a))
    };
    if let Err(e) = sent {
        println!("[BLE] social advertising failed: {:?}", e);
        *advertiser = None;
        return false;
    }
    true
}

/// Turns advertising reports into inbox frames.
struct Receiver {
    own: BleAddr,
    own_id: u16,
    dedup: RefCell<Dedup>,
}

impl EventHandler for Receiver {
    fn on_adv_reports(&self, reports: LeAdvReportsIter) {
        for report in reports.flatten() {
            // Plain broadcasts, and an invitee waiting for its link
            // (connectable, carrying its answer).
            if !matches!(report.event_kind, LeAdvEventKind::AdvNonconnInd | LeAdvEventKind::AdvInd) {
                continue;
            }
            let mut from = [0u8; 6];
            from.copy_from_slice(report.addr.raw());
            if from == self.own {
                continue;
            }
            let Some(decoded) = decode_adv(report.data) else {
                continue;
            };
            if decoded.dest != BROADCAST && decoded.dest != self.own_id {
                continue;
            }
            if !self.dedup.borrow_mut().is_new(&from, decoded.seq) {
                continue;
            }
            if let Some(frame) = InFrame::new(from, report.rssi, decoded.frame) {
                push_inbox(frame);
            }
        }
    }
}

// --- Link mode -----------------------------------------------------------

/// Keep a link to `target` up and move frames over it. Never returns:
/// a lost link reconnects.
async fn link<C>(stack: &Stack<'_, C, Pool>, target: LinkTarget)
where
    C: Controller
        + ControllerCmdSync<LeSetAdvData>
        + ControllerCmdSync<LeSetScanResponseData>
        + ControllerCmdSync<LeClearFilterAcceptList>
        + ControllerCmdSync<LeAddDeviceToFilterAcceptList>
        + ControllerCmdAsync<LeCreateConn>,
{
    let config = L2capChannelConfig { mtu: Some(LINK_MTU), ..Default::default() };
    loop {
        let conn = match target.role {
            LinkRole::Central => connect_to(stack, target.peer).await,
            LinkRole::Peripheral => wait_for_central(stack, target.peer).await,
        };
        println!("[BLE] linked to peer");
        let channel = match target.role {
            LinkRole::Central => open_channel(stack, &conn, &config).await,
            LinkRole::Peripheral => {
                let listener = L2capChannel::listen(stack, &conn);
                match select(listener.accept(&config), Timer::after_millis(CONNECT_TRY_MS)).await {
                    Either::First(Ok(channel)) => Some(channel),
                    Either::First(Err(e)) => {
                        println!("[BLE] link channel refused: {:?}", e);
                        None
                    }
                    Either::Second(()) => {
                        println!("[BLE] no link channel opened; hanging up");
                        None
                    }
                }
            }
        };
        if let Some(channel) = channel {
            LINK_UP.store(true, Ordering::Release);
            pump(stack, &conn, channel, target.peer).await;
            LINK_UP.store(false, Ordering::Release);
        }
        // Dropping the connection hangs up if it's still up.
        drop(conn);
        println!("[BLE] link lost; reconnecting");
        Timer::after_millis(200).await;
    }
}

/// As the inviter: connect to the invitee, retrying until it answers.
async fn connect_to<'s, C>(stack: &'s Stack<'_, C, Pool>, peer: BleAddr) -> Connection<'s, Pool>
where
    C: Controller
        + ControllerCmdSync<LeClearFilterAcceptList>
        + ControllerCmdSync<LeAddDeviceToFilterAcceptList>
        + ControllerCmdAsync<LeCreateConn>,
{
    let mut central = stack.central();
    let peers = [Address::random(peer)];
    let config = ConnectConfig {
        scan_config: ScanConfig {
            active: false,
            filter_accept_list: &peers,
            interval: Duration::from_millis(60),
            window: Duration::from_millis(60),
            ..Default::default()
        },
        connect_params: RequestedConnParams {
            min_connection_interval: Duration::from_millis(LINK_INTERVAL_MIN_MS),
            max_connection_interval: Duration::from_millis(LINK_INTERVAL_MAX_MS),
            max_latency: 0,
            supervision_timeout: Duration::from_millis(LINK_SUPERVISION_MS),
            ..Default::default()
        },
    };
    loop {
        // Dropping an attempt that timed out cancels it.
        match select(central.connect(&config), Timer::after_millis(CONNECT_TRY_MS)).await {
            Either::First(Ok(conn)) => return conn,
            Either::First(Err(e)) => {
                println!("[BLE] link connect failed: {:?}", e);
                Timer::after_millis(500).await;
            }
            Either::Second(()) => {}
        }
    }
}

/// As the inviter: open the channel. The invitee may not be listening the
/// instant the link comes up, so a refusal is retried for a little while.
async fn open_channel<'s, C: Controller>(
    stack: &'s Stack<'_, C, Pool>,
    conn: &Connection<'s, Pool>,
    config: &L2capChannelConfig,
) -> Option<L2capChannel<'s, Pool>> {
    for _ in 0..20 {
        if !conn.is_connected() {
            return None;
        }
        match select(L2capChannel::create(stack, conn, LINK_SPSM, config), Timer::after_millis(2_000)).await {
            Either::First(Ok(channel)) => return Some(channel),
            Either::First(Err(e)) => println!("[BLE] link channel failed: {:?}", e),
            Either::Second(()) => {}
        }
        Timer::after_millis(100).await;
    }
    None
}

/// As the invitee: advertise connectable until someone connects,
/// saying we're waiting for it ([`TAG_VWAIT`]), which an inviter that
/// missed our `vok` takes as the answer. Queued frames stay queued and
/// go over the link once it's up.
async fn wait_for_central<'s, C>(stack: &'s Stack<'_, C, Pool>, peer: BleAddr) -> Connection<'s, Pool>
where
    C: Controller + ControllerCmdSync<LeSetAdvData> + ControllerCmdSync<LeSetScanResponseData>,
{
    let mut peripheral = stack.peripheral();
    let params = adv_params();
    let frame = OutFrame::new(dest_id(&peer), &TAG_VWAIT).expect("tag fits");
    let mut buf = [0u8; ADV_MAX];
    // One number for the whole wait: the inviter takes it once.
    let len = encode_connectable_adv(Instant::now().as_ticks() as u8, &frame, &mut buf).expect("tag fits");
    loop {
        let data = Advertisement::ConnectableScannableUndirected { adv_data: &buf[..len], scan_data: &[] };
        let advertiser = match peripheral.advertise(&params, data).await {
            Ok(a) => a,
            Err(e) => {
                println!("[BLE] link advertising failed: {:?}", e);
                Timer::after_millis(500).await;
                continue;
            }
        };
        // Who connected isn't checked by address: the controller may
        // report the inviter's differently from its advertisements. The
        // inviter only connects to us, and only our firmware opens the
        // link's channel, which `link` requires within a few seconds;
        // anyone else is hung up on then.
        match advertiser.accept().await {
            Ok(conn) => {
                let from = conn.peer_address();
                if from.addr.raw() != peer {
                    println!(
                        "[BLE] link from {:02x?} ({:?}), invited {:02x?}",
                        from.addr.raw(),
                        from.kind,
                        peer
                    );
                }
                return conn;
            }
            Err(e) => println!("[BLE] link advertising stopped: {:?}", e),
        }
    }
}

/// Move frames both ways until the link drops.
async fn pump<C: Controller>(
    stack: &Stack<'_, C, Pool>,
    conn: &Connection<'_, Pool>,
    channel: L2capChannel<'_, Pool>,
    peer: BleAddr,
) {
    let (mut writer, mut reader) = channel.split();
    let send = async {
        loop {
            let Some((frame, _)) = take_next() else {
                // Stay "on the air" a moment after the last send, so a
                // hang-up or stop gives the radio time to deliver it.
                if ON_AIR.load(Ordering::Acquire) {
                    if let Either::Second(()) = select(OUT_WAKE.wait(), Timer::after_millis(LINK_SETTLE_MS)).await {
                        ON_AIR.store(false, Ordering::Release);
                    }
                    continue;
                }
                OUT_WAKE.wait().await;
                continue;
            };
            if !link_carries(frame.dest, &peer) {
                continue;
            }
            ON_AIR.store(true, Ordering::Release);
            if let Err(e) = writer.send(stack, frame.bytes()).await {
                println!("[BLE] link send failed: {:?}", e);
                return;
            }
        }
    };
    let receive = async {
        let mut buf = [0u8; LINK_MTU as usize];
        loop {
            match reader.receive(stack, &mut buf).await {
                Ok(n) => {
                    if let Some(frame) = InFrame::new(peer, 0, &buf[..n]) {
                        push_inbox(frame);
                    }
                }
                Err(e) => {
                    println!("[BLE] link receive failed: {:?}", e);
                    return;
                }
            }
        }
    };
    let hung_up = async {
        loop {
            if let ConnectionEvent::Disconnected { reason } = conn.next().await {
                println!("[BLE] link disconnected: {:?}", reason);
                return;
            }
        }
    };
    select3(send, receive, hung_up).await;
    ON_AIR.store(false, Ordering::Release);
}
