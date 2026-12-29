//! Balance simulation: speed-runs a pet over simulated real-world weeks
//! under different player routines, checks the long-term expectations in
//! `balance/expectations.rs`, and writes `target/balance/report.html`.
//!
//! Opt-in. The suite is `#[ignore]`d, so a normal `cargo test` skips it:
//!
//!     cargo balance
//!
//! (an alias for `cargo test -p catode32-core --features desktop,lang-en
//! --target x86_64-unknown-linux-gnu --release --test balance -- --ignored
//! --nocapture`). Environment knobs:
//!
//! - `BALANCE_DAYS`  base run length in real days (default 14)
//! - `BALANCE_SEEDS` seeds per scenario (default 6)
//! - `BALANCE_ONLY`  comma-separated scenario keys to run (skips the sweep)
//! - `BALANCE_NO_SWEEP` skip the cadence sweep
//! - `BALANCE_PIN`   pin this run as the baseline later runs compare with
//!   (delete `target/balance/baseline.tsv` to go back to comparing with the
//!   previous run)
//!
//! Hard checks fail the test; soft checks only show in the report.

#![cfg(feature = "desktop")]

#[path = "balance/checks.rs"]
mod checks;
#[path = "balance/expectations.rs"]
mod expectations;
#[path = "balance/history.rs"]
mod history;
#[path = "balance/metrics.rs"]
mod metrics;
#[path = "balance/minigames.rs"]
mod minigames;
#[path = "balance/player.rs"]
mod player;
#[path = "balance/report.rs"]
mod report;
#[path = "balance/scenarios.rs"]
mod scenarios;
#[path = "balance/sim.rs"]
mod sim;

use checks::Status;

fn env_num(key: &str, default: f64) -> f64 {
    std::env::var(key).ok().and_then(|v| v.parse().ok()).unwrap_or(default)
}

#[test]
#[ignore = "opt-in balance simulation; run with `cargo balance`"]
fn balance() {
    let days = env_num("BALANCE_DAYS", 14.0).max(4.0);
    let n_seeds = env_num("BALANCE_SEEDS", 6.0).max(1.0) as u64;
    let only: Option<Vec<String>> = std::env::var("BALANCE_ONLY")
        .ok()
        .map(|v| v.split(',').map(|s| s.trim().to_string()).collect());
    let seeds: Vec<u64> = (0..n_seeds).map(|i| 0x5EED_0000 + i * 7919).collect();

    let started = std::time::Instant::now();
    let mut scenarios = scenarios::catalog(days);
    if let Some(only) = &only {
        scenarios.retain(|s| only.iter().any(|o| o == s.key));
    }
    let mut results = scenarios::run_all(&scenarios, &seeds);
    if only.is_none() && std::env::var("BALANCE_NO_SWEEP").is_err() {
        let sweep_seeds: Vec<u64> = seeds.iter().take(3).copied().collect();
        results.extend(scenarios::run_all(&scenarios::sweep(days), &sweep_seeds));
    }
    let elapsed = started.elapsed();

    let checks = checks::run_checks(&results, only.is_none());
    let summary = history::Summary::from_run(&results, &checks);
    let previous = history::comparison();
    let path = report::write(&results, &checks, &summary, previous.as_ref(), days, n_seeds, elapsed);
    history::save(&summary);

    eprintln!();
    for c in &checks {
        let mark = match c.status {
            Status::Pass => "pass",
            Status::Warn => "WARN",
            Status::Fail => "FAIL",
            Status::Skipped => "skip",
        };
        let was = previous
            .as_ref()
            .and_then(|(p, _)| p.checks.get(c.id))
            .filter(|&st| st != history::status_name(c.status))
            .map(|st| format!("  (was {st})"))
            .unwrap_or_default();
        eprintln!("[{mark}] {} {}{was}", c.id, c.title);
        for d in &c.details {
            eprintln!("         {d}");
        }
    }
    if let Some((_, against)) = &previous {
        eprintln!("\nCompared with {against}.");
    }
    eprintln!("Simulated in {:.1?}. Report: {}", elapsed, path.display());

    let failed: Vec<&str> = checks.iter().filter(|c| c.status == Status::Fail).map(|c| c.id).collect();
    assert!(failed.is_empty(), "hard balance checks failed: {}", failed.join(", "));
}

/// The attribution in the report is only trustworthy if the observer sees
/// every stat change. Runs in the normal suite.
#[test]
fn observer_sees_every_change() {
    use sim::{Action, Sim, WorldSetup, STATS};
    let mut s = Sim::new(&WorldSetup::new(42));
    let before = s.current_stats();
    s.run_for_hours(3.0);
    s.act(Action::Feed(catode32_core::context::FoodItem::Kibble));
    s.act(Action::Groom);
    s.act(Action::Play(catode32_core::behavior::PlayVariant::Ball));
    s.act(Action::Minigame(minigames::Minigame::Zoomies, minigames::Perf::Typical));
    s.run_for_hours(3.0);
    let after = s.current_stats();
    let attr = s.attribution();
    for (i, stat) in STATS.iter().enumerate() {
        let seen: f64 = attr.by_day.values().map(|v| v[i].0 + v[i].1).sum();
        let actual = (after[i] - before[i]) as f64;
        assert!(
            (seen - actual).abs() < 0.01,
            "{}: observer saw {seen:.4}, stat moved {actual:.4}",
            stat.name()
        );
    }
    assert!(attr.by_day.keys().any(|(_, src)| *src == "player:feed"));
    assert!(attr.by_day.keys().any(|(_, src)| *src == "minigame:zoomies"));
    assert_eq!(s.failed_actions, 0);
}
