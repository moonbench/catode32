//! Air format and queueing for pet-to-pet social over Bluetooth LE. Pure,
//! so it is tested on the host.
//!
//! Outside a playdate, every pet passively scans, and sends one app frame
//! (see [`crate::social_msg`]) at a time in a non-connectable legacy
//! advertisement. (During a playdate the two pets connect instead; see
//! [`super::social`].) The frame rides in one manufacturer-specific AD
//! structure with the testing company id `0xFFFF`:
//!
//! ```text
//! [len][0xFF][0xFF 0xFF][PROTO][seq][dest lo][dest hi][frame: up to 23 bytes]
//! ```
//!
//! That fills the 31-byte legacy advertisement exactly at the largest frame.
//! There are no acks or retries: each frame is simply repeated for a short
//! dwell so a duty-cycled scanner on the other side very likely catches
//! it, and what's sent this way is built to survive a miss.
//!
//! - `seq` increments per frame, so receivers drop the repeats ([`Dedup`]).
//! - `dest` is [`dest_id`] of the receiver's address, or [`BROADCAST`].
//!   Receivers drop frames addressed to someone else.
//! - The sender is whoever's address the advertisement came from.

use heapless::Deque;

/// The air address of a pet: its static random BLE address, as the six
/// bytes go over the air (least significant first).
pub type BleAddr = [u8; 6];

/// Bluetooth SIG "reserved for testing" company id.
pub const COMPANY_ID: u16 = 0xFFFF;
/// Catode32 social, version 1. A frame with any other value is ignored, so
/// a future format can change everything after it.
pub const PROTO: u8 = 0xC1;
/// Longest app frame: what is left of a legacy advertisement.
pub const FRAME_MAX: usize = 23;
/// A legacy advertisement's data.
pub const ADV_MAX: usize = 31;
/// `dest` for frames meant for everyone nearby.
pub const BROADCAST: u16 = 0xFFFF;
/// Bytes before the frame in the AD payload: proto, seq, dest.
const HEADER: usize = 4;
/// AD type for manufacturer-specific data.
const AD_MANUFACTURER: u8 = 0xFF;

/// The short id frames are addressed to: the low (random) bytes of the
/// address. Never [`BROADCAST`], so a unicast can't be mistaken for one.
pub fn dest_id(addr: &BleAddr) -> u16 {
    match u16::from_le_bytes([addr[0], addr[1]]) {
        BROADCAST => BROADCAST - 1,
        id => id,
    }
}

/// Which end of a playdate link a pet is.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum LinkRole {
    /// The inviter: it connects.
    Central,
    /// The invitee: it waits to be connected to.
    Peripheral,
}

/// A playdate link to keep up: with whom, and which end we are.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct LinkTarget {
    pub peer: BleAddr,
    pub role: LinkRole,
}

/// Whether a frame for `dest` goes over a link to `peer`: frames for
/// everyone (a vocalization) do, and so do frames for the peer. Others
/// were meant for a pet we aren't linked to.
pub fn link_carries(dest: u16, peer: &BleAddr) -> bool {
    dest == BROADCAST || dest == dest_id(peer)
}

/// One app frame waiting to go out.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct OutFrame {
    pub dest: u16,
    len: u8,
    data: [u8; FRAME_MAX],
}

impl OutFrame {
    /// `None` if `bytes` is empty or longer than [`FRAME_MAX`].
    pub fn new(dest: u16, bytes: &[u8]) -> Option<Self> {
        if bytes.is_empty() || bytes.len() > FRAME_MAX {
            return None;
        }
        let mut data = [0; FRAME_MAX];
        data[..bytes.len()].copy_from_slice(bytes);
        Some(Self { dest, len: bytes.len() as u8, data })
    }

    pub fn bytes(&self) -> &[u8] {
        &self.data[..self.len as usize]
    }
}

/// One app frame received from another pet.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct InFrame {
    pub from: BleAddr,
    pub rssi: i8,
    len: u8,
    data: [u8; FRAME_MAX],
}

impl InFrame {
    /// `None` if `bytes` is empty or longer than [`FRAME_MAX`].
    pub fn new(from: BleAddr, rssi: i8, bytes: &[u8]) -> Option<Self> {
        if bytes.is_empty() || bytes.len() > FRAME_MAX {
            return None;
        }
        let mut data = [0; FRAME_MAX];
        data[..bytes.len()].copy_from_slice(bytes);
        Some(Self { from, rssi, len: bytes.len() as u8, data })
    }

