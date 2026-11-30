//! The tiered checks. Hard checks fail the run; soft checks are warnings
//! shown in the report.

use std::collections::HashMap;

use catode32_core::context::StatId;

use crate::expectations::*;
use crate::metrics::*;
use crate::scenarios::{sweep_key, ScenarioResult, SWEEP_CARE, SWEEP_FEED, SWEEP_PLAY};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Status {
    Pass,
    Warn,
    Fail,
    /// A scenario it needs wasn't run (BALANCE_ONLY).
    Skipped,
}

pub struct Check {
    pub id: &'static str,
    pub title: &'static str,
    pub hard: bool,
    pub status: Status,
    /// One line per finding, worst first.
    pub details: Vec<String>,
}

struct Checker<'a> {
    by_key: HashMap<&'a str, &'a ScenarioResult>,
    out: Vec<Check>,
}

fn name(s: StatId) -> &'static str {
    s.name()
}

impl<'a> Checker<'a> {
    fn get(&self, keys: &[&str]) -> Option<Vec<&'a ScenarioResult>> {
        keys.iter().map(|k| self.by_key.get(k).copied()).collect()
    }

    fn push(&mut self, id: &'static str, title: &'static str, hard: bool, problems: Vec<String>, notes: Vec<String>) {
        let status = if problems.is_empty() {
            Status::Pass
        } else if hard {
            Status::Fail
        } else {
            Status::Warn
        };
        let mut details = problems;
        details.extend(notes);
        self.out.push(Check { id, title, hard, status, details });
    }

    fn skip(&mut self, id: &'static str, title: &'static str, hard: bool) {
        self.out.push(Check { id, title, hard, status: Status::Skipped, details: vec![] });
    }
}

macro_rules! need {
    ($c:expr, $id:expr, $title:expr, $hard:expr, [$($k:expr),+]) => {
        match $c.get(&[$($k),+]) {
            Some(v) => v,
            None => {
                $c.skip($id, $title, $hard);
                return;
            }
        }
    };
}

pub fn run_checks(results: &[ScenarioResult]) -> Vec<Check> {
    let mut c = Checker {
        by_key: results.iter().map(|r| (r.scenario.key, r)).collect(),
        out: Vec::new(),
    };
    h1_care_ladder(&mut c);
    h2_cared_trends_up(&mut c);
    h3_neglect_decays(&mut c);
    h4_starvation(&mut c);
    h5_pedantic(&mut c);
    h6_energy_recovers(&mut c);
    h7_no_runaway(&mut c);
    h8_recovery(&mut c);
    h9_self_care(&mut c);
    s1_cadence(&mut c);
    s2_fast_vs_slow(&mut c);
    s3_self_share(&mut c);
    s4_environment(&mut c);
    s5_leeway(&mut c);
    s6_harness(&mut c, results);
    c.out
}

fn h1_care_ladder(c: &mut Checker) {
    const ID: &str = "H1";
    const T: &str = "Care beats neglect";
    let v = need!(c, ID, T, true, ["devoted", "routine", "minimal", "neglect"]);
    let (dev, rou, min, neg) = (v[0], v[1], v[2], v[3]);
    let h = |r| end_health(r);
    let mut problems = vec![];
    let notes = vec![format!(
        "End health: devoted {:.1}, routine {:.1}, feed-once {:.1}, neglect {:.1}",
        h(dev), h(rou), h(min), h(neg)
    )];
    if h(dev) < h(rou) - DEVOTED_SLACK {
        problems.push(format!("Devoted ({:.1}) ends below Routine ({:.1})", h(dev), h(rou)));
    }
    if h(rou) < h(min) + CARE_LADDER_MARGIN {
        problems.push(format!("Routine ({:.1}) isn't clearly above feed-once ({:.1})", h(rou), h(min)));
    }
    if h(min) < h(neg) + CARE_LADDER_MARGIN {
        problems.push(format!("Feed-once ({:.1}) isn't clearly above neglect ({:.1})", h(min), h(neg)));
    }
    for (class, label) in [(FAST, "fast"), (SLOW, "slow")] {
        let rv = across(rou, &|r| end_value(r, &|s| class_mean(s, class)));
        let nv = across(neg, &|r| end_value(r, &|s| class_mean(s, class)));
        if rv < nv + CARE_LADDER_MARGIN {
            problems.push(format!("Routine's {label}-stat mean ({rv:.1}) isn't clearly above neglect's ({nv:.1})"));
        }
    }
    c.push(ID, T, true, problems, notes);
}

