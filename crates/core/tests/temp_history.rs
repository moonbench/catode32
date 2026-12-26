//! The thermograph's daily history: today's high and low build up hour by
//! hour and are set down at midnight, two weeks are kept, days the device
//! missed stay empty, and time running backwards starts over.

#![cfg(feature = "desktop")]

use catode32_core::temp_history::{TempHistory, HISTORY_DAYS};

#[test]
fn today_builds_up_and_is_set_down_at_midnight() {
    let mut h = TempHistory::new();
    for t in [12.0, 18.4, 21.6, 9.5] {
        h.record(40, t);
    }
    assert_eq!(h.day_at(40), Some((22, 10)));
    h.record(41, 15.0);
    assert_eq!(h.day_at(40), Some((22, 10)), "yesterday kept");
    assert_eq!(h.day_at(41), Some((15, 15)));
    assert_eq!(h.day_at(42), None, "nothing from the future");
}

#[test]
fn missed_days_stay_empty_and_two_weeks_are_kept() {
    let mut h = TempHistory::new();
    h.record(10, 5.0);
    // Off for days 11 and 12.
    h.record(13, 7.0);
    assert_eq!(h.day_at(10), Some((5, 5)));
    assert_eq!(h.day_at(11), None);
    assert_eq!(h.day_at(12), None);

    for d in 14..=10 + HISTORY_DAYS as u32 {
        h.record(d, d as f32);
    }
    assert_eq!(h.day_at(10), Some((5, 5)), "still within two weeks");
    h.record(11 + HISTORY_DAYS as u32, 0.0);
    assert_eq!(h.day_at(10), None, "older than two weeks");
    assert_eq!(h.day_at(13), Some((7, 7)));

    // A gap longer than the history leaves only the new day.
    h.record(100, -3.0);
    assert!((100 - HISTORY_DAYS as u32..100).all(|d| h.day_at(d).is_none()));
    assert_eq!(h.day_at(100), Some((-3, -3)));
}

#[test]
fn time_running_backwards_starts_over() {
    let mut h = TempHistory::new();
    h.record(50, 20.0);
    h.record(51, 21.0);
    h.record(3, 10.0);
    assert_eq!(h.day_at(50), None);
    assert_eq!(h.day(), Some(3));
    assert_eq!(h.day_at(3), Some((10, 10)));
}
