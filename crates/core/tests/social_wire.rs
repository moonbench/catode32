//! The Bluetooth air format for pet-to-pet social, and the queueing and
//! de-duplication around it. Timing on the air is checked on hardware.

#![cfg(feature = "desktop")]

use catode32_core::ble::social_wire::{
    decode_adv, dest_id, encode_adv, encode_connectable_adv, link_carries, Dedup, InFrame, OutFrame, Outbox, ADV_MAX, BROADCAST, DEDUP_PEERS,
    Queued, EVENT_QUEUE, FRAME_MAX,
};

fn frame(dest: u16, bytes: &[u8]) -> OutFrame {
    OutFrame::new(dest, bytes).expect("frame fits")
}

#[test]
fn advertisement_round_trips() {
    let f = frame(0x1234, b"vst \x01\x02\x03\x04\x05");
    let mut buf = [0u8; ADV_MAX];
    let n = encode_adv(7, &f, &mut buf);
    let d = decode_adv(&buf[..n]).expect("ours");
    assert_eq!(d.seq, 7);
    assert_eq!(d.dest, 0x1234);
    assert_eq!(d.frame, f.bytes());
}

#[test]
fn largest_frame_fills_a_legacy_advertisement() {
    let f = frame(BROADCAST, &[0xAB; FRAME_MAX]);
    let mut buf = [0u8; ADV_MAX];
    assert_eq!(encode_adv(0, &f, &mut buf), ADV_MAX);
    assert_eq!(decode_adv(&buf).unwrap().frame, &[0xAB; FRAME_MAX][..]);
}

#[test]
fn frames_must_be_non_empty_and_fit() {
    assert!(OutFrame::new(BROADCAST, &[]).is_none());
    assert!(OutFrame::new(BROADCAST, &[0; FRAME_MAX + 1]).is_none());
    assert!(InFrame::new([0; 6], -40, &[0; FRAME_MAX + 1]).is_none());
}

#[test]
fn found_among_other_ad_structures() {
    let f = frame(BROADCAST, b"voc \x02");
    let mut ours = [0u8; ADV_MAX];
    let n = encode_adv(3, &f, &mut ours);
    // Flags, then a name, then ours.
    let mut data = vec![0x02, 0x01, 0x06, 0x04, 0x09, b'c', b'a', b't'];
    data.extend_from_slice(&ours[..n]);
    assert_eq!(decode_adv(&data).unwrap().frame, f.bytes());
}

#[test]
fn other_advertisers_are_ignored() {
    // Someone else's manufacturer data (Apple's company id).
    assert!(decode_adv(&[0x06, 0xFF, 0x4C, 0x00, 0x01, 0x02, 0x03]).is_none());
    // Testing company id, but not our protocol byte.
    assert!(decode_adv(&[0x08, 0xFF, 0xFF, 0xFF, 0x00, 0x01, 0xFF, 0xFF, b'x']).is_none());
    // Truncated or malformed.
    assert!(decode_adv(&[0x1E, 0xFF, 0xFF]).is_none());
    assert!(decode_adv(&[0x00]).is_none());
    assert!(decode_adv(&[]).is_none());
}

#[test]
fn a_unicast_id_is_never_broadcast() {
    assert_eq!(dest_id(&[0x34, 0x12, 0, 0, 0, 0xC0]), 0x1234);
    assert_ne!(dest_id(&[0xFF, 0xFF, 1, 2, 3, 0xC4]), BROADCAST);
}

#[test]
fn events_go_out_in_order() {
    let mut o = Outbox::new();
    for i in 0..3u8 {
        o.push_event(frame(BROADCAST, &[b'e', i]));
    }
    for i in 0..3u8 {
        let (f, queued) = o.take_next().unwrap();
        assert_eq!(queued, Queued::Event);
        assert_eq!(f.bytes(), &[b'e', i]);
    }
    assert!(o.take_next().is_none());
    assert!(o.is_empty());
}

#[test]
fn a_full_event_queue_drops_the_oldest() {
    let mut o = Outbox::new();
    for i in 0..(EVENT_QUEUE as u8 + 2) {
        o.push_event(frame(BROADCAST, &[i]));
    }
    assert_eq!(o.take_next().unwrap().0.bytes(), &[2]);
}

#[test]
fn state_frames_send_only_their_latest_value() {
    let mut o = Outbox::new();
    o.set_state(1, frame(1, b"old"));
    o.set_state(1, frame(1, b"new"));
    assert_eq!(o.take_next().unwrap(), (frame(1, b"new"), Queued::State(1)));
    assert!(o.take_next().is_none());
}

