//! v1 save format: exact round trips, size budget, forward/backward
//! compatibility rules, migration from v0 saves, and section fallback.

#![cfg(feature = "desktop")]

mod common;

use std::fs;

use catode32_core::{
    assets::character::{legacy_portrait, PoseId},
    context::{GameContext, SeedKind, ToyVariant},
    led::Led,
    ring::{self, crc16_update, MAX_PAYLOAD},
    save::{self, LoadOutcome},
    save_v1::{self, SECTION_PET, SECTION_WORLD},
    storage,
};
use common::{assert_same_cat, fixture, maxed::{maxed_context, ROOMS}, CwdGuard, MemFlash};

/// Largest rounding error on plant water (0.25 h) or fertilizer (0.5).
const PLANT_TOL: f32 = 0.5;

fn fresh() -> GameContext {
    GameContext::new(Led::new())
}

fn encode(ctx: &GameContext) -> Vec<u8> {
    let mut buf = vec![0u8; MAX_PAYLOAD];
    let n = save_v1::encode(ctx, &mut buf).expect("encode");
    buf.truncate(n);
    buf
}

/// Decode a whole payload the way `save::load` does for one snapshot.
fn decode(payload: &[u8], ctx: &mut GameContext) {
    save_v1::decode_pet(save_v1::section(payload, SECTION_PET).expect("pet"), ctx);
    save_v1::decode_world(save_v1::section(payload, SECTION_WORLD).expect("world"), ctx);
}

/// Build `[id][len][crc][body]`.
fn section(id: u8, body: &[u8]) -> Vec<u8> {
    let mut out = vec![id];
    out.extend_from_slice(&(body.len() as u16).to_le_bytes());
    let crc = crc16_update(crc16_update(0xFFFF, &out), body);
    out.extend_from_slice(&crc.to_le_bytes());
    out.extend_from_slice(body);
    out
}

fn field(tag: u8, value: &[u8]) -> Vec<u8> {
    let mut out = vec![tag];
    out.extend_from_slice(&(value.len() as u16).to_le_bytes());
    out.extend_from_slice(value);
    out
}

#[test]
fn maxed_context_round_trips() {
    // Exact apart from plant water and fertilizer rounding.
    let ctx = maxed_context();
    let mut back = fresh();
    decode(&encode(&ctx), &mut back);
    assert_same_cat(&ctx, &back, PLANT_TOL);
}

#[test]
fn plant_water_and_fertilizer_round_to_nearest() {
    let mut ctx = fresh();
    ctx.plants.truncate(1);
    for (water, fert, want_water, want_fert) in [
        (41.59998, 99.775, 41.5, 100.0),
        (41.76, 0.49, 42.0, 0.0),
        (0.0, 200.0, 0.0, 200.0),
        (384.9, 0.5, 385.0, 1.0),
    ] {
        ctx.plants[0].water_debt = water;
        ctx.plants[0].fertilizer = fert;
        let mut back = fresh();
        decode(&encode(&ctx), &mut back);
        assert_eq!(back.plants[0].water_debt, want_water, "water {water}");
        assert_eq!(back.plants[0].fertilizer, want_fert, "fert {fert}");
    }
}

#[test]
fn aged_flag_survives_a_save() {
    // v0 never stored `aged`; v1 does.
    let mut ctx = maxed_context();
    ctx.plants[3].aged = true;
    let mut back = fresh();
    decode(&encode(&ctx), &mut back);
    assert!(back.plants[3].aged);
    assert!(!back.plants[4].aged);
}

#[test]
fn maxed_snapshot_fits_in_one_sector() {
    let maxed = encode(&maxed_context());
    let typical = encode(&fresh());
    println!(
        "v1 snapshot: maxed {} B ({} slots), fresh pet {} B ({} slots)",
        maxed.len(),
        ring::slots_for(maxed.len()),
        typical.len(),
        ring::slots_for(typical.len())
    );
    assert!(maxed.len() <= MAX_PAYLOAD);
    // Budget check: well under the v0 worst case (~20 KB).
    // Raised from 3,200 for littermates and three more friend slots
    // (3,085 -> 3,210 B), then from 3,300 for the inner life's visit
    // rhythm, things seen and place sense (3,257 -> 3,332 B), then from
    // 3,400 for its habits, likings, favourite spots and moments
    // (to 3,520 B), then from 3,600 for the thermograph's two weeks of
    // daily highs and lows and the telescope (3,583 -> 3,625 B, still 57
    // ring slots), then from 3,650 for the brain's ten cells (3,646 ->
    // 3,710 B, 59 slots).
    assert!(maxed.len() < 3_720, "maxed snapshot grew to {} bytes", maxed.len());
}

