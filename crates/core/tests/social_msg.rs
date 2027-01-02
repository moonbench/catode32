//! Pet-to-pet app frames: the visit state (`vst `, including which rooms a
//! peer can follow into, with stable bytes) and the named frames (`hi`,
//! `vreq`, `vok`) that carry a pet's name and lasting id.

#![cfg(feature = "desktop")]

use catode32_core::{
    assets::{accessories::{AccessoryId, ALL_ACCESSORIES}, character::{PoseId, ALL_POSES}},
    context::PET_NAME_MAX,
    social_msg::{
        decode_named, decode_vst, encode_named, encode_vst, pet_id, pose_to_wire, scene_id_to_wire, vst_stopped, FRAME_MAX,
        NAMED_FRAME_MAX, TAG_HELLO, TAG_VOK, TAG_VREQ,
    },
    scene::SceneId,
};

const ID: [u8; 6] = [0xAA, 0xBB, 0xCC, 0x00, 0x11, 0x22];

const HOME_ROOMS: [SceneId; 6] = [
    SceneId::Inside,
    SceneId::Outside,
    SceneId::Treehouse,
    SceneId::Bedroom,
    SceneId::Kitchen,
    SceneId::Garage,
];

const VACATIONS: [SceneId; 4] = [
    SceneId::VacationPark,
    SceneId::VacationForest,
    SceneId::VacationAquarium,
    SceneId::VacationBeach,
];

fn room_round_trip(room: Option<SceneId>) -> Option<SceneId> {
    decode_vst(&encode_vst(10, PoseId::SittingSideNeutral, false, 0.0, room, 7, None, 0.0)).unwrap().room
}

#[test]
fn home_rooms_and_vacations_round_trip() {
    for id in HOME_ROOMS.iter().chain(VACATIONS.iter()).chain(&[SceneId::Bathroom, SceneId::Study]) {
        assert_eq!(room_round_trip(Some(*id)), Some(*id));
    }
}

#[test]
fn home_room_bytes_are_stable() {
    for (byte, id) in HOME_ROOMS.iter().enumerate() {
        assert_eq!(scene_id_to_wire(*id), Some(byte as u8));
    }
}

#[test]
fn non_location_scenes_are_not_followed() {
    for id in [SceneId::Store, SceneId::Menu, SceneId::Stats] {
        assert_eq!(room_round_trip(Some(id)), None);
    }
    assert_eq!(room_round_trip(None), None);
}

#[test]
fn a_kept_alive_state_stands_still_where_it_was() {
    let walking = encode_vst(
        -3,
        PoseId::WalkingSideNeutral,
        true,
        12.0,
        Some(SceneId::Kitchen),
        4,
        Some(AccessoryId::Scarf),
        1.0,
    );
    let d = decode_vst(&vst_stopped(&walking).unwrap()).unwrap();
    assert_eq!((d.x, d.pose, d.vx, d.room, d.moves), (-3, PoseId::WalkingSideNeutral, 0.0, Some(SceneId::Kitchen), 4));
    assert_eq!((d.accessory, d.wetness), (Some(AccessoryId::Scarf), 1.0));
}

#[test]
fn named_frames_carry_name_and_id() {
    for tag in [TAG_HELLO, TAG_VREQ, TAG_VOK] {
        let mut buf = [0u8; NAMED_FRAME_MAX];
        let n = encode_named(tag, "Mochi", &ID, &mut buf);
        let (name, id) = decode_named(tag, &buf[..n]).expect("decodes");
        assert_eq!(name.as_str(), "Mochi");
        assert_eq!(id, ID);
        assert!(decode_named(TAG_VNO_LIKE, &buf[..n]).is_none(), "tag must match");
    }
}

const TAG_VNO_LIKE: [u8; 4] = *b"xxxx";

