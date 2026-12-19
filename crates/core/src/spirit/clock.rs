//! Real time as the cat lives it.
//!
//! The device has no wall clock: only time since boot, and a game day that
//! lasts 6 real hours. Yet the player's life runs on real days (a coffee
//! at 8, home at 6), so anything the cat learns about the player's routine
//! has to be measured in real time that carries on across boots.
//!
//! [`RealClock`] counts real seconds lived. It advances with real elapsed
//! time while the game runs (awake or screen-off), and on boot it adds the
//! time the device spent off, when that can be measured. On firmware the
//! RTC timer keeps counting through deep sleep and every reset except a
//! power-on (`platform::time::rtc_us`, marked in RTC RAM by
//! `platform::persist`). When the gap can't be measured (power loss, the
//! desktop simulator restarting) the clock keeps its saved value and the
//! cat has *lost track of time*: its sense of the time of day starts over
//! from [`RealClock::continuous_since`], and whatever it learned about the
//! hours of the day has to be learned again.
//!
//! The origin is arbitrary: hour 0 is not midnight, only "the same hour
//! each real day". That's all routine learning needs.

/// Real seconds in a day.
pub const DAY_SECS: u32 = 86_400;
/// Real seconds in an hour.
pub const HOUR_SECS: u32 = 3_600;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RealClock {
    /// Whole real seconds lived, from an arbitrary origin.
    secs: u32,
    /// Fraction of the next second.
    frac: f32,
    /// `secs` when the clock last became continuous: boot of a new cat,
    /// or the last time it lost track of time. The hour of the day only
    /// means something across days after this.
    continuous_since: u32,
}

/// What happened to the clock across a boot.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BootGap {
    /// The device was off (or asleep, or resetting) for this many seconds.
    Known(u32),
    /// The gap can't be known: power loss, or no RTC to ask.
    Unknown,
}

impl RealClock {
    pub const fn new() -> Self {
        Self {
            secs: 0,
            frac: 0.0,
            continuous_since: 0,
        }
    }

    /// Rebuild from saved values.
    pub const fn from_saved(secs: u32, continuous_since: u32) -> Self {
        Self {
            secs,
            frac: 0.0,
            continuous_since: if continuous_since > secs { secs } else { continuous_since },
        }
    }

    pub fn secs(&self) -> u32 {
        self.secs
    }

    pub fn continuous_since(&self) -> u32 {
        self.continuous_since
    }

    /// Real seconds the clock has run without losing track of time.
    pub fn continuous_secs(&self) -> u32 {
        self.secs - self.continuous_since
    }

    /// Real days lived (whole), from the arbitrary origin.
    pub fn day(&self) -> u32 {
        self.secs / DAY_SECS
    }

    /// Hour of the real day, 0..24, in the cat's own frame (not the wall
    /// clock's: see the module docs).
    pub fn hour(&self) -> u8 {
        ((self.secs % DAY_SECS) / HOUR_SECS) as u8
    }

    /// Advance by `dt` real seconds. Negative or non-finite steps are
    /// ignored.
    pub fn advance(&mut self, dt: f32) {
        if !(dt > 0.0) || !dt.is_finite() {
            return;
        }
        let total = self.frac + dt;
        let whole = total as u32;
        self.frac = total - whole as f32;
        self.secs = self.secs.saturating_add(whole);
    }

    /// Apply what happened while the device was off. A known gap moves the
    /// clock on; an unknown one leaves it where it was saved and starts a
    /// new continuous stretch.
    pub fn resume(&mut self, gap: BootGap) {
        match gap {
            BootGap::Known(s) => self.secs = self.secs.saturating_add(s),
            BootGap::Unknown => self.lose_track(),
        }
    }

    /// The cat has lost track of time.
    pub fn lose_track(&mut self) {
        self.continuous_since = self.secs;
    }
}

impl Default for RealClock {
    fn default() -> Self {
        Self::new()
    }
}

/// How far a clock mark may trail the loaded save and still be trusted. The
/// mark is refreshed every few seconds, so a save can land just after one.
pub const MARK_SLACK_SECS: u32 = 60;

/// The gap to add to a loaded clock reading `saved_secs`, from the last RTC
/// mark (`mark_secs` on the clock at `mark_rtc_us` on the RTC timer) and the
/// RTC timer now. `None` when the numbers don't add up: the RTC restarted
/// under the mark (a power-on or brownout), or the mark is from well before
/// the save.
pub fn gap_from_rtc(saved_secs: u32, mark_secs: u32, mark_rtc_us: u64, now_rtc_us: u64) -> Option<u32> {
    if now_rtc_us < mark_rtc_us || mark_secs.saturating_add(MARK_SLACK_SECS) < saved_secs {
        return None;
    }
    let since_mark = (now_rtc_us - mark_rtc_us) / 1_000_000;
    let now_secs = (mark_secs as u64).saturating_add(since_mark).min(u32::MAX as u64) as u32;
    Some(now_secs.saturating_sub(saved_secs))
}
