//! The cat's inner life (`spirit`): its sense of real time across boots.

#![cfg(feature = "desktop")]

use catode32_core::spirit::clock::{gap_from_rtc, BootGap, RealClock, DAY_SECS, MARK_SLACK_SECS};

const S: u64 = 1_000_000;

#[test]
fn clock_counts_real_time_in_small_steps() {
    let mut c = RealClock::new();
    // A day of 50 ms frames: no fraction of a second is lost.
    for _ in 0..(DAY_SECS * 20) {
        c.advance(0.05);
    }
    assert!((c.secs() as i64 - DAY_SECS as i64).abs() <= 1, "{}", c.secs());
    assert_eq!(c.day(), 0u32.max(c.secs() / DAY_SECS));
    // Bad steps are ignored.
    let before = c.secs();
    c.advance(-5.0);
    c.advance(f32::NAN);
    assert_eq!(c.secs(), before);
}

#[test]
fn time_off_is_measured_from_the_rtc_mark() {
    // Saved at 1000 s; the mark caught the clock at 1003 s with the RTC at
    // 50 s; it boots with the RTC at 2 h 50 s: the device was off ~2 h.
    let gap = gap_from_rtc(1000, 1003, 50 * S, (7200 + 50) * S);
    assert_eq!(gap, Some(7203));

    let mut c = RealClock::from_saved(1000, 0);
    c.resume(BootGap::Known(7203));
    assert_eq!(c.secs(), 8203);
    assert_eq!(c.continuous_secs(), 8203, "a measured gap keeps continuity");

    // A mark a little older than the save (a save between marks) is fine.
    assert_eq!(gap_from_rtc(1000, 1000 - MARK_SLACK_SECS, 0, 100 * S), Some(40));
}

#[test]
fn power_loss_means_the_cat_loses_track_of_time() {
    // RTC restarted under the mark (power-on, brownout).
    assert_eq!(gap_from_rtc(1000, 1003, 900 * S, 2 * S), None);
    // A mark from long before the save can't speak for it.
    assert_eq!(gap_from_rtc(100_000, 1000, 0, 10 * S), None);

    let mut c = RealClock::from_saved(50_000, 10_000);
    c.resume(BootGap::Unknown);
    assert_eq!(c.secs(), 50_000, "the clock stays where it was saved");
    assert_eq!(c.continuous_secs(), 0, "and its hours of the day start over");
}