#[test]
fn longest_named_frame_fits_one_advertisement() {
    let name = "ABCDEFGHIJKLMNOP";
    let mut buf = [0u8; NAMED_FRAME_MAX];
    let n = encode_named(TAG_HELLO, name, &ID, &mut buf);
    assert_eq!(n, NAMED_FRAME_MAX);
    assert!(n <= FRAME_MAX);
    let (got, id) = decode_named(TAG_HELLO, &buf[..n]).unwrap();
    assert_eq!(got.as_str(), &name[..PET_NAME_MAX]);
    assert_eq!(id, ID);
}

#[test]
fn names_are_cut_on_a_character_boundary() {
    // 11 ASCII bytes then a 2-byte character straddling the 12-byte cap.
    let name = "Abcdefghijké";
    let mut buf = [0u8; NAMED_FRAME_MAX];
    let n = encode_named(TAG_HELLO, name, &ID, &mut buf);
    let (got, id) = decode_named(TAG_HELLO, &buf[..n]).unwrap();
    assert_eq!(got.as_str(), "Abcdefghijk");
    assert_eq!(id, ID);
}

#[test]
fn a_pet_id_comes_from_the_genome() {
    let seed = 0x8877_6655_4433_2211u64;
    assert_eq!(pet_id(seed), [0x11, 0x22, 0x33, 0x44, 0x55, 0x66]);
    assert_ne!(pet_id(seed), pet_id(seed ^ 1), "a new genome is a new pet");
}

#[test]
fn named_frames_without_an_id_are_rejected() {
    // The ESP-NOW-era shape: tag, length, name, no id.
    let mut old = vec![];
    old.extend_from_slice(&TAG_HELLO);
    old.push(5);
    old.extend_from_slice(b"Mochi");
    assert!(decode_named(TAG_HELLO, &old).is_none());
}

#[test]
fn a_zooming_cat_keeps_its_speed_on_the_wire() {
    for vx in [0.0, 12.0, -14.5, 50.0, -50.0] {
        let d = decode_vst(&encode_vst(-3, PoseId::WalkingSideNeutral, true, vx, None, 0, None, 0.0)).unwrap();
        assert_eq!((d.x, d.pose, d.mirror, d.vx), (-3, PoseId::WalkingSideNeutral, true, vx));
    }
}

#[test]
fn vst_carries_what_the_cat_wears() {
    for worn in ALL_ACCESSORIES.iter().copied().map(Some).chain([None]) {
        let frame = encode_vst(5, PoseId::SittingSideNeutral, false, 0.0, None, 0, worn, 0.0);
        assert_eq!(decode_vst(&frame).unwrap().accessory, worn);
    }
}

#[test]
fn vst_carries_how_wet_the_cat_is() {
    for wet in [0.0, 1.0] {
        let frame = encode_vst(5, PoseId::SittingSideNeutral, false, 0.0, None, 0, None, wet);
        assert_eq!(decode_vst(&frame).unwrap().wetness, wet);
    }
    // Older pets leave it off.
    let frame = encode_vst(5, PoseId::SittingSideNeutral, false, 0.0, None, 0, Some(AccessoryId::Scarf), 1.0);
    let old = decode_vst(&frame[..frame.len() - 1]).unwrap();
    assert_eq!((old.x, old.accessory, old.wetness), (5, Some(AccessoryId::Scarf), 0.0));
}

#[test]
fn vst_carries_every_pose() {
    for &pose in ALL_POSES {
        let frame = encode_vst(-3, pose, true, 12.0, Some(SceneId::Kitchen), 4, None, 0.0);
        assert!(frame.len() <= FRAME_MAX);
        let d = decode_vst(&frame).unwrap();
        assert_eq!((d.x, d.pose, d.mirror, d.vx), (-3, pose, true, 12.0));
        assert_eq!((d.room, d.moves), (Some(SceneId::Kitchen), 4));
    }
    // Two bytes, side by side, low one first.
    assert_eq!(pose_to_wire(ALL_POSES[200]).to_le_bytes(), encode_vst(0, ALL_POSES[200], false, 0.0, None, 0, None, 0.0)[6..8]);
}

#[test]
fn vst_with_an_unknown_accessory_shows_none() {
    // A newer peer's accessory this firmware can't draw.
    let mut frame = encode_vst(0, PoseId::SittingSideNeutral, false, 0.0, None, 0, None, 0.0);
    frame[12] = 200;
    assert_eq!(decode_vst(&frame).unwrap().accessory, None);
}

