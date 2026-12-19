//! Games between the two players on a playdate: each plays on their own
//! device, over the playdate's link.
//!
//! A match starts with an invite (`vgi `) and its answer (`vga `). Then the
//! two sides trade *messages*: a move, a "ready for the next round", or a
//! game's own (Hide & Seek's answers, Scratch's table after a shot). A
//! message goes out as one or more `vgm ` frames, numbered in order, and
//! the other side says how far it has got with `vgk `. The link is
//! reliable while it holds, but it can drop and reconnect, so [`Link`]
//! keeps the oldest unanswered message going out again until it is
//! acknowledged, and ignores ones it already has. `vgq ` ends the match.
//!
//! Both devices hold the same board and apply the same moves. Each keeps
//! itself as the player and the other as "the pet", so the games' drawing
//! and rules stay as they are. Pure, so it's tested on the host.

use heapless::{Deque, Vec};

use crate::{
    scene::SceneId,
    social_msg::{self, MsgPart, QuitReason, VGM_PART_MAX},
    t,
};

/// A game two players can play against each other.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Game {
    TicTacToe,
    Reversi,
    Purrimeter,
    HideSeek,
    Scratch,
}

impl Game {
    /// In the order the Games menu lists them.
    pub const ALL: [Game; 5] = [Game::Scratch, Game::TicTacToe, Game::Reversi, Game::HideSeek, Game::Purrimeter];

    /// Its byte in a `vgi `. Append-only.
    pub fn to_wire(self) -> u8 {
        match self {
            Game::TicTacToe => 0,
            Game::Reversi => 1,
            Game::Purrimeter => 2,
            Game::HideSeek => 3,
            Game::Scratch => 4,
        }
    }

    /// `None` for a game this firmware doesn't know (a later one's).
    pub fn from_wire(b: u8) -> Option<Game> {
        Some(match b {
            0 => Game::TicTacToe,
            1 => Game::Reversi,
            2 => Game::Purrimeter,
            3 => Game::HideSeek,
            4 => Game::Scratch,
            _ => return None,
        })
    }

    pub fn scene(self) -> SceneId {
        match self {
            Game::TicTacToe => SceneId::TicTacToe,
            Game::Reversi => SceneId::Reversi,
            Game::Purrimeter => SceneId::Purrimeter,
            Game::HideSeek => SceneId::HideSeek,
            Game::Scratch => SceneId::Scratch,
        }
    }

    /// The name the Games menu shows.
    pub fn name(self) -> &'static str {
        match self {
            Game::TicTacToe => t!("TicTacToe"),
            Game::Reversi => t!("Reversi"),
            Game::Purrimeter => t!("Purrimeter"),
            Game::HideSeek => t!("Hide & Seek"),
            // Untranslated, as in the Games menu: t!("Scratch") is the verb.
            Game::Scratch => "Scratch",
        }
    }
}

/// A match between the two players.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Match {
    /// Picked by the inviter. Frames about another match are ignored.
    pub id: u8,
    pub game: Game,
    /// This side sent the invite.
    pub i_invited: bool,
    /// What both sides deal from (Scratch's rack).
    pub seed: u32,
}

impl Match {
    /// Whether this side goes first in `round` (counting from 0): the
    /// inviter in the first, then turn about.
    pub fn i_start(&self, round: u32) -> bool {
        (round % 2 == 0) == self.i_invited
    }

    /// A seed for `round`, the same on both sides and never zero (the
    /// game rng is xorshift).
    pub fn round_seed(&self, round: u32) -> u32 {
        let mut x = self.seed ^ round.wrapping_mul(0x9E37_79B9);
        x ^= x >> 16;
        x = x.wrapping_mul(0x85EB_CA6B);
        x ^= x >> 13;
        if x == 0 { 0x1234_5678 } else { x }
    }
}

/// Longest message: Scratch's table after a shot.
pub const MSG_MAX: usize = 96;
const MAX_PARTS: usize = MSG_MAX.div_ceil(VGM_PART_MAX);
const _: () = assert!(MAX_PARTS <= 15);
pub type Msg = Vec<u8, MSG_MAX>;

/// A message's first byte says what it is. The games use their own kinds
/// from [`MSG_GAME`] up.
pub const MSG_READY: u8 = 0;
pub const MSG_GAME: u8 = 0x10;

/// "Ready to start round `round`".
pub fn ready_msg(round: u32) -> [u8; 2] {
    [MSG_READY, round as u8]
}

/// The round in a ready message.
pub fn decode_ready(msg: &[u8]) -> Option<u32> {
    match msg {
        [MSG_READY, round, ..] => Some(*round as u32),
        _ => None,
    }
}

/// The oldest unacknowledged message goes out again this often.
pub const RESEND_S: f32 = 1.0;
/// How often each side says how far it has got even with nothing new, so
/// a side that has left the match finds out.
pub const HEARTBEAT_S: f32 = 2.0;
/// Messages waiting to go out at once, the one on the air included.
const OUT_QUEUE: usize = 4;

/// Something the other side sent.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Event {
    Message(Msg),
    Quit(QuitReason),
}

/// Messages in order, both ways, for one match. Frames to send go to
/// `tx`.
pub struct Link {
    id: u8,
    /// Sent but not yet acknowledged, oldest first.
    out: Deque<Msg, OUT_QUEUE>,
    /// The sequence number of `out`'s front.
    out_seq: u16,
    resend_in: f32,
    /// The sequence number we expect from the other side next.
    in_seq: u16,
    /// Parts of message `in_seq` so far.
    parts: [Vec<u8, VGM_PART_MAX>; MAX_PARTS],
    got: u16,
    heartbeat_in: f32,
}