fn h2_cared_trends_up(c: &mut Checker) {
    const ID: &str = "H2";
    const T: &str = "A cared-for pet trends up and stays up";
    let v = need!(c, ID, T, true, ["devoted", "routine"]);
    let mut problems = vec![];
    let mut notes = vec![];
    for r in v {
        let who = r.scenario.title;
        let hs = across(r, &|run| trend(run, TREND_FROM_DAY, &|s| s.health));
        let ss = across(r, &|run| trend(run, TREND_FROM_DAY, &|s| class_mean(s, SLOW)));
        notes.push(format!("{who}: health {hs:+.2}/day, slow stats {ss:+.2}/day from day {TREND_FROM_DAY}"));
        if hs < -TREND_TOLERANCE_PER_DAY {
            problems.push(format!("{who}: health trends down {hs:+.2}/day"));
        }
        if ss < -TREND_TOLERANCE_PER_DAY {
            problems.push(format!("{who}: slow stats trend down {ss:+.2}/day"));
        }
        for &st in FAST {
            let worst = across(r, &|run| {
                daily(run, &|s| stat(s, st))
                    .iter()
                    .skip(2)
                    .map(|d| (d.0 + d.1) / 2.0)
                    .fold(f32::INFINITY, f32::min)
            });
            if worst < CARED_FAST_FLOOR {
                problems.push(format!("{who}: {} has a day centred at {worst:.1} (floor {CARED_FAST_FLOOR})", name(st)));
            }
        }
    }
    c.push(ID, T, true, problems, notes);
}

fn h3_neglect_decays(c: &mut Checker) {
    const ID: &str = "H3";
    const T: &str = "A neglected pet declines";
    let v = need!(c, ID, T, true, ["neglect", "abandoned"]);
    let (neg, ab) = (v[0], v[1]);
    let mut problems = vec![];
    let mut notes = vec![];
    let t = NEGLECT_DAY * 24.0;
    let h = health_at(neg, t);
    let fm = across(neg, &|r| class_mean(at(r, t), FAST));
    let sick = across(neg, &|r| at(r, t).sickness);
    notes.push(format!("Neglect at day {NEGLECT_DAY}: health {h:.1}, fast mean {fm:.1}, sickness {sick:.1}"));
    if h > NEGLECT_HEALTH_MAX {
        problems.push(format!("Neglected pet's health is {h:.1} at day {NEGLECT_DAY} (max {NEGLECT_HEALTH_MAX})"));
    }
    if fm > NEGLECT_FAST_MEAN_MAX {
        problems.push(format!("Neglected pet's fast stats average {fm:.1} (max {NEGLECT_FAST_MEAN_MAX})"));
    }
    if sick <= 0.0 {
        problems.push("Neglected pet never got sick".into());
    }
    // Abandoned: compare day 7 (care stops) with day 14.
    let stop = 7.0 * 24.0;
    let later = stop + 7.0 * 24.0;
    let drop = health_at(ab, stop) - health_at(ab, later);
    notes.push(format!("Abandoned: health {:.1} → {:.1} over the first week alone", health_at(ab, stop), health_at(ab, later)));
    if drop < ABANDON_HEALTH_DROP {
        problems.push(format!("Abandoned pet's health fell only {drop:.1} in a week (want {ABANDON_HEALTH_DROP})"));
    }
    let mut holdouts = vec![];
    for &st in FAST.iter().chain(SLOW) {
        let before = across(ab, &|r| stat(at(r, stop), st));
        let after = across(ab, &|r| stat(at(r, later), st));
        if after >= before {
            holdouts.push(format!("{} {before:.0}→{after:.0}", name(st)));
        }
    }
    if holdouts.len() > ABANDON_MAX_HOLDOUTS {
        problems.push(format!("After a week alone these held or rose: {}", holdouts.join(", ")));
    } else if !holdouts.is_empty() {
        notes.push(format!("Held or rose while abandoned: {}", holdouts.join(", ")));
    }
    c.push(ID, T, true, problems, notes);
}