#[test]
fn a_birds_frame_round_trips() {
    use catode32_core::{sky::BirdSpawn, social_msg::{decode_vbd, encode_vbd}};
    for (far, going_right) in [(false, false), (false, true), (true, false), (true, true)] {
        let birds = BirdSpawn { far, going_right, seed: 0x89AB_CDEF };
        let frame = encode_vbd(birds);
        assert!(frame.len() <= FRAME_MAX);
        assert_eq!(decode_vbd(&frame), Some(birds));
    }
}

// --- Playdate versions -----------------------------------------------------

use catode32_core::social_msg::{
    compat, decode_ver, encode_venv, encode_ver, Compat, PeerVersion, MIN_PEER_PROTOCOL, PLAYDATE_PROTOCOL,
};

fn version(protocol: u8, min_protocol: u8) -> PeerVersion {
    PeerVersion { protocol, min_protocol, firmware: [1, 2, 3] }
}

#[test]
fn a_version_frame_round_trips() {
    let v = version(9, 4);
    let frame = encode_ver(&v);
    assert!(frame.len() <= FRAME_MAX);
    assert_eq!(decode_ver(&frame), Some(v));
    // Later versions may append to it.
    let mut longer = frame.to_vec();
    longer.push(0xAA);
    assert_eq!(decode_ver(&longer), Some(v));
}

#[test]
fn our_version_is_this_firmwares() {
    let ours = PeerVersion::OURS;
    assert_eq!((ours.protocol, ours.min_protocol), (PLAYDATE_PROTOCOL, MIN_PEER_PROTOCOL));
    let [major, minor, patch] = ours.firmware;
    assert_eq!(format!("{major}.{minor}.{patch}"), env!("CARGO_PKG_VERSION"));
}

#[test]
fn each_side_knows_who_needs_the_update() {
    let ours = version(5, 3);
    assert_eq!(compat(&ours, &version(5, 5)), Compat::Ok);
    assert_eq!(compat(&ours, &version(3, 1)), Compat::Ok);
    assert_eq!(compat(&ours, &version(2, 1)), Compat::PeerTooOld);
    assert_eq!(compat(&ours, &version(9, 6)), Compat::WeAreTooOld);
    // An old pet with no rules of its own: it's on us to know.
    assert_eq!(compat(&ours, &PeerVersion::LEGACY), Compat::PeerTooOld);
    assert_eq!(compat(&version(1, 0), &PeerVersion::LEGACY), Compat::Ok);
}

#[test]
fn the_host_env_frame_still_reads_as_v0_23s() {
    use catode32_core::{
        social_msg::{season_from_wire, weather_from_wire},
        time_system::{Season, Weather},
        visit_world::HostEnv,
    };
    let env = HostEnv {
        hour: 21,
        minute: 7,
        weather: Weather::Snow,
        season: Season::Winter,
        moon_phase: 3,
        moon_day: Some(5),
        eclipse: Some(catode32_core::time_system::Eclipse::Total),
        temperature: -5,
        meteor_shower: false,
        station_owned: true,
        station_damaged: false,
        telescope_owned: false,
        crystal_ball_owned: false,
        litterbox_stage: 0,
        room: Some(SceneId::Kitchen),
        plants_hash: 9,
        holidays: None,
        year: 0,
        day_of_year: None,
    };
    // v0.23.0 read hour, minute, weather and season from the first four
    // body bytes, and ignored the rest.
    let frame = encode_venv(&env);
    assert_eq!(&frame[0..4], b"venv");
    assert_eq!((frame[4], frame[5]), (21, 7));
    assert_eq!(weather_from_wire(frame[6]), Weather::Snow);
    assert_eq!(season_from_wire(frame[7]), Season::Winter);
    // Every release that reads the moon byte takes its phase modulo 8, so
    // the days into the phase and the eclipse above it go unnoticed there.
    assert_eq!(frame[8] % 8, 3);
}