#[test]
fn unknown_sections_and_tags_are_skipped() {
    let ctx = maxed_context();
    let payload = encode(&ctx);
    let pet = save_v1::section(&payload, SECTION_PET).unwrap();
    let world = save_v1::section(&payload, SECTION_WORLD).unwrap();

    // A newer firmware might add a section and new tags. Put the unknowns
    // first so the reader has to step over them.
    let mut pet2 = field(200, b"future pet field");
    pet2.extend_from_slice(pet);
    let mut world2 = field(201, &[1, 2, 3]);
    world2.extend_from_slice(world);
    world2.extend(field(202, &[]));
    let mut newer = section(9, b"a whole future section");
    newer.extend(section(SECTION_WORLD, &world2));
    newer.extend(section(SECTION_PET, &pet2));

    let mut back = fresh();
    decode(&newer, &mut back);
    assert_same_cat(&ctx, &back, PLANT_TOL);
}

#[test]
fn trailing_bytes_in_fixed_values_are_ignored() {
    // Newer firmware may append stats or clock fields. Older readers must
    // take what they know and ignore the rest.
    let mut stats = Vec::new();
    for i in 0..20 {
        stats.extend_from_slice(&(10.0f32 + i as f32).to_le_bytes());
    }
    let body = field(24, &stats);
    let mut ctx = fresh();
    save_v1::decode_pet(&body, &mut ctx);
    assert_eq!(ctx.fullness, 10.0);
    assert_eq!(ctx.manners, 26.0);
}

#[test]
fn stats_saved_with_mischief_load_as_manners() {
    // Before schema 2, stats were tag 3 with mischievousness in slot 17.
    let mut stats = Vec::new();
    for i in 0..17 {
        stats.extend_from_slice(&(10.0f32 + i as f32).to_le_bytes());
    }
    let mut ctx = fresh();
    save_v1::decode_pet(&field(3, &stats), &mut ctx);
    assert_eq!(ctx.fullness, 10.0);
    assert_eq!(ctx.loyalty, 25.0);
    assert_eq!(ctx.manners, 74.0);
}

#[test]
fn missing_fields_keep_safe_defaults() {
    let defaults = fresh();
    // A PET section holding only the seed (as an older or partial writer
    // might produce).
    let body = field(1, &0x55u64.to_le_bytes());
    let mut ctx = fresh();
    save_v1::decode_pet(&body, &mut ctx);
    assert_eq!(ctx.pet_seed, 0x55);
    assert_eq!(ctx.fullness, defaults.fullness);
    assert_eq!(ctx.energy, defaults.energy);
    assert!(ctx.fullness > 0.0, "a missing stat must never mean a starving cat");
    // Saved before the cat had an inner life: a fresh, neutral one.
    assert_eq!(ctx.spirit.clock, defaults.spirit.clock);
    assert_eq!(ctx.spirit.pool, defaults.spirit.pool);
    assert_eq!(ctx.spirit.visits, defaults.spirit.visits);
    assert_eq!(ctx.spirit.seen, defaults.spirit.seen);
    assert!(!ctx.spirit.seen.ready, "it takes what's there as known, not as firsts");

    // Short stats value: the stats it has are applied, the rest keep defaults.
    let body = field(3, &[0u8; 8]);
    let mut ctx = fresh();
    save_v1::decode_pet(&body, &mut ctx);
    assert_eq!((ctx.fullness, ctx.energy), (0.0, 0.0));
    assert_eq!(ctx.comfort, defaults.comfort);

    // An old (tag 3) stats value too short to hold slot 17: nothing to
    // migrate, so manners stay as they were rather than being inverted.
    let mut ctx = fresh();
    ctx.manners = 30.0;
    save_v1::decode_pet(&field(3, &[0u8; 8]), &mut ctx);
    assert_eq!(ctx.manners, 30.0);
}

