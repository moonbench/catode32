//! Rhythms: what usually happens at each hour of the real day, learned
//! without keeping a single timestamp.
//!
//! - **Bins.** One byte per real hour holds a leaky count of "this happened
//!   in this hour", in fixed point ([`ONE`] = one day's credit).
//! - **Credit once a day.** An hour is credited at most once per real day
//!   (`credited` mask, cleared at day rollover), so a whole session of
//!   button presses is one visit. Each credit spills a little into the
//!   neighbouring hours, so 7:55 and 8:05 build the same habit.
//! - **Lazy decay.** Bins fade by [`DECAY`] per real day, applied in one
//!   step for however many days passed ([`Rhythm::roll_to`]), so nothing
//!   ticks while the device sleeps. Something done every day settles near
//!   `1 / (1 - DECAY)` = 5 credits.
//! - **Hysteresis.** An hour becomes *expected* once its bin passes
//!   [`ON`] (about four days running) and stops being expected only when it
//!   fades below [`OFF`] (about six days missed): the cat's beliefs don't
//!   flicker with one odd day.
//!
//! Hours are the cat's own (`spirit::clock`): when the clock loses track of
//! time, the rhythm is cleared and learned again.

#[cfg(not(feature = "desktop"))]
use micromath::F32Ext;

/// Fixed-point scale: one day's credit.
pub const ONE: f32 = 32.0;
/// Share of a bin kept per real day.
pub const DECAY: f32 = 0.8;
/// Share of a credit that spills into each neighbouring hour.
pub const SPILL: f32 = 0.25;
/// Credits (in days) at which an hour becomes expected.
pub const ON: f32 = 2.5;
/// Credits below which an expected hour stops being expected.
pub const OFF: f32 = 1.5;
/// Where a bin settles for something done every day.
pub const CEILING: f32 = 1.0 / (1.0 - DECAY);

const HOURS: usize = 24;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Rhythm {
    bins: [u8; HOURS],
    /// Hours the cat currently expects it in (bit per hour).
    expected: u32,
    /// Hours already credited today.
    credited: u32,
    /// Real day the bins were last decayed to.
    day: u32,
}

impl Rhythm {
    pub const fn new() -> Self {
        Self {
            bins: [0; HOURS],
            expected: 0,
            credited: 0,
            day: 0,
        }
    }

    /// Rebuild from saved parts.
    pub fn from_parts(bins: [u8; HOURS], expected: u32, credited: u32, day: u32) -> Self {
        let mask = (1u32 << HOURS) - 1;
        Self {
            bins,
            expected: expected & mask,
            credited: credited & mask,
            day,
        }
    }

    pub fn bins(&self) -> &[u8; HOURS] {
        &self.bins
    }
    pub fn expected_mask(&self) -> u32 {
        self.expected
    }
    pub fn credited_mask(&self) -> u32 {
        self.credited
    }
    pub fn day(&self) -> u32 {
        self.day
    }

    /// Forget everything (the cat lost track of time).
    pub fn clear(&mut self, day: u32) {
        *self = Self::new();
        self.day = day;
    }

    /// Bring the bins up to real day `day`, fading them for every day that
    /// passed. Earlier days (a clock that went backwards) just re-anchor.
    pub fn roll_to(&mut self, day: u32) {
        if day == self.day {
            return;
        }
        if day > self.day {
            let days = (day - self.day).min(64) as i32;
            let keep = DECAY.powi(days);
            for b in self.bins.iter_mut() {
                *b = (*b as f32 * keep + 0.5) as u8;
            }
            self.update_expected();
        }
        self.credited = 0;
        self.day = day;
    }

    /// It happened at `hour` on real day `day`. Counts once per hour per day.
    pub fn credit(&mut self, day: u32, hour: u8) {
        self.roll_to(day);
        let h = hour as usize % HOURS;
        if self.credited & (1 << h) != 0 {
            return;
        }
        self.credited |= 1 << h;
        self.add(h, ONE);
        self.add((h + 1) % HOURS, ONE * SPILL);
        self.add((h + HOURS - 1) % HOURS, ONE * SPILL);
        self.update_expected();
    }

    fn add(&mut self, h: usize, amount: f32) {
        let v = self.bins[h] as f32 + amount + 0.5;
        self.bins[h] = v.min(u8::MAX as f32) as u8;
    }

    fn update_expected(&mut self) {
        for (h, &b) in self.bins.iter().enumerate() {
            let days = b as f32 / ONE;
            if days >= ON {
                self.expected |= 1 << h;
            } else if days < OFF {
                self.expected &= !(1 << h);
            }
        }
    }

    /// Whether the cat expects it at `hour`.
    pub fn expects(&self, hour: u8) -> bool {
        self.expected & (1 << (hour as usize % HOURS)) != 0
    }

    /// Whether it's expected at `hour` or the hour either side.
    pub fn expects_near(&self, hour: u8) -> bool {
        let h = hour as usize % HOURS;
        self.expects(h as u8)
            || self.expects(((h + 1) % HOURS) as u8)
            || self.expects(((h + HOURS - 1) % HOURS) as u8)
    }

    /// Whether any hour is expected: the cat has learned some routine.
    pub fn has_routine(&self) -> bool {
        self.expected != 0
    }

    /// How likely it is at `hour`, 0..1 (1 = every day).
    pub fn likelihood(&self, hour: u8) -> f32 {
        (self.bins[hour as usize % HOURS] as f32 / ONE / CEILING).min(1.0)
    }
}

impl Default for Rhythm {
    fn default() -> Self {
        Self::new()
    }
}
