//! Writes `target/balance/report.html` (self-contained: the data is inlined
//! as JSON and drawn by inline JS, no dependencies) and per-run CSVs under
//! `target/balance/csv/`.

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::path::PathBuf;

use crate::checks::{Check, Status};
use crate::expectations::{FAST, SLOW, TRAIT};
use crate::metrics::{at, end_health, median};
use crate::minigames::{Minigame, Perf};
use crate::scenarios::{Run, ScenarioResult, SWEEP_CARE, SWEEP_FEED, SWEEP_PLAY, sweep_key};
use crate::sim::STATS;

const TEMPLATE: &str = include_str!("report.html");

/// Report every this many hours (the sim samples every 15 minutes).
const CHART_STEP_H: f64 = 1.0;

pub fn out_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../target/balance")
}

/// What kind of thing caused a stat change, for the attribution chart.
pub const SOURCE_GROUPS: [&str; 8] = [
    "Player care",
    "Minigames & store",
    "Sleep & naps",
    "Hunting & foraging",
    "Self-grooming",
    "Metabolism",
    "Care memory",
    "Other behaviors",
];

fn source_group(src: &str) -> usize {
    if src.starts_with("player:") {
        0
    } else if src.starts_with("minigame:") || src.starts_with("store:") {
        1
    } else {
        match src {
            "sleeping" | "napping" => 2,
            "hunting" | "eating" | "drinking" | "gift_bringing" => 3,
            "self_grooming" => 4,
            "metabolism" => 5,
            "care_memory" => 6,
            _ => 7,
        }
    }
}

fn js_str(s: &str) -> String {
    let mut o = String::from("\"");
    for ch in s.chars() {
        match ch {
            '"' => o.push_str("\\\""),
            '\\' => o.push_str("\\\\"),
            '\n' => o.push_str("\\n"),
            '<' => o.push_str("\\u003c"),
            c if (c as u32) < 0x20 => {
                let _ = write!(o, "\\u{:04x}", c as u32);
            }
            c => o.push(c),
        }
    }
    o.push('"');
    o
}

fn num(v: f64) -> String {
    if v.is_finite() {
        let r = (v * 10.0).round() / 10.0;
        if r == r.trunc() {
            format!("{}", r as i64)
        } else {
            format!("{r:.1}")
        }
    } else {
        "null".into()
    }
}

fn arr(v: impl IntoIterator<Item = f64>) -> String {
    let items: Vec<String> = v.into_iter().map(num).collect();
    format!("[{}]", items.join(","))
}

/// Per chart time step: (median, min, max) across seeds of `f`.
fn band(r: &ScenarioResult, times: &[f64], f: &dyn Fn(&crate::sim::Sample) -> f32) -> String {
    let mut med = vec![];
    let mut lo = vec![];
    let mut hi = vec![];
    for &t in times {
        let v: Vec<f32> = r.runs.iter().map(|run| f(at(run, t))).collect();
        lo.push(v.iter().cloned().fold(f32::INFINITY, f32::min) as f64);
        hi.push(v.iter().cloned().fold(f32::NEG_INFINITY, f32::max) as f64);
        med.push(median(v) as f64);
    }
    format!("{{\"med\":{},\"lo\":{},\"hi\":{}}}", arr(med), arr(lo), arr(hi))
}

fn scenario_json(r: &ScenarioResult) -> String {
    let hours = r.runs[0].hours;
    let n = (hours / CHART_STEP_H).floor() as usize;
    let times: Vec<f64> = (0..=n).map(|i| i as f64 * CHART_STEP_H).collect();
    let mut series = vec![
        format!("\"health\":{}", band(r, &times, &|s| s.health)),
        format!("\"sickness\":{}", band(r, &times, &|s| s.sickness)),
    ];
    for (i, st) in STATS.iter().enumerate() {
        series.push(format!("{}:{}", js_str(st.name()), band(r, &times, &move |s| s.stats[i])));
    }

    // Player actions from the first seed (the others are the same routine,
    // jittered).
    let actions: Vec<String> = r.runs[0]
        .actions
        .iter()
        .map(|a| format!("[{},{},{}]", num(a.t), js_str(a.category), js_str(&a.label)))
        .collect();

    // Attribution: per stat, per source group, median over seeds of the
    // average daily (gain, loss).
    let mut attribution = vec![];
    for (i, st) in STATS.iter().enumerate() {
        let mut groups = vec![];
        for g in 0..SOURCE_GROUPS.len() {
            let per_run = |run: &Run, gain: bool| -> f32 {
                let total: f64 = run
                    .attribution
                    .by_day
                    .iter()
                    .filter(|((_, src), _)| source_group(src) == g)
                    .map(|(_, v)| if gain { v[i].0 } else { v[i].1 })
                    .sum();
                (total / (run.hours / 24.0)) as f32
            };
            let gain = median(r.runs.iter().map(|run| per_run(run, true)).collect()) as f64;
            let loss = median(r.runs.iter().map(|run| per_run(run, false)).collect()) as f64;
            groups.push(format!("[{},{}]", num(gain), num(loss)));
        }
        attribution.push(format!("{}:[{}]", js_str(st.name()), groups.join(",")));
    }

    // Share of time per behavior, across all seeds.
    let mut btime: BTreeMap<&str, f64> = BTreeMap::new();
    let mut total = 0.0;
    for run in &r.runs {
        for ((_, name), secs) in &run.behavior_time {
            *btime.entry(name).or_default() += secs;
            total += secs;
        }
    }
    let mut bt: Vec<(&str, f64)> = btime.into_iter().collect();
    bt.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap());
    let behaviors: Vec<String> = bt
        .iter()
        .map(|(n, s)| format!("[{},{}]", js_str(n), num(s / total * 1000.0) /* per-mille */))
        .collect();

    format!(
        "{{\"key\":{},\"title\":{},\"about\":{},\"calendar\":{},\"hours\":{},\"step\":{},\"endHealth\":{},\"series\":{{{}}},\"actions\":[{}],\"attribution\":{{{}}},\"behaviors\":[{}]}}",
        js_str(r.scenario.key),
        js_str(r.scenario.title),
        js_str(r.scenario.about),
        js_str(r.scenario.routine.calendar.name),
        num(hours),
        num(CHART_STEP_H),
        num(end_health(r) as f64),
        series.join(","),
        actions.join(","),
        attribution.join(","),
        behaviors.join(","),
    )
}

