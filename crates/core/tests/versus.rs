//! Games between players on a playdate: the match frames, and messages
//! getting through in order, once each, over a link that can lose frames.

#![cfg(feature = "desktop")]

use catode32_core::{
    social_msg::{
        decode_vga, decode_vgi, decode_vgq, encode_vga, encode_vgi, encode_vgq, match_frame_id, QuitReason, FRAME_MAX,
    },
    versus::{decode_ready, ready_msg, Event, Game, Link, Match, ReadyGate, MSG_MAX},
};

type Wire = Vec<Vec<u8>>;

fn tx(wire: &mut Wire) -> impl FnMut(&[u8]) + '_ {
    |f: &[u8]| {
        assert!(f.len() <= FRAME_MAX, "frame of {} bytes", f.len());
        wire.push(f.to_vec());
    }
}

/// Hand everything on `wire` to `to`, returning the messages it completed.
fn deliver(wire: &mut Wire, to: &mut Link, back: &mut Wire) -> Vec<Vec<u8>> {
    let mut got = Vec::new();
    for f in wire.drain(..) {
        if let Some(Event::Message(m)) = to.receive(&f, &mut tx(back)) {
            got.push(m.to_vec());
        }
    }
    got
}

#[test]
fn invite_answer_and_quit_frames_round_trip() {
    let f = encode_vgi(7, Game::Reversi.to_wire(), 0xDEAD_BEEF);
    assert_eq!(decode_vgi(&f), Some((7, Game::Reversi.to_wire(), 0xDEAD_BEEF)));
    assert_eq!(decode_vga(&encode_vga(7, true)), Some((7, true)));
    assert_eq!(decode_vgq(&encode_vgq(7, QuitReason::NotHere)), Some((7, QuitReason::NotHere)));
    assert_eq!(match_frame_id(&encode_vga(9, false)), Some(9));
    assert_eq!(match_frame_id(&f), None, "an invite isn't about a running match");
    for g in Game::ALL {
        assert_eq!(Game::from_wire(g.to_wire()), Some(g));
    }
    assert_eq!(Game::from_wire(200), None);
}

#[test]
fn the_two_sides_take_turns_starting_rounds() {
    let mine = Match { id: 1, game: Game::TicTacToe, i_invited: true, seed: 5 };
    let theirs = Match { i_invited: false, ..mine };
    for round in 0..6 {
        assert_ne!(mine.i_start(round), theirs.i_start(round));
        assert_eq!(mine.round_seed(round), theirs.round_seed(round));
        assert_ne!(mine.round_seed(round), 0);
    }
    assert!(mine.i_start(0), "the inviter starts the first round");
}

#[test]
fn messages_arrive_in_order_once_each_even_when_frames_are_lost() {
    let (mut a, mut b) = (Link::new(3), Link::new(3));
    let (mut ab, mut ba): (Wire, Wire) = (Vec::new(), Vec::new());
    let long: Vec<u8> = (0..MSG_MAX as u8).collect();

    assert!(a.send(&[0x10, 1], &mut tx(&mut ab)));
    assert!(a.send(&long, &mut tx(&mut ab)), "a message over several frames");
    assert!(a.send(&[0x10, 3], &mut tx(&mut ab)));

    // The first try is lost on the air.
    ab.clear();
    assert!(deliver(&mut ab, &mut b, &mut ba).is_empty());

    let mut got = Vec::new();
    for step in 0..20 {
        a.tick(0.5, &mut tx(&mut ab));
        b.tick(0.5, &mut tx(&mut ba));
        if step == 3 {
            // An ack is lost too, so a message is sent twice.
            ba.clear();
        }
        got.extend(deliver(&mut ab, &mut b, &mut ba));
        deliver(&mut ba, &mut a, &mut ab);
    }
    assert_eq!(got, vec![vec![0x10, 1], long, vec![0x10, 3]]);
    assert_eq!(a.unacked(), 0);
}

#[test]
fn frames_about_another_match_are_ignored() {
    let (mut a, mut b) = (Link::new(1), Link::new(2));
    let (mut ab, mut ba): (Wire, Wire) = (Vec::new(), Vec::new());
    a.send(&[0x10], &mut tx(&mut ab));
    assert!(deliver(&mut ab, &mut b, &mut ba).is_empty());
    assert!(b.receive(&encode_vgq(1, QuitReason::Left), &mut tx(&mut ba)).is_none());
    assert_eq!(b.receive(&encode_vgq(2, QuitReason::Left), &mut tx(&mut ba)), Some(Event::Quit(QuitReason::Left)));
}

#[test]
fn a_round_starts_once_both_are_ready() {
    assert_eq!(decode_ready(&ready_msg(4)), Some(4));
    let mut gate = ReadyGate::default();
    gate.theirs(1);
    assert!(!gate.go(1), "only they are ready");
    gate.mine(1);
    assert!(!gate.waiting(1));
    assert!(gate.go(1));
    assert!(!gate.go(1), "once");
    gate.mine(2);
    assert!(gate.waiting(2));
}
