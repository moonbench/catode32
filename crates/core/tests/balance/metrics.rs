//! Summaries of runs: end values, daily ranges, trends, streaks, attribution.

use catode32_core::context::StatId;

use crate::scenarios::{Run, ScenarioResult};
use crate::sim::{stat_index, Sample, STATS};

/// Median, ignoring NaN (a missing value); NaN if nothing is left.
pub fn median(mut v: Vec<f32>) -> f32 {
    v.retain(|x| !x.is_nan());
    if v.is_empty() {
        return f32::NAN;
    }
    v.sort_by(|a, b| a.partial_cmp(b).unwrap());
    let n = v.len();
    if n % 2 == 1 {
        v[n / 2]
    } else {
        (v[n / 2 - 1] + v[n / 2]) / 2.0
    }
}

pub fn stat(s: &Sample, id: StatId) -> f32 {
    s.stats[stat_index(id)]
}

pub fn class_mean(s: &Sample, class: &[StatId]) -> f32 {
    class.iter().map(|&c| stat(s, c)).sum::<f32>() / class.len() as f32
}

/// The sample at (or just before) `t` hours.
pub fn at(run: &Run, t: f64) -> &Sample {
    let i = run.samples.partition_point(|s| s.t <= t + 1e-6);
    &run.samples[i.saturating_sub(1)]
}

/// Median of `f` over a run's last two days.
pub fn end_value(run: &Run, f: &dyn Fn(&Sample) -> f32) -> f32 {
    let from = run.hours - 48.0;
    median(run.samples.iter().filter(|s| s.t >= from).map(f).collect())
}

/// Median over seeds of `per_run`.
pub fn across(r: &ScenarioResult, per_run: &dyn Fn(&Run) -> f32) -> f32 {
    median(r.runs.iter().map(per_run).collect())
}

pub fn end_health(r: &ScenarioResult) -> f32 {
    across(r, &|run| end_value(run, &|s| s.health))
}

pub fn health_at(r: &ScenarioResult, t: f64) -> f32 {
    across(r, &|run| at(run, t).health)
}

/// Per real day: (min, max, mean) of `f`.
pub fn daily(run: &Run, f: &dyn Fn(&Sample) -> f32) -> Vec<(f32, f32, f32)> {
    let days = (run.hours / 24.0).ceil() as usize;
    (0..days)
        .map(|d| {
            let v: Vec<f32> = run
                .samples
                .iter()
                .filter(|s| s.t >= d as f64 * 24.0 && s.t < (d + 1) as f64 * 24.0)
                .map(f)
                .collect();
            let min = v.iter().cloned().fold(f32::INFINITY, f32::min);
            let max = v.iter().cloned().fold(f32::NEG_INFINITY, f32::max);
            let mean = v.iter().sum::<f32>() / v.len().max(1) as f32;
            (min, max, mean)
        })
        .collect()
}

/// Least-squares slope of `ys` per index step.
pub fn slope(ys: &[f32]) -> f32 {
    let n = ys.len() as f32;
    if n < 2.0 {
        return 0.0;
    }
    let mx = (n - 1.0) / 2.0;
    let my = ys.iter().sum::<f32>() / n;
    let mut num = 0.0;
    let mut den = 0.0;
    for (i, &y) in ys.iter().enumerate() {
        let dx = i as f32 - mx;
        num += dx * (y - my);
        den += dx * dx;
    }
    num / den
}

/// Per-day slope of the daily mean of `f`, from `from_day` on.
pub fn trend(run: &Run, from_day: usize, f: &dyn Fn(&Sample) -> f32) -> f32 {
    let means: Vec<f32> = daily(run, f).into_iter().skip(from_day).map(|d| d.2).collect();
    slope(&means)
}

/// Longest stretch (hours) during which `pred` holds on every sample.
pub fn longest_streak(run: &Run, pred: &dyn Fn(&Sample) -> bool) -> f64 {
    let mut best = 0.0f64;
    let mut start: Option<f64> = None;
    for s in &run.samples {
        if pred(s) {
            let st = *start.get_or_insert(s.t);
            best = best.max(s.t - st);
        } else {
            start = None;
        }
    }
    best
}