    pub fn bytes(&self) -> &[u8] {
        &self.data[..self.len as usize]
    }
}

/// Write the advertisement for `frame` into `out`; returns its length.
pub fn encode_adv(seq: u8, frame: &OutFrame, out: &mut [u8; ADV_MAX]) -> usize {
    let body = frame.bytes();
    // AD length counts the type byte and everything after it.
    let ad_len = 1 + 2 + HEADER + body.len();
    let [company_lo, company_hi] = COMPANY_ID.to_le_bytes();
    let [dest_lo, dest_hi] = frame.dest.to_le_bytes();
    let head = [ad_len as u8, AD_MANUFACTURER, company_lo, company_hi, PROTO, seq, dest_lo, dest_hi];
    out[..head.len()].copy_from_slice(&head);
    out[head.len()..head.len() + body.len()].copy_from_slice(body);
    1 + ad_len
}

/// The Flags AD a connectable advertisement must start with: LE General
/// Discoverable, BR/EDR not supported.
pub const CONNECTABLE_FLAGS: [u8; 3] = [2, 0x01, 0x06];

/// [`encode_adv`] for a connectable advertisement, which must lead with
/// [`CONNECTABLE_FLAGS`]. `None` if the frame doesn't fit alongside them.
pub fn encode_connectable_adv(seq: u8, frame: &OutFrame, out: &mut [u8; ADV_MAX]) -> Option<usize> {
    let mut ours = [0u8; ADV_MAX];
    let len = encode_adv(seq, frame, &mut ours);
    let total = CONNECTABLE_FLAGS.len() + len;
    if total > ADV_MAX {
        return None;
    }
    out[..CONNECTABLE_FLAGS.len()].copy_from_slice(&CONNECTABLE_FLAGS);
    out[CONNECTABLE_FLAGS.len()..total].copy_from_slice(&ours[..len]);
    Some(total)
}

/// A social frame found in an advertisement.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Decoded<'a> {
    pub seq: u8,
    pub dest: u16,
    pub frame: &'a [u8],
}

/// Find a social frame in advertisement data, which may hold other AD
/// structures too. `None` for anything that isn't ours.
pub fn decode_adv(data: &[u8]) -> Option<Decoded<'_>> {
    let mut rest = data;
    while let Some((&len, tail)) = rest.split_first() {
        let len = len as usize;
        if len == 0 || len > tail.len() {
            return None;
        }
        let (ad, next) = tail.split_at(len);
        rest = next;
        // ad = [type, company lo, company hi, proto, seq, dest lo, dest hi, frame...]
        if ad[0] != AD_MANUFACTURER || ad.len() < 1 + 2 + HEADER + 1 {
            continue;
        }
        if u16::from_le_bytes([ad[1], ad[2]]) != COMPANY_ID || ad[3] != PROTO {
            continue;
        }
        let frame = &ad[7..];
        if frame.len() > FRAME_MAX {
            continue;
        }
        return Some(Decoded { seq: ad[4], dest: u16::from_le_bytes([ad[5], ad[6]]), frame });
    }
    None
}

/// Outgoing events (greetings, invites, behavior changes, a room's plants
/// for a guest) waiting their turn. Past this the oldest is dropped. Holds
/// a whole plant reply (a seed and up to 8 plant frames) with room to
/// spare.
pub const EVENT_QUEUE: usize = 16;
/// Latest-wins frames: presence/hello, visitor position, environment,
/// playdate version. A newer one replaces an unsent older one in the same
/// slot.
pub const STATE_SLOTS: usize = 4;

/// What [`Outbox::take_next`] handed out.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Queued {
    Event,
    /// The latest value of a state slot.
    State(usize),
}

/// What to advertise next. Events go out in order; state frames only ever
/// send their newest value, so a fast-moving pet can't back the queue up.
/// After an event, a waiting state frame gets the next turn, so a burst of
/// events can't starve the visitor's position.
pub struct Outbox {
    events: Deque<OutFrame, EVENT_QUEUE>,
    state: [Option<OutFrame>; STATE_SLOTS],
    next_slot: usize,
    last_was_event: bool,
}