#[test]
fn friends_kept_by_chip_mac_are_dropped_but_the_cat_loads() {
    // Before genome ids, friends were saved under tag 17 with a 6-byte MAC.
    let mut rec = vec![0xAA, 0xBB, 0xCC, 0x00, 0x11, 0x22];
    rec.extend_from_slice(&912.5f32.to_le_bytes());
    rec.extend_from_slice(&3u16.to_le_bytes());
    rec.push(6);
    rec.extend_from_slice(b"Mochi!");
    let mut list = vec![1u8, rec.len() as u8];
    list.extend_from_slice(&rec);
    let mut body = field(1, &0x55u64.to_le_bytes());
    body.extend(field(17, &list));

    let mut ctx = fresh();
    save_v1::decode_pet(&body, &mut ctx);
    assert_eq!(ctx.pet_seed, 0x55);
    assert!(ctx.friends.is_empty());
}

#[test]
fn plant_records_tolerate_extra_and_missing_trailing_fields() {
    let ctx = maxed_context();
    let mut one = fresh();
    one.plants.clear();
    let _ = one.plants.push(ctx.plants[7]);
    let payload = encode(&one);
    let world = save_v1::section(&payload, SECTION_WORLD).unwrap();

    // Find the PLANTS field (tag 4) and its single record.
    let mut i = 0;
    let (start, len) = loop {
        let tag = world[i];
        let len = u16::from_le_bytes([world[i + 1], world[i + 2]]) as usize;
        if tag == 4 {
            break (i + 3, len);
        }
        i += 3 + len;
    };
    let value = &world[start..start + len];
    assert_eq!(value[0], 1, "one record");
    let rec = &value[2..2 + value[1] as usize];

    // A newer record with two extra trailing bytes.
    let mut longer = rec.to_vec();
    longer.extend_from_slice(&[0xAB, 0xCD]);
    let mut list = vec![1u8, longer.len() as u8];
    list.extend_from_slice(&longer);
    let mut back = fresh();
    save_v1::decode_world(&field(4, &list), &mut back);
    assert_eq!(back.plants.len(), 1);
    assert_eq!(back.plants[0].id, ctx.plants[7].id);
    assert_eq!(back.plants[0].age_hours, ctx.plants[7].age_hours);
    assert_eq!(back.plants[0].planted_day, ctx.plants[7].planted_day);

    // An older record with only the fixed bytes: the rest get defaults.
    let fixed = 2 + 4; // 2-byte varint id + scene, stage, seed/layer, pot/flags
    let mut list = vec![1u8, fixed as u8];
    list.extend_from_slice(&rec[..fixed]);
    let mut back = fresh();
    save_v1::decode_world(&field(4, &list), &mut back);
    assert_eq!(back.plants.len(), 1);
    let p = &back.plants[0];
    assert_eq!((p.id, p.scene, p.stage, p.pot), (ctx.plants[7].id, ctx.plants[7].scene, ctx.plants[7].stage, ctx.plants[7].pot));
    assert_eq!((p.age_hours, p.water_debt, p.planted_day), (0, 0.0, None));
}

#[test]
fn damaged_section_is_rejected_by_crc() {
    let mut payload = encode(&maxed_context());
    let pet_len = u16::from_le_bytes([payload[1], payload[2]]) as usize;
    payload[5 + pet_len + 5 + 10] ^= 0x01; // a byte inside WORLD's body
    assert!(save_v1::section(&payload, SECTION_PET).is_some());
    assert!(save_v1::section(&payload, SECTION_WORLD).is_none());
}

#[test]
fn save_and_load_through_the_ring() {
    let _g = CwdGuard::enter();
    let mut ctx = maxed_context();
    assert!(save::save(&mut ctx));
    assert_eq!(fs::metadata(storage::IMAGE_PATH).unwrap().len(), 6 * 4096);
    let mut back = fresh();
    assert_eq!(save::load(&mut back), LoadOutcome::Loaded);
    assert_same_cat(&ctx, &back, PLANT_TOL);
    assert!(!back.first_impressions);
}