/// Share of samples where `pred` holds.
pub fn share(run: &Run, pred: &dyn Fn(&Sample) -> bool) -> f64 {
    run.samples.iter().filter(|s| pred(s)).count() as f64 / run.samples.len().max(1) as f64
}

pub fn is_player_source(source: &str) -> bool {
    source.starts_with("player:") || source.starts_with("minigame:") || source.starts_with("store:")
}

/// Average daily gain in `stat` from sources matching `pick`.
pub fn daily_gain(run: &Run, stat: StatId, pick: &dyn Fn(&str) -> bool) -> f64 {
    let i = stat_index(stat);
    let total: f64 = run
        .attribution
        .by_day
        .iter()
        .filter(|((_, src), _)| pick(src))
        .map(|(_, v)| v[i].0)
        .sum();
    total / (run.hours / 24.0)
}

/// Like `daily_gain`, but for what went into the care memory (slow stats).
pub fn daily_credit(run: &Run, stat: StatId, pick: &dyn Fn(&str) -> bool) -> f64 {
    let i = stat_index(stat);
    let total: f64 = run
        .attribution
        .credit_by_day
        .iter()
        .filter(|((_, src), _)| pick(src))
        .map(|(_, v)| v[i].0)
        .sum();
    total / (run.hours / 24.0)
}

pub fn all_stats() -> &'static [StatId] {
    &STATS
}

/// Share of a run's time with need `need` (0 fullness, 1 energy,
/// 2 cleanliness) in `band` (0 unmet, 1 between, 2 met).
pub fn need_share(run: &Run, need: usize, band: u8) -> f64 {
    let total: f64 = run.tells.values().sum();
    let hit: f64 = run.tells.iter().filter(|(k, _)| k.needs[need] == band).map(|(_, v)| v).sum();
    hit / total.max(1e-9)
}

/// Over `runs`: share of time `pred` holds while need `need` is in `band`,
/// and the total seconds spent in that band.
pub fn tell_share<'a>(
    runs: impl Iterator<Item = &'a Run>,
    need: usize,
    band: u8,
    pred: &dyn Fn(&crate::sim::TellKey) -> bool,
) -> (f64, f64) {
    let mut hit = 0.0;
    let mut total = 0.0;
    for run in runs {
        for (k, v) in &run.tells {
            if k.needs[need] == band {
                total += v;
                if pred(k) {
                    hit += v;
                }
            }
        }
    }
    (hit / total.max(1e-9), total)
}

/// Share of samples with sickness at or over 2.
pub fn sick_share(run: &Run) -> f64 {
    share(run, &|s| s.sickness >= 2.0)
}

/// Median hours from a player meal until the cat is hungry again, over the
/// meals where that happened before the next meal; and the share of meals
/// where it did.
pub fn meal_to_hungry(run: &Run) -> (Option<f64>, f64) {
    let meals: Vec<f64> = run.actions.iter().filter(|a| a.category == "feed").map(|a| a.t).collect();
    let mut hours = vec![];
    for (i, &t) in meals.iter().enumerate() {
        let next = meals.get(i + 1).copied().unwrap_or(run.hours);
        // Give the meal a moment to land.
        let from = t + 0.25;
        if let Some(s) = run.samples.iter().find(|s| s.t >= from && s.t < next && s.stats[0] < crate::expectations::HUNGRY) {
            hours.push((s.t - t) as f32);
        }
    }
    let share = hours.len() as f64 / meals.len().max(1) as f64;
    if hours.is_empty() {
        (None, share)
    } else {
        (Some(median(hours) as f64), share)
    }
}

/// When the player first picks up the device in the morning (05:00-11:00)
/// and after work (from 16:00), per day: (time, is_morning).
pub fn check_ins(run: &Run) -> Vec<(f64, bool)> {
    use crate::sim::START_REAL_HOUR;
    let mut out = vec![];
    let mut seen = std::collections::HashSet::new();
    for a in &run.actions {
        let clock = (START_REAL_HOUR + a.t).rem_euclid(24.0);
        let day = ((a.t + START_REAL_HOUR) / 24.0).floor() as i64;
        let slot = if (5.0..11.0).contains(&clock) {
            Some(true)
        } else if clock >= 16.0 {
            Some(false)
        } else {
            None
        };
        if let Some(morning) = slot {
            if seen.insert((day, morning)) {
                out.push((a.t, morning));
            }
        }
    }
    out
}