#[test]
fn a_newer_state_can_replace_the_one_on_the_air() {
    let mut o = Outbox::new();
    o.set_state(1, frame(1, b"walking"));
    o.set_state(2, frame(1, b"env"));
    let (_, queued) = o.take_next().unwrap();
    assert_eq!(queued, Queued::State(1));
    assert_eq!(o.take_state(1), None);
    o.set_state(1, frame(1, b"sat down"));
    assert_eq!(o.take_state(1), Some(frame(1, b"sat down")));
    // Other slots keep their turn.
    assert_eq!(o.take_next().unwrap(), (frame(1, b"env"), Queued::State(2)));
}

#[test]
fn state_slots_take_turns() {
    let mut o = Outbox::new();
    o.set_state(0, frame(1, b"a"));
    o.set_state(1, frame(1, b"b"));
    o.set_state(2, frame(1, b"c"));
    let order: Vec<_> = (0..3).map(|_| o.take_next().unwrap().0.bytes().to_vec()).collect();
    assert_eq!(order, [b"a".to_vec(), b"b".to_vec(), b"c".to_vec()]);
}

#[test]
fn events_cannot_starve_state() {
    let mut o = Outbox::new();
    o.set_state(1, frame(1, b"pos"));
    o.push_event(frame(1, b"e1"));
    o.push_event(frame(1, b"e2"));
    let kinds: Vec<_> = (0..3).map(|_| o.take_next().unwrap().0.bytes().to_vec()).collect();
    assert_eq!(kinds, [b"e1".to_vec(), b"pos".to_vec(), b"e2".to_vec()]);
}

#[test]
fn repeats_of_a_frame_are_dropped() {
    let mut d = Dedup::new();
    let a = [1, 2, 3, 4, 5, 0xC0];
    let b = [9, 9, 9, 9, 9, 0xC0];
    assert!(d.is_new(&a, 10));
    assert!(!d.is_new(&a, 10));
    assert!(d.is_new(&b, 10), "same seq from another pet is new");
    assert!(d.is_new(&a, 11));
    // A state frame resent after an event, with its old number.
    assert!(!d.is_new(&a, 10));
}

#[test]
fn sequence_numbers_wrap() {
    let mut d = Dedup::new();
    let a = [1, 2, 3, 4, 5, 0xC0];
    for seq in 250..=255u8 {
        assert!(d.is_new(&a, seq));
    }
    assert!(d.is_new(&a, 0));
    assert!(d.is_new(&a, 1));
}

#[test]
fn the_quietest_peer_is_forgotten_first() {
    let mut d = Dedup::new();
    let pet = |i: u8| [i, 0, 0, 0, 0, 0xC0];
    for i in 0..DEDUP_PEERS as u8 {
        assert!(d.is_new(&pet(i), 1));
    }
    // Pet 0 is heard again, so pet 1 is now the quietest.
    assert!(d.is_new(&pet(0), 2));
    assert!(d.is_new(&pet(100), 1));
    assert!(!d.is_new(&pet(0), 2), "pet 0 still remembered");
    assert!(d.is_new(&pet(1), 1), "pet 1 was forgotten");
}

#[test]
fn a_link_carries_frames_for_the_peer_and_for_everyone() {
    let peer = [0x10, 0x20, 0x30, 0x40, 0x50, 0xC0];
    let other = [0x11, 0x20, 0x30, 0x40, 0x50, 0xC0];
    assert!(link_carries(dest_id(&peer), &peer));
    assert!(link_carries(BROADCAST, &peer));
    assert!(!link_carries(dest_id(&other), &peer));
}

#[test]
fn a_connectable_advertisement_leads_with_le_only_flags() {
    let mut buf = [0u8; ADV_MAX];
    let len = encode_connectable_adv(9, &frame(3, b"vwt "), &mut buf).unwrap();
    // What the host requires of a connectable advertisement: a Flags AD
    // first, with BR/EDR not supported.
    assert_eq!(&buf[..3], &[2, 0x01, 0x06]);
    let d = decode_adv(&buf[..len]).unwrap();
    assert_eq!((d.seq, d.dest, d.frame), (9, 3, &b"vwt "[..]));
}

#[test]
fn a_frame_too_big_for_the_flags_is_refused() {
    let mut buf = [0u8; ADV_MAX];
    assert!(encode_connectable_adv(1, &frame(3, &[7; FRAME_MAX]), &mut buf).is_none());
}
