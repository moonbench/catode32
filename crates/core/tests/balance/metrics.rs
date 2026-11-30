//! Summaries of runs: end values, daily ranges, trends, streaks, attribution.

use catode32_core::context::StatId;

use crate::scenarios::{Run, ScenarioResult};
use crate::sim::{stat_index, Sample, STATS};

pub fn median(mut v: Vec<f32>) -> f32 {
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

pub fn all_stats() -> &'static [StatId] {
    &STATS
}
