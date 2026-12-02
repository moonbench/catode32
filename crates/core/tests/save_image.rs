//! Offline inspection of a save partition image, as used by the backup /
//! transfer tool: it must read both sections (pet and world) exactly the way
//! the device's loader does, including the per-section fallback.

#![cfg(feature = "desktop")]

mod common;

use std::fs;

use catode32_core::{
    context::GameContext,
    led::Led,
    ring::{self, MAX_PAYLOAD, SLOT_SIZE, HEADER_LEN},
    save, save_v1, storage,
};
use common::{assert_same_cat, maxed::maxed_context, CwdGuard, MemFlash};

const SECTORS: usize = 6;
const PLANT_TOL: f32 = 0.5;

fn encode(ctx: &GameContext) -> Vec<u8> {
    let mut buf = vec![0u8; MAX_PAYLOAD];
    let n = save_v1::encode(ctx, &mut buf).expect("encode");
    buf.truncate(n);
    buf
}

fn append(flash: &mut MemFlash, payload: &[u8]) -> ring::Snap {
    let scan = ring::scan(flash);
    ring::write(flash, &scan, payload, 0).expect("write")
}

#[test]
fn inspect_reads_pet_and_world_like_the_device() {
    let cat = maxed_context();
    let mut flash = MemFlash::new(SECTORS);
    let snap = append(&mut flash, &encode(&cat));

    let mut seen = GameContext::new(Led::new());
    let report = save::inspect_image(&mut flash, &mut seen);
    assert!(report.has_cat());
    assert_eq!(report.pet_seq, Some(snap.seq));
    assert_eq!(report.world_seq, Some(snap.seq));
    assert_eq!(report.snaps.len(), 1);
    assert!(report.snaps[0].pet_ok && report.snaps[0].world_ok);
    assert_same_cat(&cat, &seen, PLANT_TOL);

    // The same bytes as the desktop save image load the same cat.
    let _cwd = CwdGuard::enter();
    fs::write(storage::IMAGE_PATH, &flash.data).unwrap();
    let mut loaded = GameContext::new(Led::new());
    assert_eq!(save::load(&mut loaded), save::LoadOutcome::Loaded);
    assert_same_cat(&loaded, &seen, 0.0);
}

#[test]
fn damaged_world_falls_back_to_an_older_snapshot() {
    let older = maxed_context();
    let mut newer = maxed_context();
    newer.coins += 1;
    newer.day_number += 1;

    let mut flash = MemFlash::new(SECTORS);
    let first = append(&mut flash, &encode(&older));
    let payload = encode(&newer);
    let second = append(&mut flash, &payload);

    // Flip a byte inside the newest snapshot's WORLD body.
    let pet_len = u16::from_le_bytes([payload[1], payload[2]]) as usize;
    let world_body = 5 + pet_len + 5;
    flash.data[second.slot * SLOT_SIZE + HEADER_LEN + world_body] ^= 0x01;

    let mut seen = GameContext::new(Led::new());
    let report = save::inspect_image(&mut flash, &mut seen);
    assert_eq!(report.pet_seq, Some(second.seq));
    assert_eq!(report.world_seq, Some(first.seq));
    assert!(report.snaps[0].pet_ok && !report.snaps[0].world_ok);
    assert!(report.snaps[1].pet_ok && report.snaps[1].world_ok);
    assert_eq!(seen.coins, newer.coins, "pet from the newest snapshot");
    assert_eq!(seen.day_number, older.day_number, "world from the older snapshot");
}

#[test]
fn blank_image_has_no_save() {
    let mut flash = MemFlash::new(SECTORS);
    let report = save::inspect_image(&mut flash, &mut GameContext::new(Led::new()));
    assert!(report.is_empty());
    assert!(!report.has_cat());
}

#[test]
fn snapshot_without_a_readable_pet_is_reported_unreadable() {
    let mut flash = MemFlash::new(SECTORS);
    append(&mut flash, &[0xA5; 64]);
    let report = save::inspect_image(&mut flash, &mut GameContext::new(Led::new()));
    assert!(!report.is_empty());
    assert!(!report.has_cat());
    assert_eq!(report.world_seq, None);
    assert!(!report.snaps[0].pet_ok);
}
