//! Run-to-run comparison. Each run's key numbers go to
//! `target/balance/summary.tsv` (merged, so a `BALANCE_ONLY` run updates
//! just its scenarios). The report compares against `baseline.tsv` if one
//! is pinned (`BALANCE_PIN=1` pins the current run), else the previous
//! summary. Plain TSV so it needs no parser.

use std::collections::BTreeMap;
use std::path::PathBuf;

use crate::checks::{Check, Status};
use crate::metrics::*;
use crate::scenarios::ScenarioResult;
use crate::sim::STATS;

#[derive(Default, Clone)]
pub struct Summary {
    /// scenario key -> metric -> value
    pub metrics: BTreeMap<String, BTreeMap<String, f64>>,
    /// check id -> status
    pub checks: BTreeMap<String, String>,
}

pub fn status_name(s: Status) -> &'static str {
    match s {
        Status::Pass => "pass",
        Status::Warn => "warn",
        Status::Fail => "fail",
        Status::Skipped => "skip",
    }
}

/// The numbers worth comparing for one scenario.
pub fn scenario_metrics(r: &ScenarioResult) -> Vec<(String, f64)> {
    let med = |f: &dyn Fn(&crate::scenarios::Run) -> f64| -> f64 {
        median(r.runs.iter().map(|run| f(run) as f32).collect()) as f64
    };
    let mut out = vec![
        ("end health".to_string(), end_health(r) as f64),
        ("% hungry".to_string(), med(&|run| need_share(run, 0, 0) * 100.0)),
        ("% tired".to_string(), med(&|run| need_share(run, 1, 0) * 100.0)),
        ("% dirty".to_string(), med(&|run| need_share(run, 2, 0) * 100.0)),
        ("% sick".to_string(), med(&|run| sick_share(run) * 100.0)),
        ("meal → hungry (h)".to_string(), med(&|run| meal_to_hungry(run).0.unwrap_or(f64::NAN))),
    ];
    for (i, st) in STATS.iter().enumerate() {
        out.push((format!("end {}", st.name()), across(r, &|run| end_value(run, &|s| s.stats[i])) as f64));
    }
    // The hidden inner state: share of time per strongest feeling, and the
    // average slow mood (-1..1).
    for feeling in ["elated", "content", "distressed", "glum", "calm"] {
        out.push((
            format!("% {feeling}"),
            med(&|run| run.mood_secs.get(feeling).unwrap_or(&0.0) / (run.hours * 3600.0).max(1.0) * 100.0),
        ));
    }
    out.push(("avg mood".to_string(), med(&|run| run.mood_secs.get("mood").unwrap_or(&0.0) / (run.hours * 3600.0).max(1.0))));
    // Where it spends its time (curious cats patrol stale rooms).
    for room in crate::sim::ROOMS.iter().map(|r| r.1).chain(["cat bed", "furniture"]) {
        out.push((
            format!("% in {room}"),
            med(&|run| run.room_secs.get(room).unwrap_or(&0.0) / (run.hours * 3600.0).max(1.0) * 100.0),
        ));
    }
    // What life has written on the genome by the end (median across seeds).
    for key in ["strongest leaning", "top toy liking", "top food liking", "top room liking", "best spot", "moments"] {
        out.push((format!("end {key}"), med(&|run| *run.spirit_end.get(key).unwrap_or(&0.0))));
    }
    // The inner life, per real week (median across seeds).
    for event in SPIRIT_EVENTS {
        out.push((
            format!("{event} /wk"),
            med(&|run| *run.spirit_events.get(event).unwrap_or(&0) as f64 * 168.0 / run.hours.max(1.0)),
        ));
    }
    out
}

/// `spirit_events` keys reported per scenario.
const SPIRIT_EVENTS: &[&str] = &[
    "visit",
    "greet plain",
    "greet expected",
    "greet early",
    "greet reunion",
    "greet sulk",
    "greet startle",
    "wait",
    "found waiting",
    "startled",
    "investigating",
    "sniffing",
    "sulking",
    "stretching",
    "zoomies",
    "hiding",
    "room move",
    "dream",
    "spot walk",
];

impl Summary {
    pub fn from_run(results: &[ScenarioResult], checks: &[Check]) -> Self {
        let mut s = Summary::default();
        for r in results.iter().filter(|r| r.scenario.featured) {
            s.metrics.insert(r.scenario.key.to_string(), scenario_metrics(r).into_iter().collect());
        }
        for c in checks {
            if c.status != Status::Skipped {
                s.checks.insert(c.id.to_string(), status_name(c.status).to_string());
            }
        }
        s
    }

    fn parse(text: &str) -> Self {
        let mut s = Summary::default();
        for line in text.lines() {
            let f: Vec<&str> = line.split('\t').collect();
            match f.as_slice() {
                ["S", key, metric, v] => {
                    if let Ok(v) = v.parse::<f64>() {
                        s.metrics.entry(key.to_string()).or_default().insert(metric.to_string(), v);
                    }
                }
                ["C", id, status] => {
                    s.checks.insert(id.to_string(), status.to_string());
                }
                _ => {}
            }
        }
        s
    }

    fn render(&self) -> String {
        let mut o = String::from("# catode32 balance summary\n");
        for (key, m) in &self.metrics {
            for (metric, v) in m {
                o.push_str(&format!("S\t{key}\t{metric}\t{v}\n"));
            }
        }
        for (id, st) in &self.checks {
            o.push_str(&format!("C\t{id}\t{st}\n"));
        }
        o
    }

    /// This run on top of an older summary.
    fn merged_over(&self, older: &Summary) -> Summary {
        let mut m = older.clone();
        for (k, v) in &self.metrics {
            m.metrics.insert(k.clone(), v.clone());
        }
        for (k, v) in &self.checks {
            m.checks.insert(k.clone(), v.clone());
        }
        m
    }
}

fn dir() -> PathBuf {
    crate::report::out_dir()
}

fn load(name: &str) -> Option<Summary> {
    std::fs::read_to_string(dir().join(name)).ok().map(|t| Summary::parse(&t))
}

/// What to compare against: the pinned baseline, else the previous run.
pub fn comparison() -> Option<(Summary, &'static str)> {
    if let Some(b) = load("baseline.tsv") {
        return Some((b, "the pinned baseline"));
    }
    load("summary.tsv").map(|s| (s, "the previous run"))
}

/// Save this run (merged over the previous summary), and pin it as the
/// baseline if asked.
pub fn save(current: &Summary) {
    let _ = std::fs::create_dir_all(dir());
    let previous = load("summary.tsv").unwrap_or_default();
    let merged = current.merged_over(&previous);
    let _ = std::fs::write(dir().join("summary.tsv"), merged.render());
    if std::env::var("BALANCE_PIN").is_ok() {
        let _ = std::fs::write(dir().join("baseline.tsv"), merged.render());
    }
}