fn h4_starvation(c: &mut Checker) {
    const ID: &str = "H4";
    const T: &str = "Missed meals: bad at 24 h, sick by 48 h";
    let v = need!(c, ID, T, true, ["fasting"]);
    let f = v[0];
    let mut problems = vec![];
    let mut notes = vec![];
    // Each seed's last meal.
    let last_meal = |run: &crate::scenarios::Run| {
        run.actions.iter().filter(|a| a.category == "feed").map(|a| a.t).fold(0.0, f64::max)
    };
    let h0 = across(f, &|r| at(r, last_meal(r)).health);
    let mut row = vec![];
    for dt in [12.0, 24.0, 36.0, 48.0, 72.0] {
        let full = across(f, &|r| stat(at(r, last_meal(r) + dt), StatId::Fullness));
        let hh = across(f, &|r| at(r, last_meal(r) + dt).health);
        let sick = across(f, &|r| at(r, last_meal(r) + dt).sickness);
        row.push(format!("+{dt:.0} h: fullness {full:.0}, health {hh:.0}, sickness {sick:.1}"));
    }
    notes.push(format!("At last meal health {h0:.0}; {}", row.join("; ")));
    let full24 = across(f, &|r| stat(at(r, last_meal(r) + 24.0), StatId::Fullness));
    let h24 = across(f, &|r| at(r, last_meal(r) + 24.0).health);
    if full24 > HUNGRY {
        problems.push(format!("24 h after the last meal fullness is still {full24:.1} (hungry ≤ {HUNGRY})"));
    }
    if h0 - h24 < FAST_24H_HEALTH_DROP {
        problems.push(format!("24 h after the last meal health fell only {:.1} (want {FAST_24H_HEALTH_DROP})", h0 - h24));
    }
    let sick48 = across(f, &|r| at(r, last_meal(r) + 48.0).sickness);
    if sick48 < SICK {
        problems.push(format!("48 h after the last meal sickness is {sick48:.1} (sick ≥ {SICK})"));
    }
    let poor48 = across(f, &|r| {
        let s = at(r, last_meal(r) + 48.0);
        FAST.iter().chain(SLOW).filter(|&&st| stat(s, st) < POOR).count() as f32
    });
    if (poor48 as usize) < FAST_48H_POOR_COUNT {
        problems.push(format!("48 h after the last meal only {poor48:.0} stats are poor (want {FAST_48H_POOR_COUNT})"));
    }
    c.push(ID, T, true, problems, notes);
}

fn h5_pedantic(c: &mut Checker) {
    const ID: &str = "H5";
    const T: &str = "Feeding every game day is fine";
    let v = need!(c, ID, T, true, ["pedantic", "routine"]);
    let (p, r) = (v[0], v[1]);
    let (hp, hr) = (end_health(p), end_health(r));
    let sp = across(p, &|run| end_value(run, &|s| s.sickness));
    let sr = across(r, &|run| end_value(run, &|s| s.sickness));
    let mut problems = vec![];
    if hp < hr - PEDANTIC_SLACK {
        problems.push(format!("Feeding every ~6 h ends at health {hp:.1}, below Routine's {hr:.1}"));
    }
    if sp > sr + 0.5 {
        problems.push(format!("Feeding every ~6 h makes the pet sicker ({sp:.1} vs {sr:.1})"));
    }
    c.push(ID, T, true, problems, vec![format!("End health: pedantic {hp:.1}, routine {hr:.1}")]);
}

