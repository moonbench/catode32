//! What "balanced" means, in numbers. Edit these to match how the game
//! should feel; the checks in `checks.rs` read nothing else.
//!
//! Times are real-world hours (1 game day = 6 real hours). "End" values are
//! the median over a run's last 2 real days (to smooth out the daily
//! swing), then the median across seeds.

use catode32_core::context::StatId;

/// Stats that should rise and fall within a day.
pub const FAST: &[StatId] = &[
    StatId::Fullness,
    StatId::Energy,
    StatId::Comfort,
    StatId::Playfulness,
    StatId::Focus,
];

/// Stats that should move only with care (or neglect) sustained over days.
pub const SLOW: &[StatId] = &[
    StatId::Fulfillment,
    StatId::Cleanliness,
    StatId::Intelligence,
    StatId::Maturity,
    StatId::Affection,
    StatId::Fitness,
    StatId::Serenity,
];

/// Personality: should drift slowly, if at all.
pub const TRAIT: &[StatId] = &[
    StatId::Courage,
    StatId::Loyalty,
    StatId::Mischievousness,
    StatId::Curiosity,
    StatId::Sociability,
];

// --- H1: care beats neglect --------------------------------------------------

/// Each step down the care ladder (Routine > Feed-only once a day > Neglect)
/// should cost at least this much end health.
pub const CARE_LADDER_MARGIN: f32 = 5.0;
/// Devoted may land this far under Routine before it counts as "more care
/// doing worse".
pub const DEVOTED_SLACK: f32 = 3.0;

// --- H2: a cared-for pet trends up ------------------------------------------

/// From this day on, cared-for trends are judged (the first days settle in
/// from the adoption defaults).
pub const TREND_FROM_DAY: usize = 3;
/// Daily-mean health and slow-stat mean may slip at most this many points
/// per real day under good care.
pub const TREND_TOLERANCE_PER_DAY: f32 = 0.3;
/// Under good care, no fast stat's daily median falls below this.
pub const CARED_FAST_FLOOR: f32 = 25.0;

// --- H3: neglect decays ------------------------------------------------------

/// A pet neglected from adoption, by day 7.
pub const NEGLECT_DAY: f64 = 7.0;
pub const NEGLECT_HEALTH_MAX: f32 = 35.0;
pub const NEGLECT_FAST_MEAN_MAX: f32 = 40.0;
/// After 7 days of abandonment, health should have fallen at least this much.
pub const ABANDON_HEALTH_DROP: f32 = 20.0;
/// After 7 days of abandonment, at most this many fast + slow stats may
/// still be at or above where they were when care stopped.
pub const ABANDON_MAX_HOLDOUTS: usize = 2;

// --- H4: starvation timeline --------------------------------------------------

/// Fullness at or under this is "hungry".
pub const HUNGRY: f32 = 30.0;
/// 24 h after the last meal: fullness is hungry and health has fallen at
/// least this much ("things start getting bad").
pub const FAST_24H_HEALTH_DROP: f32 = 10.0;
/// 48 h after the last meal: sickness at least this ("certainly sick")...
pub const SICK: f32 = 5.0;
/// ...and at least this many fast + slow stats are poor.
pub const FAST_48H_POOR_COUNT: usize = 5;
pub const POOR: f32 = 30.0;

// --- H5: feeding often is fine -------------------------------------------------

/// Feeding every game day may cost at most this much end health vs Routine.
pub const PEDANTIC_SLACK: f32 = 3.0;

// --- H6: energy recovers -------------------------------------------------------

/// After exhaustion, energy is back to "stable" within this many real hours,
/// with no help from the player.
pub const ENERGY_STABLE: f32 = 50.0;
pub const ENERGY_RECOVERY_HOURS: f64 = 8.0;
/// Under good care, energy is under this at most this share of the time.
pub const CARED_ENERGY_LOW: f32 = 15.0;
pub const CARED_ENERGY_LOW_SHARE: f64 = 0.10;

// --- H7: no runaway ----------------------------------------------------------------

/// A stat within this of 0 or 100 is "pinned".
pub const PIN_MARGIN: f32 = 2.0;
/// Longest a stat may stay pinned under good care, in real days.
pub const PIN_MAX_DAYS: f64 = 3.0;
/// The daily swing of a stat, late in a run vs early, may grow by at most
/// this factor (plus `SWING_GROWTH_SLACK` points).
pub const SWING_GROWTH_MAX: f32 = 1.5;
pub const SWING_GROWTH_SLACK: f32 = 10.0;
/// In Neglect, no stat stays above this for more than `PIN_MAX_DAYS`.
pub const NEGLECT_HIGH: f32 = 90.0;

// --- H8: no death spiral -----------------------------------------------------------

/// After 7 days of neglect, devoted care should bring health to within this
/// of Devoted's own end health...
pub const RECOVERY_GAP: f32 = 10.0;
/// ...within this many days.
pub const RECOVERY_DAYS: f64 = 7.0;

// --- H9: self-care is real but weaker ---------------------------------------------

/// The neglected pet's own daily gains (hunting, self-grooming) must exceed
/// this, so it doesn't simply waste away.
pub const SELF_CARE_MIN_PER_DAY: f64 = 1.0;
/// ...and be at most this share of what Routine's player care provides.
pub const SELF_CARE_MAX_RATIO: f64 = 0.5;

// --- Soft: cadence fit (sweep) -----------------------------------------------------

/// End health at or above this is "doing well".
pub const GOOD: f32 = 60.0;
/// End health at or below this is "doing poorly".
pub const BAD: f32 = 40.0;
/// Feeding at these intervals (hours) with daily affection and play every 3
/// days should be doing well...
pub const GOOD_FEED_INTERVALS: &[f64] = &[6.0, 12.0];
/// ...and at these, doing poorly.
pub const BAD_FEED_INTERVALS: &[f64] = &[48.0];

// --- Soft: fast vs slow --------------------------------------------------------------

/// Median daily range (max - min within a real day), under Routine.
pub const FAST_MIN_SWING: f32 = 15.0;
pub const SLOW_MAX_SWING: f32 = 12.0;
pub const TRAIT_MAX_SWING: f32 = 6.0;

// --- Soft: leeway and environment -------------------------------------------------

/// Two days after a 48 h absence ends, health is within this of Routine.
pub const LEEWAY_GAP: f32 = 10.0;
/// Weather, plants, or season may move end health at most this much
/// compared with Routine.
pub const ENV_MAX_EFFECT: f32 = 15.0;
/// Self-care may provide at most this share of a care stat's gains under
/// Routine ("things should really depend on player care").
pub const SELF_SHARE_MAX: f64 = 0.6;