impl Link {
    pub fn new(id: u8) -> Self {
        Self {
            id,
            out: Deque::new(),
            out_seq: 0,
            resend_in: RESEND_S,
            in_seq: 0,
            parts: Default::default(),
            got: 0,
            heartbeat_in: HEARTBEAT_S,
        }
    }

    pub fn id(&self) -> u8 {
        self.id
    }

    /// Messages not yet acknowledged.
    pub fn unacked(&self) -> usize {
        self.out.len()
    }

    /// Queue `msg`. It goes out straight away when nothing is ahead of it.
    /// False if the queue is full or the message too long.
    pub fn send(&mut self, msg: &[u8], tx: &mut impl FnMut(&[u8])) -> bool {
        let Ok(m) = Msg::from_slice(msg) else {
            return false;
        };
        if msg.is_empty() || self.out.push_back(m).is_err() {
            return false;
        }
        if self.out.len() == 1 {
            self.transmit_front(tx);
        }
        true
    }

    /// Every frame: resend what's unanswered, and the heartbeat.
    pub fn tick(&mut self, dt: f32, tx: &mut impl FnMut(&[u8])) {
        self.resend_in -= dt;
        if !self.out.is_empty() && self.resend_in <= 0.0 {
            self.transmit_front(tx);
        }
        self.heartbeat_in -= dt;
        if self.heartbeat_in <= 0.0 {
            self.ack(tx);
        }
    }

    /// A frame from the other side. Returns what it completed, if
    /// anything; frames about another match, or that aren't match frames,
    /// are ignored.
    pub fn receive(&mut self, data: &[u8], tx: &mut impl FnMut(&[u8])) -> Option<Event> {
        if let Some(part) = social_msg::decode_vgm(data) {
            return self.receive_part(part, tx);
        }
        if let Some((id, next)) = social_msg::decode_vgk(data) {
            if id == self.id {
                self.acked(next, tx);
            }
            return None;
        }
        match social_msg::decode_vgq(data) {
            Some((id, reason)) if id == self.id => Some(Event::Quit(reason)),
            _ => None,
        }
    }

    fn receive_part(&mut self, part: MsgPart, tx: &mut impl FnMut(&[u8])) -> Option<Event> {
        if part.id != self.id {
            return None;
        }
        if part.seq != self.in_seq {
            // One we already have, resent because our ack went missing:
            // say again how far we are.
            if (self.in_seq.wrapping_sub(part.seq) as i16) > 0 {
                self.ack(tx);
            }
            return None;
        }
        let (index, count) = (part.index as usize, part.count as usize);
        if count > MAX_PARTS {
            return None;
        }
        self.parts[index] = part.bytes;
        self.got |= 1 << index;
        if self.got != (1u16 << count) - 1 {
            return None;
        }
        let mut msg = Msg::new();
        for p in self.parts[..count].iter() {
            if msg.extend_from_slice(p).is_err() {
                break;
            }
        }
        self.got = 0;
        self.in_seq = self.in_seq.wrapping_add(1);
        self.ack(tx);
        Some(Event::Message(msg))
    }

    /// The other side expects `next`: everything before it arrived.
    fn acked(&mut self, next: u16, tx: &mut impl FnMut(&[u8])) {
        let mut moved = false;
        while !self.out.is_empty() && (next.wrapping_sub(self.out_seq) as i16) > 0 {
            self.out.pop_front();
            self.out_seq = self.out_seq.wrapping_add(1);
            moved = true;
        }
        if moved && !self.out.is_empty() {
            self.transmit_front(tx);
        }
    }

    fn ack(&mut self, tx: &mut impl FnMut(&[u8])) {
        self.heartbeat_in = HEARTBEAT_S;
        tx(&social_msg::encode_vgk(self.id, self.in_seq));
    }

    fn transmit_front(&mut self, tx: &mut impl FnMut(&[u8])) {
        self.resend_in = RESEND_S;
        let Some(msg) = self.out.front() else {
            return;
        };
        let count = msg.len().div_ceil(VGM_PART_MAX);
        for (i, chunk) in msg.chunks(VGM_PART_MAX).enumerate() {
            let part = MsgPart {
                id: self.id,
                seq: self.out_seq,
                index: i as u8,
                count: count as u8,
                bytes: Vec::from_slice(chunk).unwrap_or_default(),
            };
            tx(&social_msg::encode_vgm(&part));
        }
    }
}

/// Starting the next round once both players are ready for it.
#[derive(Clone, Copy, Default, Debug)]
pub struct ReadyGate {
    mine: Option<u8>,
    theirs: Option<u8>,
}

impl ReadyGate {
    /// We're ready for `round`.
    pub fn mine(&mut self, round: u32) {
        self.mine = Some(round as u8);
    }

    /// The other side is ready for `round`.
    pub fn theirs(&mut self, round: u32) {
        self.theirs = Some(round as u8);
    }

    /// We said we're ready for `round` and are waiting on the other side.
    pub fn waiting(&self, round: u32) -> bool {
        self.mine == Some(round as u8) && self.theirs != Some(round as u8)
    }

    /// Both are ready for `round`: start it (true once).
    pub fn go(&mut self, round: u32) -> bool {
        let r = Some(round as u8);
        if self.mine == r && self.theirs == r {
            self.mine = None;
            true
        } else {
            false
        }
    }
}