fn h6_energy_recovers(c: &mut Checker) {
    const ID: &str = "H6";
    const T: &str = "Energy recovers through sleep";
    let mut problems = vec![];
    let mut notes = vec![];
    if let Some(v) = c.get(&["exhaustion"]) {
        let ex = v[0];
        let mut recover = vec![];
        let mut lows = vec![];
        for run in &ex.runs {
            let burst_end = run.actions.iter().filter(|a| a.t >= 26.0).map(|a| a.t).take_while(|&t| t < 30.0).fold(26.0, f64::max);
            let low = at(run, burst_end).stats[1];
            lows.push(low);
            let back = run.samples.iter().find(|s| s.t > burst_end && s.stats[1] >= ENERGY_STABLE).map(|s| s.t - burst_end);
            recover.push(back.unwrap_or(f64::INFINITY) as f32);
        }
        let low = median(lows);
        let rec = median(recover) as f64;
        notes.push(format!("Exhaustion: energy {low:.0} after the burst, back to {ENERGY_STABLE} in {rec:.1} h (median)"));
        if low > 25.0 {
            problems.push(format!("The burst only brought energy down to {low:.0}; play and minigames barely drain it"));
        }
        if rec > ENERGY_RECOVERY_HOURS {
            problems.push(format!("Energy took {rec:.1} h to get back to {ENERGY_STABLE} (max {ENERGY_RECOVERY_HOURS})"));
        }
    }
    for key in ["devoted", "routine"] {
        if let Some(v) = c.get(&[key]) {
            let r = v[0];
            let sh = median(r.runs.iter().map(|run| share(run, &|s| s.stats[1] < CARED_ENERGY_LOW) as f32).collect());
            if sh as f64 > CARED_ENERGY_LOW_SHARE {
                problems.push(format!("{}: energy under {CARED_ENERGY_LOW} {:.0}% of the time", r.scenario.title, sh * 100.0));
            }
        }
    }
    if c.get(&["exhaustion"]).is_none() && c.get(&["routine"]).is_none() {
        c.skip(ID, T, true);
        return;
    }
    c.push(ID, T, true, problems, notes);
}

fn h7_no_runaway(c: &mut Checker) {
    const ID: &str = "H7";
    const T: &str = "No runaway or pinned stats";
    let mut problems = vec![];
    let mut notes = vec![];
    let mut ran = false;
    for key in ["devoted", "routine", "pedantic", "leeway"] {
        let Some(v) = c.get(&[key]) else { continue };
        ran = true;
        let r = v[0];
        for (i, &st) in all_stats().iter().enumerate() {
            let pinned = median(r.runs.iter().map(|run| {
                longest_streak(run, &|s| s.stats[i] <= PIN_MARGIN || s.stats[i] >= 100.0 - PIN_MARGIN) as f32
            }).collect()) as f64;
            if pinned > PIN_MAX_DAYS * 24.0 {
                problems.push(format!("{}: {} pinned at a limit for {:.1} days", r.scenario.title, name(st), pinned / 24.0));
            }
            let growth = median(r.runs.iter().map(|run| {
                let d = daily(run, &|s| s.stats[i]);
                let n = d.len();
                if n < 6 {
                    return 0.0;
                }
                let early = d[1..4].iter().map(|x| x.1 - x.0).sum::<f32>() / 3.0;
                let late = d[n - 3..].iter().map(|x| x.1 - x.0).sum::<f32>() / 3.0;
                late - (early * SWING_GROWTH_MAX + SWING_GROWTH_SLACK)
            }).collect());
            if growth > 0.0 {
                problems.push(format!("{}: {}'s daily swing keeps growing", r.scenario.title, name(st)));
            }
        }
    }
    if let Some(v) = c.get(&["neglect"]) {
        ran = true;
        for (i, &st) in all_stats().iter().enumerate() {
            let high = median(v[0].runs.iter().map(|run| longest_streak(run, &|s| s.stats[i] >= NEGLECT_HIGH) as f32).collect()) as f64;
            if high > PIN_MAX_DAYS * 24.0 {
                problems.push(format!("Neglect: {} stays above {NEGLECT_HIGH} for {:.1} days", name(st), high / 24.0));
            }
        }
    }
    if !ran {
        c.skip(ID, T, true);
        return;
    }
    if problems.is_empty() {
        notes.push("No stat pinned or oscillating out of control.".into());
    }
    c.push(ID, T, true, problems, notes);
}

fn h8_recovery(c: &mut Checker) {
    const ID: &str = "H8";
    const T: &str = "A neglected pet can be nursed back";
    let v = need!(c, ID, T, true, ["recovery", "devoted"]);
    let (rec, dev) = (v[0], v[1]);
    let target = end_health(dev) - RECOVERY_GAP;
    let start = 7.0 * 24.0;
    let days_to = median(rec.runs.iter().map(|run| {
        run.samples.iter().find(|s| s.t > start && s.health >= target).map(|s| ((s.t - start) / 24.0) as f32).unwrap_or(f32::INFINITY)
    }).collect()) as f64;
    let mut problems = vec![];
    if days_to > RECOVERY_DAYS {
        problems.push(format!("Health took {days_to:.1} days of devoted care to reach {target:.0} (max {RECOVERY_DAYS})"));
    }
    let notes = vec![format!(
        "Health {:.1} when care began; reached {target:.0} after {days_to:.1} days; ended at {:.1}",
        health_at(rec, start),
        end_health(rec)
    )];
    c.push(ID, T, true, problems, notes);
}