#[test]
fn fresh_device_has_no_save() {
    let _g = CwdGuard::enter();
    let mut ctx = fresh();
    assert_eq!(save::load(&mut ctx), LoadOutcome::NoSave);
    assert!(!save::has_save());
}

/// Load a v0 fixture, check it migrated to v1 with the JSON kept, then load
/// the v1 snapshot and check it's the same cat.
fn migrate_fixture(name: &str) -> GameContext {
    let _g = CwdGuard::enter();
    fs::copy(fixture(name), storage::LEGACY_PATH).expect("copy fixture");

    let mut from_v0 = fresh();
    assert_eq!(save::load(&mut from_v0), LoadOutcome::Loaded);
    assert!(fs::metadata(storage::IMAGE_PATH).is_ok(), "migration wrote a v1 snapshot");
    assert!(fs::metadata(storage::LEGACY_PATH).is_ok(), "v0 save kept as a backup");

    let mut from_v1 = fresh();
    assert_eq!(save::load(&mut from_v1), LoadOutcome::Loaded);
    assert_same_cat(&from_v0, &from_v1, PLANT_TOL);
    from_v1
}

#[test]
fn migrates_typical_v0_save() {
    let cat = migrate_fixture("v0_typical.json");
    assert_eq!(cat.pet_name.as_str(), "Speedy");
    assert_eq!(cat.plants.len(), 8);
    assert_eq!(cat.coins, 228);
    // v0 stored mischievousness 41.867424, the inverse of manners.
    assert_eq!(cat.manners, 100.0 - 41.867424f32);
}

#[test]
fn migrates_largest_possible_v0_save() {
    // Written by the v0 encoder itself: the biggest save it could produce
    // (74 plants with every other list full, 20,374 bytes, 5 sectors).
    let cat = migrate_fixture("v0_maxed.json");
    let mut want = maxed_context();
    want.plants.truncate(74);
    // v0 predates the feather ball, the weather station, the vet,
    // Bluetooth home detection, and snow lying on the ground.
    want.toys.retain(|t| t.variant != ToyVariant::FeatherBall);
    // ...and ferns.
    want.seeds[SeedKind::Fern as usize] = 0;
    want.weather_station = Default::default();
    want.temp_history = Default::default();
    want.telescope = false;
    want.crystal_ball = false;
    // ...and the bathroom and later rooms: its plants are spread over the
    // first six.
    for (i, p) in want.plants.iter_mut().enumerate() {
        p.scene = ROOMS[i % 6];
    }
    want.litterbox = Default::default();
    want.snow_depth = 0.0;
    want.ble_familiar.clear();
    want.ble_recent.clear();
    want.last_checkup_day = None;
    want.vaccine_until_day = 0;
    // ...and accessories, and its friends were keyed by chip MAC, which
    // isn't kept.
    want.friends.clear();
    want.accessories.clear();
    want.accessory_worn = None;
    want.accessory_wear_day = None;
    want.accessory_rests_today = 0;
    // ...and littermates: it gets stand-ins on load.
    want.littermates = catode32_core::littermates::stand_ins(want.pet_seed, want.pet_name.as_str());
    // ...and the later minigame bests.
    want.cattree_high_score = 0;
    want.balancing_high_score = 0;
    want.breakout_high_score = 0;
    want.pestcontrol_high_score = 0;
    want.meowteor_high_score = 0;
    want.herding_best_level = 0;
    want.treattoss_high_score = 0;
    // ...and the inner life: a fresh, neutral one.
    want.spirit = Default::default();
    // ...and a stored portrait: it keeps the one its seed gave it.
    want.pet_portrait = None;
    assert_same_cat(&want, &cat, PLANT_TOL);
}

/// `body` with every field tagged `tag` removed.
fn without_field(body: &[u8], tag: u8) -> Vec<u8> {
    let mut out = Vec::new();
    let mut i = 0;
    while i + 3 <= body.len() {
        let len = u16::from_le_bytes([body[i + 1], body[i + 2]]) as usize;
        let end = i + 3 + len;
        if body[i] != tag {
            out.extend_from_slice(&body[i..end]);
        }
        i = end;
    }
    out
}

/// Pet-section tag for the portrait pose.
const PET_PORTRAIT: u8 = 34;

