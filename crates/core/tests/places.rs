//! Learning where home is from the radio sources around: what becomes
//! familiar, what's forgotten, and when the pet feels at home. The exact
//! counts are tuning; these check the mechanics.

#![cfg(feature = "desktop")]

use catode32_core::{
    context::WifiEntry,
    places::{is_stable_ble_address, learn, learn_ble, strangeness, Strangeness},
};
use heapless::Vec;

type Familiar = Vec<WifiEntry, 4>;
type Recent = Vec<WifiEntry, 3>;

const HOME_TV: [u8; 6] = [1, 2, 3, 4, 5, 0xC1];
const SPEAKER: [u8; 6] = [6, 7, 8, 9, 10, 0xC2];
const CAFE: [u8; 6] = [9, 9, 9, 9, 9, 0xC9];

/// Scans until `seen` makes a familiar source show, or gives up.
fn scans_until_home(f: &mut Familiar, r: &mut Recent, seen: &[[u8; 6]]) -> Option<usize> {
    (1..=50).find(|_| learn(f, r, seen))
}

#[test]
fn a_source_seen_again_and_again_becomes_home() {
    let (mut f, mut r) = (Familiar::new(), Recent::new());
    assert!(!learn(&mut f, &mut r, &[HOME_TV]), "one sighting isn't home");
    let scans = scans_until_home(&mut f, &mut r, &[HOME_TV]).expect("becomes familiar");
    assert!(scans > 1);
    assert!(f.iter().any(|e| e.bssid == HOME_TV));
    assert!(!learn(&mut f, &mut r, &[CAFE]), "somewhere else isn't home");
    assert!(learn(&mut f, &mut r, &[CAFE, HOME_TV]), "home again");
}

#[test]
fn a_source_never_seen_again_is_forgotten() {
    let (mut f, mut r) = (Familiar::new(), Recent::new());
    scans_until_home(&mut f, &mut r, &[HOME_TV]).unwrap();
    learn(&mut f, &mut r, &[CAFE]);
    for _ in 0..200 {
        learn::<[u8; 6], 4, 3>(&mut f, &mut r, &[]);
    }
    assert!(f.is_empty() && r.is_empty());
}

#[test]
fn a_full_familiar_list_keeps_the_strongest() {
    let (mut f, mut r) = (Familiar::new(), Recent::new());
    let sources: [[u8; 6]; 4] = [[1; 6], [2; 6], [3; 6], [4; 6]];
    for _ in 0..30 {
        learn(&mut f, &mut r, &sources);
    }
    assert!(f.is_full());
    // A newcomer has to out-count an old favourite to get in.
    for _ in 0..8 {
        learn(&mut f, &mut r, &[SPEAKER]);
    }
    assert!(!f.iter().any(|e| e.bssid == SPEAKER));
    assert!(f.len() <= 4 && r.len() <= 3);
}

#[test]
fn bluetooth_boards_feel_at_home_until_something_is_familiar() {
    let (mut f, mut r) = (Familiar::new(), Recent::new());
    assert!(learn_ble(&mut f, &mut r, &[]), "nothing around: still home");
    assert!(learn_ble(&mut f, &mut r, &[CAFE]), "nothing familiar yet: still home");
    while f.is_empty() {
        learn_ble(&mut f, &mut r, &[HOME_TV]);
    }
    assert!(learn_ble(&mut f, &mut r, &[HOME_TV]));
    assert!(!learn_ble(&mut f, &mut r, &[CAFE]), "away once home is known");
}

#[test]
fn only_addresses_that_stay_put_can_mark_a_place() {
    assert!(is_stable_ble_address(0, &[1, 2, 3, 4, 5, 0x00]), "public");
    assert!(is_stable_ble_address(1, &[1, 2, 3, 4, 5, 0xC0]), "static random");
    assert!(!is_stable_ble_address(1, &[1, 2, 3, 4, 5, 0x40]), "resolvable private (phones)");
    assert!(!is_stable_ble_address(1, &[1, 2, 3, 4, 5, 0x00]), "non-resolvable private");
    assert!(!is_stable_ble_address(2, &[1, 2, 3, 4, 5, 0xC0]), "resolved identity");
}

#[test]
fn a_scan_is_part_new_part_being_learned() {
    let st = |new, learning| Some(Strangeness { new, learning });
    let (mut f, mut r) = (Familiar::new(), Recent::new());
    assert_eq!(strangeness(&f, &r, &[] as &[[u8; 6]]), None, "an empty scan says nothing");
    assert_eq!(strangeness(&f, &r, &[HOME_TV, SPEAKER]), st(1.0, 0.0), "all new to a new cat");
    scans_until_home(&mut f, &mut r, &[HOME_TV]).unwrap();
    learn(&mut f, &mut r, &[SPEAKER]);
    // TV familiar, speaker being learned; the café is new.
    assert_eq!(strangeness(&f, &r, &[HOME_TV, SPEAKER]), st(0.0, 0.5));
    assert_eq!(strangeness(&f, &r, &[HOME_TV, SPEAKER, CAFE, [7; 6]]), st(0.5, 0.25));
}