impl Outbox {
    pub const fn new() -> Self {
        Self { events: Deque::new(), state: [None; STATE_SLOTS], next_slot: 0, last_was_event: false }
    }

    pub fn push_event(&mut self, frame: OutFrame) {
        if self.events.is_full() {
            self.events.pop_front();
        }
        let _ = self.events.push_back(frame);
    }

    /// Replace the unsent frame in `slot` (taken modulo [`STATE_SLOTS`]).
    pub fn set_state(&mut self, slot: usize, frame: OutFrame) {
        self.state[slot % STATE_SLOTS] = Some(frame);
    }

    /// The next frame to advertise, and what it is.
    pub fn take_next(&mut self) -> Option<(OutFrame, Queued)> {
        if self.last_was_event {
            if let Some((slot, f)) = self.take_any_state() {
                self.last_was_event = false;
                return Some((f, Queued::State(slot)));
            }
        }
        if let Some(f) = self.events.pop_front() {
            self.last_was_event = true;
            return Some((f, Queued::Event));
        }
        self.last_was_event = false;
        self.take_any_state().map(|(slot, f)| (f, Queued::State(slot)))
    }

    /// A newer value for `slot`, posted since its last one was taken.
    /// It replaces the one on the air right away: an old position is
    /// worth nothing once a newer one exists.
    pub fn take_state(&mut self, slot: usize) -> Option<OutFrame> {
        self.state[slot % STATE_SLOTS].take()
    }

    fn take_any_state(&mut self) -> Option<(usize, OutFrame)> {
        for i in 0..STATE_SLOTS {
            let slot = (self.next_slot + i) % STATE_SLOTS;
            if let Some(f) = self.state[slot].take() {
                self.next_slot = (slot + 1) % STATE_SLOTS;
                return Some((slot, f));
            }
        }
        None
    }

    pub fn is_empty(&self) -> bool {
        self.events.is_empty() && self.state.iter().all(Option::is_none)
    }

    pub fn clear(&mut self) {
        *self = Self::new();
    }
}

impl Default for Outbox {
    fn default() -> Self {
        Self::new()
    }
}

/// Peers whose recent sequence numbers are remembered.
pub const DEDUP_PEERS: usize = 8;
/// Recent sequence numbers remembered per peer. More than one, so an
/// older frame's repeats arriving late are still recognised.
const DEDUP_SEQS: usize = 4;

#[derive(Clone, Copy)]
struct Seen {
    addr: BleAddr,
    seqs: [u8; DEDUP_SEQS],
    filled: u8,
    next: u8,
    used: u32,
}

/// Drops the repeats of a frame: each one is advertised several times, and
/// a scanner may hear any number of them.
pub struct Dedup {
    peers: [Option<Seen>; DEDUP_PEERS],
    clock: u32,
}

impl Dedup {
    pub const fn new() -> Self {
        Self { peers: [None; DEDUP_PEERS], clock: 0 }
    }

    /// True the first time `(addr, seq)` is seen recently. Remembers it.
    pub fn is_new(&mut self, addr: &BleAddr, seq: u8) -> bool {
        self.clock = self.clock.wrapping_add(1);
        let clock = self.clock;
        if let Some(peer) = self.peers.iter_mut().flatten().find(|p| p.addr == *addr) {
            peer.used = clock;
            if peer.seqs[..peer.filled as usize].contains(&seq) {
                return false;
            }
            peer.seqs[peer.next as usize] = seq;
            peer.next = (peer.next + 1) % DEDUP_SEQS as u8;
            peer.filled = (peer.filled + 1).min(DEDUP_SEQS as u8);
            return true;
        }
        // A new peer takes a free slot, or the least recently heard one.
        let slot = self
            .peers
            .iter()
            .position(Option::is_none)
            .unwrap_or_else(|| {
                (0..DEDUP_PEERS)
                    .max_by_key(|&i| self.peers[i].map_or(0, |p| clock.wrapping_sub(p.used)))
                    .unwrap_or(0)
            });
        let mut seqs = [0; DEDUP_SEQS];
        seqs[0] = seq;
        self.peers[slot] = Some(Seen { addr: *addr, seqs, filled: 1, next: 1, used: clock });
        true
    }

    pub fn clear(&mut self) {
        *self = Self::new();
    }
}

impl Default for Dedup {
    fn default() -> Self {
        Self::new()
    }
}
