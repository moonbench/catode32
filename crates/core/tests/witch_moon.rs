//! The witch moon: the pretend Halloween on the last full moon of fall,
//! when the cat sometimes turns into a witch. Checks the calendar it's
//! read from, for every season offset a pet can have.

#![cfg(feature = "desktop")]

use catode32_core::time_system::{
    moon_phase_for_day, witch_moon, Season, FULL_MOON, MOON_CYCLE_DAYS,
};

/// Ten years of days.
const DAYS: u32 = 365 * 10;

/// First days of each witch-moon window up to `DAYS`, checking each one
/// lasts the whole full moon.
fn window_starts(offset: u16) -> Vec<u32> {
    let mut starts = Vec::new();
    let mut day = 0;
    while day < DAYS {
        if !witch_moon(day, offset) {
            day += 1;
            continue;
        }
        let start = day;
        while witch_moon(day, offset) {
            assert_eq!(moon_phase_for_day(day), FULL_MOON, "offset {offset} day {day}");
            day += 1;
        }
        // Day 0 isn't a full moon, so no window is cut off at the start.
        assert_eq!(day - start, 6, "offset {offset} window at {start}");
        starts.push(start);
    }
    starts
}

#[test]
fn moon_phase_matches_the_sky() {
    for day in 0..DAYS {
        assert_eq!(moon_phase_for_day(day), ((day / 6 + 2) % 8) as u8);
    }
}

#[test]
fn every_witch_moon_starts_in_fall() {
    for offset in 0..365u16 {
        for start in window_starts(offset) {
            assert_eq!(Season::for_day(start, offset), Season::Fall, "offset {offset} start {start}");
        }
    }
}

#[test]
fn it_is_the_last_full_moon_of_its_fall() {
    for offset in 0..365u16 {
        for start in window_starts(offset) {
            let next = start + MOON_CYCLE_DAYS;
            assert_eq!(moon_phase_for_day(next), FULL_MOON);
            assert_ne!(Season::for_day(next, offset), Season::Fall, "offset {offset} start {start}");
        }
    }
}

#[test]
fn exactly_one_witch_moon_every_fall() {
    for offset in 0..365u16 {
        let starts = window_starts(offset);
        let is_fall = |d: u32| Season::for_day(d, offset) == Season::Fall;
        let mut day = 0;
        // Skip a fall already under way on day 0; only whole ones count.
        while is_fall(day) {
            day += 1;
        }
        let mut falls = 0;
        while day < DAYS {
            if !is_fall(day) {
                day += 1;
                continue;
            }
            let first = day;
            while is_fall(day) {
                day += 1;
            }
            if day >= DAYS {
                break;
            }
            let n = starts.iter().filter(|&&s| (first..day).contains(&s)).count();
            assert_eq!(n, 1, "offset {offset}: fall {first}..{day} has {n}");
            falls += 1;
        }
        assert!(falls >= 9, "offset {offset}: only {falls} falls seen");
    }
}
