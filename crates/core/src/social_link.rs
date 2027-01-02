//! Pet-to-pet links: which scenes want to hear other pets, and sending and
//! receiving app frames ([`crate::social_msg`]) over Bluetooth LE.
//!
//! Scenes start and stop *sessions*, and a visit counts as one for as long
//! as it lasts; [`tick`] (every frame) brings the BLE social session up or
//! down to match, and picks how hard it listens: [`Listen::Interactive`]
//! while the Social menu, a playdate or the debug screen is open,
//! [`Listen::Passive`] otherwise (a pet idling Outside). Sleep suspends it
//! all so the chip can light-sleep.
//!
//! Sending never blocks: frames are queued for the BLE thread, which
//! advertises each one for a short while, or during a visit sends it over
//! a link to the peer that the radio acknowledges and resends (see
//! [`crate::ble::social`]). Frames are addressed by the peer's air address
//! ([`PeerAddr`]), which comes from the chip; friendships are kept by
//! [`PetId`](crate::social_msg::PetId), which comes from the cat's genome
//! and which the named frames carry.
//!
//! Only boards with the `ble` capability have this module.

use core::cell::Cell;

use heapless::Vec;

use crate::{
    ble::{
        self,
        social::{self, ScanTiming, SocialConfig},
        social_wire::{dest_id, LinkRole, LinkTarget, OutFrame, BROADCAST, FRAME_MAX},
        Status,
    },
    context::{GameContext, VisitRole},
    platform::{rng::device_id, time, watchdog},
    social_msg::{encode_empty, vst_stopped, PetId, TAG_HELLO, TAG_VBYE, TAG_VENV, TAG_VER, TAG_VST, VST_BODY_LEN},
};

pub use crate::ble::social_wire::BleAddr as PeerAddr;

/// Received frames held between reads; see [`drain`].
pub const INBOX_CAPACITY: usize = social::INBOX_CAPACITY;

/// One received frame. The payload's first 4 bytes are the message tag
/// (e.g. `b"vst "`); the rest is the message-specific binary body.
pub struct InboxItem {
    pub src: PeerAddr,
    pub rssi: i8,
    pub data: Vec<u8, FRAME_MAX>,
}

/// How hard a session listens.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Listen {
    /// Social menu, playdates, the debug screen: catch nearly everything.
    Interactive,
    /// Hearing the neighbours from Outside or the Treehouse.
    Passive,
}

/// Sessions and the BLE social session's state. Lives on [`GameContext`].
#[derive(Clone, Default, Debug)]
pub struct SocialSessions {
    interactive: u8,
    passive: u8,
    /// Asleep: nothing listens until [`resume_after_sleep`].
    suspended: bool,
    /// We started the BLE session that's running (as opposed to the
    /// Remote).
    owns_ble: bool,
    /// The scan timing the running session was last given.
    scan: Option<ScanTiming>,
    /// The playdate link the running session was last given.
    link: Option<LinkTarget>,
    /// When we first wanted to stop, while a goodbye was still on the air.
    stop_wanted_at: Option<u64>,
    /// After a failed start, don't retry before this time.
    retry_at: u64,
    /// The last `vst ` sent during a visit and when, repeated while the
    /// game is somewhere that doesn't send its own (a menu).
    last_vst: Cell<Option<[u8; 4 + VST_BODY_LEN]>>,
    vst_sent_at: Cell<u64>,
}

/// How long a stop waits for queued frames (a `vbye`) to finish their
/// time on the air.
const STOP_GRACE_MS: u64 = 1_000;
/// During a visit, the last `vst ` is repeated once this long passes
/// without a fresh one: the peer keeps seeing our pet (standing, in its
/// room) and the visit stays alive while we're in a menu. Location scenes
/// send more often than this.
const KEEPALIVE_MS: u64 = 1_500;
/// How long a playdate goes without hearing anything from the other pet
/// before it's taken to be gone and the visit ends. The peer sends its
/// state at least every 1.5 s, so this is a real silence, not a few
/// missed frames.
pub const VISIT_SILENCE_S: f32 = 10.0;
/// Wait before retrying after the radio failed to start.
const RETRY_MS: u64 = 5_000;
/// Longest sleep entry waits for the radio to wind down.
const SUSPEND_WAIT_MS: u64 = 1_500;

/// This pet's lasting identity: its genome.
pub fn own_pet_id(ctx: &GameContext) -> PetId {
    crate::social_msg::pet_id(ctx.pet_seed)
}

