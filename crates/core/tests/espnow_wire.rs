//! Playdate scene-follow frames (`vloc`): which scenes a peer can follow
//! into, and that the wire bytes stay stable for older firmware.

#![cfg(feature = "desktop")]

use catode32_core::{
    espnow_msg::{decode_vloc, encode_vloc},
    scene::SceneId,
};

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

#[test]
fn home_rooms_and_vacations_round_trip() {
    for id in HOME_ROOMS.iter().chain(VACATIONS.iter()) {
        let frame = encode_vloc(*id).unwrap_or_else(|| panic!("{id:?} not encodable"));
        assert_eq!(decode_vloc(&frame), Some(*id));
    }
}

#[test]
fn home_room_bytes_are_stable() {
    // Older peers only know 0..=5; these must never move.
    for (byte, id) in HOME_ROOMS.iter().enumerate() {
        assert_eq!(encode_vloc(*id).unwrap()[4], byte as u8);
    }
}

#[test]
fn non_location_scenes_are_not_followed() {
    for id in [SceneId::Store, SceneId::Menu, SceneId::Social] {
        assert_eq!(encode_vloc(id), None);
    }
}