fn h9_self_care(c: &mut Checker) {
    const ID: &str = "H9";
    const T: &str = "Self-care exists but is weaker than the player's";
    let v = need!(c, ID, T, true, ["neglect", "routine"]);
    let (neg, rou) = (v[0], v[1]);
    let mut problems = vec![];
    let mut notes = vec![];
    for (stat, own, player) in [
        (StatId::Fullness, &["eating", "hunting"][..], "player:feed"),
        (StatId::Cleanliness, &["self_grooming"][..], "player:groom"),
    ] {
        let self_gain = median(neg.runs.iter().map(|r| daily_gain(r, stat, &|src| own.contains(&src)) as f32).collect()) as f64;
        let player_gain = median(rou.runs.iter().map(|r| daily_gain(r, stat, &|src| src == player) as f32).collect()) as f64;
        notes.push(format!(
            "{}: neglected pet gains {self_gain:.1}/day on its own; Routine's player gives {player_gain:.1}/day",
            name(stat)
        ));
        if self_gain < SELF_CARE_MIN_PER_DAY {
            problems.push(format!("{}: the neglected pet gains only {self_gain:.1}/day on its own", name(stat)));
        }
        if self_gain > player_gain * SELF_CARE_MAX_RATIO {
            problems.push(format!(
                "{}: self-care ({self_gain:.1}/day) is over {:.0}% of player care ({player_gain:.1}/day)",
                name(stat),
                SELF_CARE_MAX_RATIO * 100.0
            ));
        }
    }
    c.push(ID, T, true, problems, notes);
}

fn s1_cadence(c: &mut Checker) {
    const ID: &str = "S1";
    const T: &str = "Feeding cadence lands where intended";
    let care = 24.0;
    let play = 72.0;
    let keys: Vec<String> = SWEEP_FEED.iter().map(|&f| sweep_key(f, care, play)).collect();
    let refs: Vec<&str> = keys.iter().map(|s| s.as_str()).collect();
    let Some(v) = c.get(&refs) else {
        c.skip(ID, T, false);
        return;
    };
    let mut problems = vec![];
    let mut row = vec![];
    for (i, &f) in SWEEP_FEED.iter().enumerate() {
        let h = end_health(v[i]);
        row.push(format!("every {f:.0} h → {h:.0}"));
        if GOOD_FEED_INTERVALS.contains(&f) && h < GOOD {
            problems.push(format!("Feeding every {f:.0} h ends at health {h:.0}, under 'doing well' ({GOOD})"));
        }
        if BAD_FEED_INTERVALS.contains(&f) && h > BAD {
            problems.push(format!("Feeding every {f:.0} h still ends at health {h:.0}, over 'doing poorly' ({BAD})"));
        }
    }
    let _ = (&SWEEP_CARE, &SWEEP_PLAY);
    c.push(ID, T, false, problems, vec![format!("With daily affection and play every 3 days: {}", row.join(", "))]);
}

fn s2_fast_vs_slow(c: &mut Checker) {
    const ID: &str = "S2";
    const T: &str = "Fast stats swing daily; slow and trait stats drift";
    let v = need!(c, ID, T, false, ["routine"]);
    let r = v[0];
    let mut problems = vec![];
    let mut notes = vec![];
    let swing = |st: StatId| {
        median(r.runs.iter().map(|run| {
            median(daily(run, &|s| stat(s, st)).iter().skip(1).map(|d| d.1 - d.0).collect())
        }).collect())
    };
    let mut row = vec![];
    for (class, label, lo, hi) in [
        (FAST, "fast", FAST_MIN_SWING, f32::INFINITY),
        (SLOW, "slow", 0.0, SLOW_MAX_SWING),
        (TRAIT, "trait", 0.0, TRAIT_MAX_SWING),
    ] {
        for &st in class {
            let s = swing(st);
            row.push(format!("{} {s:.0}", name(st)));
            if s < lo {
                problems.push(format!("{label} stat {} only swings {s:.1}/day (want ≥ {lo})", name(st)));
            }
            if s > hi {
                problems.push(format!("{label} stat {} swings {s:.1}/day (want ≤ {hi})", name(st)));
            }
        }
    }
    notes.push(format!("Median daily range under Routine: {}", row.join(", ")));
    // Direction: slow stats rise with care and fall with neglect.
    if let Some(n) = c.get(&["neglect"]) {
        for &st in SLOW {
            let up = across(r, &|run| trend(run, TREND_FROM_DAY, &|s| stat(s, st)));
            let down = across(n[0], &|run| trend(run, TREND_FROM_DAY, &|s| stat(s, st)));
            if up < -TREND_TOLERANCE_PER_DAY {
                problems.push(format!("slow stat {} declines under Routine ({up:+.2}/day)", name(st)));
            }
            if down > TREND_TOLERANCE_PER_DAY {
                problems.push(format!("slow stat {} rises under neglect ({down:+.2}/day)", name(st)));
            }
        }
    }
    c.push(ID, T, false, problems, notes);
}