/// This pet's air address (the same static address the Remote uses).
pub fn own_addr() -> PeerAddr {
    ble::static_address(device_id())
}

/// Want pet-to-pet traffic. Scenes call this on `enter` and
/// [`stop_session`] on `exit`. A visit needs neither (see [`wanted`]).
pub fn start_session(ctx: &mut GameContext, listen: Listen) {
    let s = &mut ctx.social;
    match listen {
        Listen::Interactive => s.interactive = s.interactive.saturating_add(1),
        Listen::Passive => s.passive = s.passive.saturating_add(1),
    }
}

pub fn stop_session(ctx: &mut GameContext, listen: Listen) {
    let s = &mut ctx.social;
    let count = match listen {
        Listen::Interactive => &mut s.interactive,
        Listen::Passive => &mut s.passive,
    };
    if *count == 0 {
        warn!(Social, "unbalanced stop_session");
        return;
    }
    *count -= 1;
}

/// Some scene or visit wants to hear other pets, and we aren't asleep. A
/// visit wants it by being there, so its end always lets the radio go.
pub fn wanted(ctx: &GameContext) -> bool {
    let s = &ctx.social;
    (s.interactive > 0 || s.passive > 0 || ctx.visit.is_some()) && !s.suspended
}

/// The Bluetooth session running (or starting, or stopping) is ours, not
/// the Remote's.
pub fn holds_bluetooth(ctx: &GameContext) -> bool {
    ctx.social.owns_ble
}

/// The social session is up and listening.
pub fn is_active(ctx: &GameContext) -> bool {
    ctx.social.owns_ble && ble::status() == Status::Social
}

fn scan_timing(ctx: &GameContext) -> ScanTiming {
    if ctx.social.interactive > 0 || ctx.visit.is_some() {
        social::INTERACTIVE
    } else {
        social::PASSIVE
    }
}

/// Bring the BLE social session up or down to match what's wanted. Call
/// once per frame from the game loop.
pub fn tick(ctx: &mut GameContext) {
    let status = ble::status();
    let now = time::now_ms();
    if ctx.social.owns_ble && status == Status::Off {
        ctx.social.owns_ble = false;
        ctx.social.scan = None;
        ctx.social.link = None;
    }

    if !wanted(ctx) {
        if ctx.social.owns_ble && matches!(status, Status::Social | Status::Failed) {
            // Let a goodbye finish its time on the air first.
            let since = *ctx.social.stop_wanted_at.get_or_insert(now);
            if social::is_idle() || now.saturating_sub(since) >= STOP_GRACE_MS || status == Status::Failed {
                ble::stop();
                ctx.social.stop_wanted_at = None;
            }
        }
        return;
    }
    ctx.social.stop_wanted_at = None;
    keep_visit_alive(ctx, now);

    let timing = scan_timing(ctx);
    let link = wanted_link(ctx);
    match status {
        // Wi-Fi (a scan, the scanner tool) has the radio to itself.
        Status::Off if ctx.radio_users == 0 && now >= ctx.social.retry_at => {
            ble::start_social(SocialConfig { address: own_addr(), scan: timing, link });
            ctx.social.owns_ble = true;
            ctx.social.scan = Some(timing);
            ctx.social.link = link;
        }
        Status::Social if ctx.social.owns_ble => {
            if ctx.social.scan != Some(timing) {
                social::set_scan(timing);
                ctx.social.scan = Some(timing);
            }
            if ctx.social.link != link {
                social::set_link(link);
                ctx.social.link = link;
            }
        }
        Status::Failed if ctx.social.owns_ble => {
            warn!(Social, "radio failed to start; retrying later");
            ble::stop();
            ctx.social.retry_at = now + RETRY_MS;
        }
        // Starting, or the Remote has the radio.
        _ => {}
    }
}

fn keep_visit_alive(ctx: &GameContext, now: u64) {
    let Some(visit) = ctx.visit.as_ref() else {
        return;
    };
    if now.saturating_sub(ctx.social.vst_sent_at.get()) < KEEPALIVE_MS {
        return;
    }
    if let Some(frame) = ctx.social.last_vst.get().as_ref().and_then(|f| vst_stopped(f)) {
        send_to(ctx, visit.peer_addr, &frame);
    }
}

