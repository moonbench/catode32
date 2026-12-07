//! Keeping two pets on a playdate in the same room over a link that loses
//! frames.
//!
//! Each pet keeps a count of the room moves made during the visit and
//! sends its room and that count with every `vst ` (see
//! [`crate::social_msg::encode_vst`]), which repeats as a heartbeat. The
//! pet that moved last has the higher count and the other follows it. If
//! both move at once the counts tie, and the inviter's room wins. Since
//! the state keeps coming, a lost frame, or a pet sitting in a menu while
//! the other moved, only delays the follow; the pets can't end up apart.
//!
//! Pure, so it's tested on the host.

use crate::scene::SceneId;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct RoomSync {
    /// The room our pet is in, or was last in while it's in a menu.
    room: Option<SceneId>,
    /// Room moves so far this visit, wrapping. Following the peer adopts
    /// its count rather than adding one.
    moves: u8,
    /// What the peer last said.
    peer_room: Option<SceneId>,
    peer_moves: u8,
}

impl RoomSync {
    /// Our room and move count, to send.
    pub fn state(&self) -> (Option<SceneId>, u8) {
        (self.room, self.moves)
    }

    /// The room the peer last said it was in.
    pub fn peer_room(&self) -> Option<SceneId> {
        self.peer_room
    }

    /// Our pet entered `room`.
    pub fn entered(&mut self, room: SceneId) {
        if self.room == Some(room) {
            // Back from a menu: not a move.
            return;
        }
        self.room = Some(room);
        let following = self.peer_room == Some(room) && self.moves == self.peer_moves;
        if !following {
            self.moves = self.moves.wrapping_add(1);
        }
    }

    /// The peer says it's in `room` after `moves` moves. Returns the room
    /// our pet should go to, again on every call until it's there.
    /// `peer_leads_ties`: the peer is the inviter.
    pub fn heard(&mut self, room: SceneId, moves: u8, peer_leads_ties: bool) -> Option<SceneId> {
        self.peer_room = Some(room);
        self.peer_moves = moves;
        let ahead = moves.wrapping_sub(self.moves) as i8;
        if ahead < 0 || (ahead == 0 && !peer_leads_ties) {
            // We lead; the peer follows us.
            return None;
        }
        self.moves = moves;
        (self.room != Some(room)).then_some(room)
    }
}