fn s3_self_share(c: &mut Checker) {
    const ID: &str = "S3";
    const T: &str = "Care stats depend on the player";
    let v = need!(c, ID, T, false, ["routine"]);
    let r = v[0];
    let mut problems = vec![];
    let mut row = vec![];
    for st in [StatId::Fullness, StatId::Cleanliness, StatId::Affection, StatId::Playfulness, StatId::Fulfillment] {
        let player = median(r.runs.iter().map(|run| daily_gain(run, st, &|s| is_player_source(s)) as f32).collect()) as f64;
        let own = median(r.runs.iter().map(|run| daily_gain(run, st, &|s| !is_player_source(s)) as f32).collect()) as f64;
        let share = own / (own + player).max(1e-6);
        row.push(format!("{} {:.0}% own", name(st), share * 100.0));
        if share > SELF_SHARE_MAX {
            problems.push(format!(
                "{}: {:.0}% of its gains under Routine come from the pet itself",
                name(st),
                share * 100.0
            ));
        }
    }
    c.push(ID, T, false, problems, vec![row.join(", ")]);
}

fn s4_environment(c: &mut Checker) {
    const ID: &str = "S4";
    const T: &str = "Weather, plants, and season don't dominate";
    let Some(base) = c.get(&["routine"]) else {
        c.skip(ID, T, false);
        return;
    };
    let hb = end_health(base[0]);
    let mut problems = vec![];
    let mut row = vec![];
    for key in ["rainy", "no_plants", "dry_plants", "summer"] {
        let Some(v) = c.get(&[key]) else { continue };
        let h = end_health(v[0]);
        row.push(format!("{} {:+.1}", v[0].scenario.title, h - hb));
        if (h - hb).abs() > ENV_MAX_EFFECT {
            problems.push(format!("{} moves end health by {:+.1}", v[0].scenario.title, h - hb));
        }
    }
    c.push(ID, T, false, problems, vec![format!("End health vs Routine ({hb:.1}): {}", row.join(", "))]);
}

fn s5_leeway(c: &mut Checker) {
    const ID: &str = "S5";
    const T: &str = "Missing a day or two is forgivable";
    let v = need!(c, ID, T, false, ["leeway", "routine"]);
    let (l, r) = (v[0], v[1]);
    let t = 7.0 * 24.0 + 48.0 + 48.0;
    let mut problems = vec![];
    let hl = health_at(l, t);
    let hr = health_at(r, t);
    let low = across(l, &|run| run.samples.iter().filter(|s| s.t >= 168.0 && s.t <= 216.0).map(|s| s.health).fold(f32::INFINITY, f32::min));
    if hl < hr - LEEWAY_GAP {
        problems.push(format!("Two days after a 48 h absence health is {hl:.1}, vs Routine's {hr:.1}"));
    }
    c.push(ID, T, false, problems, vec![format!(
        "During the 48 h absence health bottomed at {low:.1}; two days after: {hl:.1} (Routine {hr:.1}). End: {:.1} vs {:.1}",
        end_health(l),
        end_health(r)
    )]);
}

fn s6_harness(c: &mut Checker, results: &[ScenarioResult]) {
    let mut problems = vec![];
    for r in results {
        let failed: u32 = r.runs.iter().map(|x| x.failed_actions).sum();
        if failed > 0 {
            problems.push(format!("{}: {failed} player actions never started", r.scenario.title));
        }
    }
    c.push("S6", "Harness sanity: every player action took effect", false, problems, vec![]);
}
