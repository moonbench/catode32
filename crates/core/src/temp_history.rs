//! Each day's high and low temperature for the last two weeks: what the
//! Forecast's thermograph draws as history.
//!
//! The weather chain only runs forward. Each step's dice come from the step
//! number, but the next weather depends on the current weather and
//! temperature, and several weathers lead to the same next one, so past
//! days can't be worked out again. So the world keeps them, as a real
//! weather station does: a running high and low for today, set down at
//! midnight.
//!
//! Days the device was off all day stay empty: nothing is made up.
//!
//! Pure, so it's tested on the host.

/// Finished days kept: two weeks.
pub const HISTORY_DAYS: usize = 14;

/// A day's (high, low), C, rounded.
pub type HighLow = (i8, i8);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TempHistory {
    /// Finished days, indexed by day % `HISTORY_DAYS`.
    days: [Option<HighLow>; HISTORY_DAYS],
    /// Today so far, and which day today is.
    today: Option<(u32, HighLow)>,
}

impl Default for TempHistory {
    fn default() -> Self {
        Self::new()
    }
}

fn round(t: f32) -> i8 {
    let r = if t >= 0.0 { t + 0.5 } else { t - 0.5 };
    r.clamp(i8::MIN as f32 + 1.0, i8::MAX as f32) as i8
}

impl TempHistory {
    pub const fn new() -> Self {
        Self { days: [None; HISTORY_DAYS], today: None }
    }

    /// Note a temperature on `day`. A new day sets the last one down;
    /// days skipped in between are cleared, and time running backwards (a
    /// new pet, a debug change) clears everything.
    pub fn record(&mut self, day: u32, temp: f32) {
        let t = round(temp);
        match self.today {
            Some((d, (hi, lo))) if d == day => {
                self.today = Some((day, (hi.max(t), lo.min(t))));
                return;
            }
            Some((d, hl)) if d < day => {
                self.days[d as usize % HISTORY_DAYS] = Some(hl);
                let gap = (day - d).min(HISTORY_DAYS as u32 + 1);
                for k in 1..gap {
                    self.days[(d + k) as usize % HISTORY_DAYS] = None;
                }
            }
            Some(_) => self.days = [None; HISTORY_DAYS],
            None => {}
        }
        self.today = Some((day, (t, t)));
    }

    /// The day the history is up to, if it has begun.
    pub fn day(&self) -> Option<u32> {
        self.today.map(|(d, _)| d)
    }

    /// `day`'s high and low: today's so far, or a finished day's if it's
    /// still kept.
    pub fn day_at(&self, day: u32) -> Option<HighLow> {
        let (today, hl) = self.today?;
        if day == today {
            return Some(hl);
        }
        if day > today || today - day > HISTORY_DAYS as u32 {
            return None;
        }
        self.days[day as usize % HISTORY_DAYS]
    }

    /// Today's (day, so far), then the finished days oldest first, for
    /// saving.
    pub fn parts(&self) -> Option<((u32, HighLow), impl Iterator<Item = Option<HighLow>> + '_)> {
        let (today, hl) = self.today?;
        let past = (1..=HISTORY_DAYS as u32)
            .rev()
            .map(move |k| today.checked_sub(k).and_then(|d| self.day_at(d)));
        Some(((today, hl), past))
    }

    /// Rebuild from saved parts: today, then the finished days before it,
    /// oldest first.
    pub fn restore(today: u32, so_far: HighLow, past: impl Iterator<Item = Option<HighLow>>) -> Self {
        let mut h = Self::new();
        for (k, hl) in (1..=HISTORY_DAYS as u32).rev().zip(past) {
            if let Some(d) = today.checked_sub(k) {
                h.days[d as usize % HISTORY_DAYS] = hl;
            }
        }
        h.today = Some((today, so_far));
        h
    }
}