/// During a visit, a link to the peer; the inviter connects.
fn wanted_link(ctx: &GameContext) -> Option<LinkTarget> {
    ctx.visit.as_ref().map(|v| LinkTarget {
        peer: v.peer_addr,
        role: match v.role {
            VisitRole::Inviter => LinkRole::Central,
            VisitRole::Invitee => LinkRole::Peripheral,
        },
    })
}

/// The playdate link is connected.
pub fn link_up(ctx: &GameContext) -> bool {
    is_active(ctx) && social::link_up()
}

/// Stop the social session now and wait for the radio to be free, e.g.
/// before a Wi-Fi scan. Frames already queued (a `vok`, a goodbye) get
/// their time on the air first. [`tick`] brings it back while it's still
/// wanted.
pub fn pause_for_radio(ctx: &mut GameContext) {
    if !ctx.social.owns_ble {
        return;
    }
    let deadline = time::now_ms() + STOP_GRACE_MS;
    while ble::status() == Status::Social && !social::is_idle() && time::now_ms() < deadline {
        watchdog::feed();
        time::delay(time::Duration::from_millis(10));
    }
    ble::stop_and_wait(SUSPEND_WAIT_MS);
    ctx.social.owns_ble = false;
    ctx.social.scan = None;
    ctx.social.link = None;
}

/// Called as the screen goes off. Ends any visit (telling the peer) and
/// powers the radio down so the chip can light-sleep; nothing reads
/// incoming frames while asleep anyway. Scenes keep their sessions, and
/// [`resume_after_sleep`] lets [`tick`] bring the radio back for them.
pub fn suspend_for_sleep(ctx: &mut GameContext) {
    end_visit(ctx, true);
    ctx.social.suspended = true;
    pause_for_radio(ctx);
}

pub fn resume_after_sleep(ctx: &mut GameContext) {
    ctx.social.suspended = false;
}

/// Send `data` to every pet in range. Dropped unless the session is up.
pub fn send_broadcast(ctx: &GameContext, data: &[u8]) {
    post(ctx, BROADCAST, data);
}

/// Send `data` to one pet. Dropped unless the session is up.
pub fn send_to(ctx: &GameContext, peer: PeerAddr, data: &[u8]) {
    post(ctx, dest_id(&peer), data);
}

fn post(ctx: &GameContext, dest: u16, data: &[u8]) {
    if !is_active(ctx) {
        return;
    }
    let Some(frame) = OutFrame::new(dest, data) else {
        warn!(Social, "frame too long: {} bytes", data.len());
        return;
    };
    // Presence and position only matter as their latest value; those ride
    // in state slots so they can't back up behind each other.
    match data.get(..4) {
        Some(tag) if tag == TAG_HELLO => social::post_state(0, frame),
        Some(tag) if tag == TAG_VST => {
            social::post_state(1, frame);
            ctx.social.last_vst.set(data.try_into().ok());
            ctx.social.vst_sent_at.set(time::now_ms());
        }
        Some(tag) if tag == TAG_VENV => social::post_state(2, frame),
        Some(tag) if tag == TAG_VER => social::post_state(3, frame),
        _ => social::post_event(frame),
    }
}

/// Every frame received since the last call, oldest first.
pub fn drain() -> Vec<InboxItem, INBOX_CAPACITY> {
    let mut out = Vec::new();
    while let Some(frame) = social::recv() {
        let mut data = Vec::new();
        let _ = data.extend_from_slice(frame.bytes());
        if out.push(InboxItem { src: frame.from, rssi: frame.rssi, data }).is_err() {
            break;
        }
    }
    out
}

/// End the current visit, if any, optionally telling the peer.
pub fn end_visit(ctx: &mut GameContext, notify_peer: bool) {
    let Some(mut visit) = ctx.visit.take() else {
        return;
    };
    log!(Social, "playdate over after {:.0} s ({})", visit.play_time, if notify_peer { "we ended it" } else { "they left, or went quiet" });
    ctx.social.last_vst.set(None);
    // As the guest: our own world comes back. Either way the guest
    // walks home, and then each pet is in its own room again.
    if let Some(guest) = visit.guest.take() {
        crate::visit_world::finish_guest(ctx, guest);
    }
    ctx.trip = Some(crate::scenes::travel_scene::Trip { home: true, then: ctx.last_main_scene });
    ctx.pending_scene = Some(crate::scene::SceneId::Travel);
    // Remember how long we played together so the pets grow familiar.
    ctx.record_visit_end(&visit);
    if notify_peer {
        send_to(ctx, visit.peer_addr, &encode_empty(TAG_VBYE));
    }
}