#[test]
fn save_without_portrait_keeps_the_seeds_portrait() {
    // Every save from before portraits were stored: the cat keeps the
    // portrait its seed picked from the pool of the time, and the next save
    // stores it.
    let mut ctx = maxed_context();
    ctx.pet_portrait = None;
    let payload = encode(&ctx);
    let pet = save_v1::section(&payload, SECTION_PET).unwrap();
    let old_pet = without_field(pet, PET_PORTRAIT);
    assert!(old_pet.len() < pet.len(), "the portrait field was present to remove");

    let mut back = fresh();
    save_v1::decode_pet(&old_pet, &mut back);
    assert_eq!(back.pet_portrait, None);
    assert_eq!(back.portrait(), legacy_portrait(ctx.pet_seed));

    let mut again = fresh();
    decode(&encode(&back), &mut again);
    assert_eq!(again.pet_portrait, Some(legacy_portrait(ctx.pet_seed)));
}

#[test]
fn save_with_a_one_byte_portrait_keeps_it() {
    // Up to v0.32.0 the portrait's pose id was a single byte.
    let ctx = maxed_context();
    let payload = encode(&ctx);
    let pet = save_v1::section(&payload, SECTION_PET).unwrap();
    let mut old_pet = without_field(pet, PET_PORTRAIT);
    // SittingForwardSleepy.
    old_pet.extend_from_slice(&[PET_PORTRAIT, 1, 0, 7]);

    let mut back = fresh();
    save_v1::decode_pet(&old_pet, &mut back);
    assert_eq!(back.pet_portrait, Some(PoseId::SittingForwardSleepy));

    let mut again = fresh();
    decode(&encode(&back), &mut again);
    assert_eq!(again.pet_portrait, Some(PoseId::SittingForwardSleepy));
}

/// World-section tag for the weather station.
const WORLD_WEATHER_STATION: u8 = 11;

#[test]
fn weather_station_round_trips() {
    let mut ctx = fresh();
    ctx.weather_station.install(1234);
    let mut back = fresh();
    decode(&encode(&ctx), &mut back);
    assert_eq!(back.weather_station, ctx.weather_station);
    assert!(back.weather_station.working());
}

#[test]
fn save_without_weather_station_loads_without_one() {
    // Every save from before the station existed: the rest of the world
    // loads and the station is simply not owned.
    let ctx = maxed_context();
    let payload = encode(&ctx);
    let world = save_v1::section(&payload, SECTION_WORLD).unwrap();
    let old_world = without_field(world, WORLD_WEATHER_STATION);
    assert!(old_world.len() < world.len(), "the station field was present to remove");

    let mut back = fresh();
    save_v1::decode_pet(save_v1::section(&payload, SECTION_PET).unwrap(), &mut back);
    save_v1::decode_world(&old_world, &mut back);
    assert!(!back.weather_station.owned);
    let mut want = ctx;
    want.weather_station = Default::default();
    assert_same_cat(&want, &back, PLANT_TOL);
}

/// World-section tags for the Bluetooth home lists.
const WORLD_BLE_FAMILIAR: u8 = 12;
const WORLD_BLE_RECENT: u8 = 13;

#[test]
fn save_without_bluetooth_home_lists_loads_with_them_empty() {
    // Every save from before Bluetooth home detection.
    let ctx = maxed_context();
    let payload = encode(&ctx);
    let world = save_v1::section(&payload, SECTION_WORLD).unwrap();
    let old_world = without_field(&without_field(world, WORLD_BLE_FAMILIAR), WORLD_BLE_RECENT);
    assert!(old_world.len() < world.len(), "the fields were present to remove");

    let mut back = fresh();
    save_v1::decode_pet(save_v1::section(&payload, SECTION_PET).unwrap(), &mut back);
    save_v1::decode_world(&old_world, &mut back);
    assert!(back.ble_familiar.is_empty() && back.ble_recent.is_empty());
    let mut want = ctx;
    want.ble_familiar.clear();
    want.ble_recent.clear();
    assert_same_cat(&want, &back, PLANT_TOL);
}

/// Pet-section tags for the vet's checkup day and vaccine expiry.
const PET_LAST_CHECKUP: u8 = 18;
const PET_VACCINE_UNTIL: u8 = 19;