fn write_csvs(results: &[ScenarioResult]) {
    let dir = out_dir().join("csv");
    let _ = std::fs::remove_dir_all(&dir);
    let _ = std::fs::create_dir_all(&dir);
    for r in results.iter().filter(|r| r.scenario.featured) {
        for run in &r.runs {
            let mut s = String::from("hours,health,sickness");
            for st in STATS.iter() {
                s.push(',');
                s.push_str(st.name());
            }
            s.push_str(",game_hour,weather,room,behavior\n");
            for x in &run.samples {
                let _ = write!(s, "{:.2},{:.2},{:.2}", x.t, x.health, x.sickness);
                for v in x.stats {
                    let _ = write!(s, ",{v:.2}");
                }
                let _ = writeln!(s, ",{},{:?},{:?},{}", x.game_hour, x.weather, x.scene, x.behavior);
            }
            let _ = std::fs::write(dir.join(format!("{}_{:x}.csv", r.scenario.key, run.seed)), s);
        }
        let mut a = String::from("hours,category,action\n");
        for m in &r.runs[0].actions {
            let _ = writeln!(a, "{:.3},{},{}", m.t, m.category, m.label);
        }
        let _ = std::fs::write(dir.join(format!("{}_actions.csv", r.scenario.key)), a);

        // Per source (behavior or player action): average gain and loss per
        // real day for each stat, summed over seeds then divided by them.
        // `_sources.csv` is what moved the stats; `_credit.csv` what went
        // into the slow stats' care memory.
        let days: f64 = r.runs.iter().map(|run| run.hours / 24.0).sum();
        for (name, pick) in [
            ("sources", (|a: &crate::sim::Attribution| &a.by_day) as fn(&crate::sim::Attribution) -> &std::collections::HashMap<(usize, &'static str), [(f64, f64); 17]>),
            ("credit", |a: &crate::sim::Attribution| &a.credit_by_day),
        ] {
            let mut by_src: BTreeMap<&str, [(f64, f64); 17]> = BTreeMap::new();
            for run in &r.runs {
                for ((_, src), v) in pick(&run.attribution) {
                    let e = by_src.entry(src).or_insert([(0.0, 0.0); 17]);
                    for i in 0..17 {
                        e[i].0 += v[i].0;
                        e[i].1 += v[i].1;
                    }
                }
            }
            let mut s = String::from("source");
            for st in STATS.iter() {
                let _ = write!(s, ",{0}+,{0}-", st.name());
            }
            s.push('\n');
            for (src, v) in &by_src {
                s.push_str(src);
                for (g, l) in v {
                    let _ = write!(s, ",{:.2},{:.2}", g / days, l / days);
                }
                s.push('\n');
            }
            let _ = std::fs::write(dir.join(format!("{}_{name}.csv", r.scenario.key)), s);
        }
    }
}

pub fn write(
    results: &[ScenarioResult],
    checks: &[Check],
    summary: &crate::history::Summary,
    previous: Option<&(crate::history::Summary, &'static str)>,
    days: f64,
    seeds: u64,
    elapsed: std::time::Duration,
) -> PathBuf {
    let dir = out_dir();
    let _ = std::fs::create_dir_all(&dir);
    write_csvs(results);

    let checks_json: Vec<String> = checks
        .iter()
        .map(|c| {
            let status = match c.status {
                Status::Pass => "pass",
                Status::Warn => "warn",
                Status::Fail => "fail",
                Status::Skipped => "skip",
            };
            let details: Vec<String> = c.details.iter().map(|d| js_str(d)).collect();
            format!(
                "{{\"id\":{},\"title\":{},\"hard\":{},\"status\":\"{}\",\"details\":[{}]}}",
                js_str(c.id),
                js_str(c.title),
                c.hard,
                status,
                details.join(",")
            )
        })
        .collect();

    let scen: Vec<String> = results.iter().filter(|r| r.scenario.featured).map(scenario_json).collect();

    let mut sweep_cells = vec![];
    let by_key: BTreeMap<&str, &ScenarioResult> = results.iter().map(|r| (r.scenario.key, r)).collect();
    for &f in &SWEEP_FEED {
        for &c in &SWEEP_CARE {
            for &p in &SWEEP_PLAY {
                if let Some(r) = by_key.get(sweep_key(f, c, p).as_str()) {
                    let sick = median(r.runs.iter().map(|run| crate::metrics::end_value(run, &|s| s.sickness)).collect());
                    sweep_cells.push(format!(
                        "[{},{},{},{},{}]",
                        num(f),
                        num(c),
                        num(p),
                        num(end_health(r) as f64),
                        num(sick as f64)
                    ));
                }
            }
        }
    }

    let mut games = vec![];
    for &g in Minigame::ALL {
        let (reward, minutes) = g.session(Perf::Typical);
        let stats: Vec<String> = reward
            .stats
            .iter()
            .map(|(s, v)| format!("[{},{}]", js_str(s.name()), num(*v as f64)))
            .collect();
        games.push(format!(
            "{{\"name\":{},\"minutes\":{},\"coins\":{},\"stats\":[{}]}}",
            js_str(g.name()),
            num(minutes),
            reward.coins,
            stats.join(",")
        ));
    }

    let class = |c: &[catode32_core::context::StatId]| -> String {
        let v: Vec<String> = c.iter().map(|s| js_str(s.name())).collect();
        format!("[{}]", v.join(","))
    };
    let stat_names: Vec<String> = STATS.iter().map(|s| js_str(s.name())).collect();

    let data = format!(
        "{{\"meta\":{{\"days\":{},\"seeds\":{},\"elapsed\":{},\"runs\":{}}},\"checks\":[{}],\"stats\":[{}],\"classes\":{{\"fast\":{},\"slow\":{},\"trait\":{}}},\"groups\":[{}],\"scenarios\":[{}],\"sweep\":{{\"feed\":{},\"care\":{},\"play\":{},\"cells\":[{}]}},\"minigames\":[{}]}}",
        num(days),
        seeds,
        num(elapsed.as_secs_f64()),
        results.iter().map(|r| r.runs.len()).sum::<usize>(),
        checks_json.join(","),
        stat_names.join(","),
        class(FAST),
        class(SLOW),
        class(TRAIT),
        SOURCE_GROUPS.iter().map(|g| js_str(g)).collect::<Vec<_>>().join(","),
        scen.join(","),
        arr(SWEEP_FEED.iter().copied()),
        arr(SWEEP_CARE.iter().copied()),
        arr(SWEEP_PLAY.iter().copied()),
        sweep_cells.join(","),
        games.join(","),
    );
    // Comparison and the new tables, appended as extra top-level fields.
    let summary_json = |s: &crate::history::Summary| -> String {
        let scen: Vec<String> = s
            .metrics
            .iter()
            .map(|(k, m)| {
                let fields: Vec<String> = m.iter().map(|(name, v)| format!("{}:{}", js_str(name), num(*v))).collect();
                format!("{}:{{{}}}", js_str(k), fields.join(","))
            })
            .collect();
        let checks: Vec<String> = s.checks.iter().map(|(k, v)| format!("{}:{}", js_str(k), js_str(v))).collect();
        format!("{{\"metrics\":{{{}}},\"checks\":{{{}}}}}", scen.join(","), checks.join(","))
    };
    let prev = match previous {
        Some((p, label)) => format!("{{\"source\":{},\"data\":{}}}", js_str(label), summary_json(p)),
        None => "null".into(),
    };
    let tells: Vec<String> = crate::expectations::TELLS
        .iter()
        .zip(crate::checks::tell_table(results))
        .map(|(t, (unmet, met, share))| {
            format!(
                "[{},{},{},{},{}]",
                js_str(crate::expectations::NEED_NAMES[t.need]),
                js_str(t.label),
                num(unmet * 100.0),
                num(met * 100.0),
                num(share * 100.0)
            )
        })
        .collect();
    let data = format!(
        "{},\"current\":{},\"prev\":{},\"tells\":[{}]}}",
        &data[..data.len() - 1],
        summary_json(summary),
        prev,
        tells.join(",")
    );
    let html = TEMPLATE.replace("/*__DATA__*/null", &data);
    let path = dir.join("report.html");
    std::fs::write(&path, html).expect("write report");
    path.canonicalize().unwrap_or(path)
}
