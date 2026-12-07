//! Two pets on a playdate end up in the same room, whatever order their
//! room messages arrive in, and however many are lost.

use catode32_core::{room_sync::RoomSync, scene::SceneId};

use SceneId::{Bedroom, Garage, Inside, Kitchen, Outside};

/// The two sides of a visit.
struct Visit {
    inviter: RoomSync,
    invitee: RoomSync,
}

impl Visit {
    /// Both start in the living room, as a visit does.
    fn new() -> Self {
        let mut v = Self { inviter: RoomSync::default(), invitee: RoomSync::default() };
        v.inviter.entered(Inside);
        v.invitee.entered(Inside);
        v.exchange();
        v
    }

    /// The inviter's state reaches the invitee; it goes where it's told.
    fn to_invitee(&mut self) {
        let (room, moves) = self.inviter.state();
        if let Some(go) = self.invitee.heard(room.unwrap(), moves, true) {
            self.invitee.entered(go);
        }
    }

    fn to_inviter(&mut self) {
        let (room, moves) = self.invitee.state();
        if let Some(go) = self.inviter.heard(room.unwrap(), moves, false) {
            self.inviter.entered(go);
        }
    }

    /// One heartbeat each way, until they settle.
    fn exchange(&mut self) {
        for _ in 0..4 {
            self.to_invitee();
            self.to_inviter();
        }
    }

    fn rooms(&self) -> (SceneId, SceneId) {
        (self.inviter.state().0.unwrap(), self.invitee.state().0.unwrap())
    }
}

#[test]
fn a_pet_follows_the_other_into_a_room() {
    let mut v = Visit::new();
    v.invitee.entered(Kitchen);
    v.exchange();
    assert_eq!(v.rooms(), (Kitchen, Kitchen));
    v.inviter.entered(Garage);
    v.exchange();
    assert_eq!(v.rooms(), (Garage, Garage));
}

#[test]
fn moving_at_the_same_time_ends_in_the_inviters_room() {
    for invitee_hears_first in [false, true] {
        let mut v = Visit::new();
        v.inviter.entered(Outside);
        v.invitee.entered(Kitchen);
        if invitee_hears_first {
            v.to_invitee();
            v.to_inviter();
        } else {
            v.to_inviter();
            v.to_invitee();
        }
        v.exchange();
        assert_eq!(v.rooms(), (Outside, Outside));
    }
}

#[test]
fn lost_messages_only_delay_the_follow() {
    let mut v = Visit::new();
    v.inviter.entered(Outside);
    // Nothing gets through for a while; meanwhile the invitee moves too,
    // after the inviter did.
    v.invitee.entered(Kitchen);
    v.invitee.entered(Bedroom);
    v.exchange();
    // The invitee moved last.
    assert_eq!(v.rooms(), (Bedroom, Bedroom));
}

#[test]
fn coming_back_from_a_menu_is_not_a_move() {
    let mut v = Visit::new();
    v.inviter.entered(Kitchen);
    // The invitee was in a menu and comes back to the room it was in
    // before it heard about the move.
    v.invitee.entered(Inside);
    v.exchange();
    assert_eq!(v.rooms(), (Kitchen, Kitchen));
}

#[test]
fn the_follow_is_asked_for_until_it_happens() {
    let mut v = Visit::new();
    v.inviter.entered(Garage);
    let (room, moves) = v.inviter.state();
    // The scene change didn't happen (say a fade was already running).
    assert_eq!(v.invitee.heard(room.unwrap(), moves, true), Some(Garage));
    assert_eq!(v.invitee.heard(room.unwrap(), moves, true), Some(Garage));
    v.invitee.entered(Garage);
    assert_eq!(v.invitee.heard(room.unwrap(), moves, true), None);
    // Arriving by following isn't a move of its own.
    assert_eq!(v.invitee.state().1, moves);
}

#[test]
fn the_move_count_wraps() {
    let mut v = Visit::new();
    let rooms = [Kitchen, Garage, Outside, Bedroom];
    for i in 0..600 {
        let room = rooms[i % rooms.len()];
        if i % 3 == 0 {
            v.invitee.entered(room);
        } else {
            v.inviter.entered(room);
        }
        v.exchange();
        assert_eq!(v.rooms(), (room, room), "move {i}");
    }
}