#[test]
fn vet_fields_round_trip() {
    let mut ctx = fresh();
    ctx.last_checkup_day = Some(1234);
    ctx.vaccine_until_day = 1239;
    let mut back = fresh();
    decode(&encode(&ctx), &mut back);
    assert_eq!(back.last_checkup_day, Some(1234));
    assert_eq!(back.vaccine_until_day, 1239);

    // A pet that never had a checkup writes no checkup field and reads
    // back as never checked.
    let ctx = fresh();
    let payload = encode(&ctx);
    let pet = save_v1::section(&payload, SECTION_PET).unwrap();
    assert_eq!(without_field(pet, PET_LAST_CHECKUP).len(), pet.len());
    let mut back = fresh();
    back.last_checkup_day = Some(7);
    decode(&payload, &mut back);
    assert_eq!(back.last_checkup_day, Some(7), "absent field leaves the default alone");
}

#[test]
fn save_without_vet_fields_loads_unvaccinated_and_unchecked() {
    // Every save from before the vet existed: the rest of the pet loads,
    // it's not vaccinated, and its first checkup is available.
    let ctx = maxed_context();
    let payload = encode(&ctx);
    let pet = save_v1::section(&payload, SECTION_PET).unwrap();
    let old_pet = without_field(&without_field(pet, PET_LAST_CHECKUP), PET_VACCINE_UNTIL);
    assert!(old_pet.len() + 14 == pet.len(), "both vet fields were present to remove");

    let mut back = fresh();
    save_v1::decode_pet(&old_pet, &mut back);
    save_v1::decode_world(save_v1::section(&payload, SECTION_WORLD).unwrap(), &mut back);
    assert_eq!(back.last_checkup_day, None);
    assert_eq!(back.vaccine_until_day, 0);
    assert!(!back.vaccinated());
    let mut want = ctx;
    want.last_checkup_day = None;
    want.vaccine_until_day = 0;
    assert_same_cat(&want, &back, PLANT_TOL);
}

#[test]
fn feather_ball_round_trips_as_its_own_toy() {
    let mut ctx = fresh();
    ctx.toys.clear();
    assert!(ctx.add_toy(ToyVariant::Ball));
    assert!(ctx.add_toy(ToyVariant::FeatherBall));
    ctx.fav_toy = Some(ToyVariant::FeatherBall);
    ctx.least_fav_toy = Some(ToyVariant::Ball);
    let mut back = fresh();
    decode(&encode(&ctx), &mut back);
    let toys: Vec<_> = back.toys.iter().map(|t| t.variant).collect();
    assert_eq!(toys, [ToyVariant::Ball, ToyVariant::FeatherBall]);
    assert_eq!(back.fav_toy, Some(ToyVariant::FeatherBall));
    assert_eq!(back.least_fav_toy, Some(ToyVariant::Ball));
}

#[test]
fn newer_v1_wins_over_kept_v0_backup() {
    let _g = CwdGuard::enter();
    fs::copy(fixture("v0_typical.json"), storage::LEGACY_PATH).unwrap();
    let mut ctx = fresh();
    assert_eq!(save::load(&mut ctx), LoadOutcome::Loaded);
    ctx.coins = 4242;
    assert!(save::save(&mut ctx));

    let mut back = fresh();
    assert_eq!(save::load(&mut back), LoadOutcome::Loaded);
    assert_eq!(back.coins, 4242);
}

/// Offset in the image of the newest snapshot's payload.
fn newest_payload_offset() -> (usize, ring::Snap) {
    let mut flash = MemFlash::from_bytes(fs::read(storage::IMAGE_PATH).unwrap());
    let scan = ring::scan(&mut flash);
    let s = scan.snaps[0];
    (s.slot * ring::SLOT_SIZE + ring::HEADER_LEN, s)
}

#[test]
fn damaged_world_falls_back_to_older_snapshot_but_keeps_newest_pet() {
    let _g = CwdGuard::enter();
    let mut ctx = maxed_context();
    assert!(save::save(&mut ctx));
    let older_plants = ctx.plants.len();

    ctx.coins = 1;
    ctx.plants.truncate(3);
    assert!(save::save(&mut ctx));

    // Flip a byte inside the newest snapshot's WORLD body.
    let (off, _) = newest_payload_offset();
    let mut image = fs::read(storage::IMAGE_PATH).unwrap();
    let pet_len = u16::from_le_bytes([image[off + 1], image[off + 2]]) as usize;
    image[off + 5 + pet_len + 5 + 20] ^= 0x40;
    fs::write(storage::IMAGE_PATH, &image).unwrap();

    let mut back = fresh();
    assert_eq!(save::load(&mut back), LoadOutcome::Loaded);
    assert_eq!(back.coins, 1, "pet from the newest snapshot");
    assert_eq!(back.plants.len(), older_plants, "world from the older snapshot");
}

#[test]
fn damaged_pet_falls_back_to_older_snapshot() {
    let _g = CwdGuard::enter();
    let mut ctx = maxed_context();
    ctx.coins = 10;
    assert!(save::save(&mut ctx));
    ctx.coins = 20;
    assert!(save::save(&mut ctx));

    let (off, _) = newest_payload_offset();
    let mut image = fs::read(storage::IMAGE_PATH).unwrap();
    image[off + 5 + 3] ^= 0x01;
    fs::write(storage::IMAGE_PATH, &image).unwrap();

    let mut back = fresh();
    assert_eq!(save::load(&mut back), LoadOutcome::Loaded);
    assert_eq!(back.coins, 10, "pet restored from the last good snapshot");
}

/// Pet-section tags for accessories.
const PET_ACCESSORIES: u8 = 20;
const PET_ACCESSORY_WORN: u8 = 21;
const PET_ACCESSORY_WEAR_DAY: u8 = 22;

#[test]
fn save_without_accessories_loads_with_none() {
    // Every save from before accessories: the cat loads, owning and wearing
    // nothing.
    let ctx = maxed_context();
    let payload = encode(&ctx);
    let pet = save_v1::section(&payload, SECTION_PET).unwrap();
    let mut old_pet = without_field(pet, PET_ACCESSORIES);
    old_pet = without_field(&old_pet, PET_ACCESSORY_WORN);
    old_pet = without_field(&old_pet, PET_ACCESSORY_WEAR_DAY);
    assert!(old_pet.len() < pet.len(), "the accessory fields were present to remove");

    let mut back = fresh();
    save_v1::decode_pet(&old_pet, &mut back);
    save_v1::decode_world(save_v1::section(&payload, SECTION_WORLD).unwrap(), &mut back);
    let mut want = ctx;
    want.accessories.clear();
    want.accessory_worn = None;
    want.accessory_wear_day = None;
    want.accessory_rests_today = 0;
    assert_same_cat(&want, &back, PLANT_TOL);
}

#[test]
fn unknown_accessory_ids_are_skipped() {
    // A save from newer firmware with an accessory this one doesn't know:
    // the known ones load, and wearing the unknown one loads as wearing
    // nothing.
    let mut rec_known = vec![3u8, 5]; // record len, id 5 (collar)...
    rec_known.extend_from_slice(&100u16.to_le_bytes());
    let mut rec_new = vec![3u8, 200];
    rec_new.extend_from_slice(&50u16.to_le_bytes());
    let mut list = vec![2u8];
    list.extend_from_slice(&rec_known);
    list.extend_from_slice(&rec_new);
    let mut body = field(PET_ACCESSORIES, &list);
    body.extend(field(PET_ACCESSORY_WORN, &[200]));

    let mut ctx = fresh();
    save_v1::decode_pet(&body, &mut ctx);
    assert_eq!(ctx.accessories.len(), 1);
    assert_eq!(ctx.accessories[0].condition, 100);
    assert_eq!(ctx.accessory_worn, None);
}

#[test]
fn a_damaged_accessory_loads_taken_off() {
    let mut ctx = fresh();
    let id = catode32_core::assets::accessories::AccessoryId::Scarf;
    assert!(ctx.add_accessory(id));
    assert!(ctx.wear_accessory(Some(id)));
    ctx.accessories[0].condition = 0;
    let mut back = fresh();
    decode(&encode(&ctx), &mut back);
    assert!(back.accessory_is_damaged(id));
    assert_eq!(back.accessory_worn, None);
}
