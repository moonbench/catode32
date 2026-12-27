//! The personas the harness runs, and the parallel runner.

use std::collections::HashMap;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Mutex;

use catode32_core::{
    behavior::{PlayVariant, TrainingKind},
    time_system::Weather,
};

use crate::minigames::{Minigame, Perf};
use crate::player::{self, Burst, Calendar, Days, Routine, Rule};
use crate::sim::{Action, ActionMark, Attribution, Plants, Sample, Sim, WorldSetup};

/// Everything one seeded run produced.
pub struct Run {
    pub seed: u64,
    pub samples: Vec<Sample>,
    pub actions: Vec<ActionMark>,
    pub attribution: Attribution,
    pub behavior_time: HashMap<(usize, &'static str), f64>,
    pub failed_actions: u32,
    pub tells: HashMap<crate::sim::TellKey, f64>,
    pub spirit_events: HashMap<&'static str, u32>,
    pub mood_secs: HashMap<&'static str, f64>,
    pub room_secs: HashMap<&'static str, f64>,
    /// The inner life at the end of the run: how far life has written on
    /// the genome (`spirit::habits`, `spirit::moments`).
    pub spirit_end: HashMap<&'static str, f64>,
    pub hours: f64,
}

#[derive(Clone)]
pub struct Scenario {
    pub key: &'static str,
    pub title: &'static str,
    pub about: &'static str,
    pub days: f64,
    pub routine: Routine,
    pub plants: Plants,
    pub forced_weather: Option<Weather>,
    pub season_offset: u16,
    /// Shown in the main report (sweep cells are not).
    pub featured: bool,
}

pub struct ScenarioResult {
    pub scenario: Scenario,
    pub runs: Vec<Run>,
}

impl Scenario {
    fn new(key: &'static str, title: &'static str, about: &'static str, days: f64, routine: Routine) -> Self {
        Self {
            key,
            title,
            about,
            days,
            routine,
            plants: Plants::Starter,
            forced_weather: None,
            season_offset: 0,
            featured: true,
        }
    }

    pub fn run(&self, seed: u64) -> Run {
        let mut setup = WorldSetup::new(seed);
        setup.plants = self.plants;
        setup.forced_weather = self.forced_weather;
        setup.season_offset = self.season_offset;
        let mut sim = Sim::new(&setup);
        let hours = self.days * 24.0;
        self.routine.run(&mut sim, seed, hours);
        sim.finish();
        let sp = &sim.ctx.spirit;
        let h = &sp.habits;
        sim.spirit_events.insert("dream", sp.moments.dreams);
        sim.spirit_events.insert("spot walk", h.spot_walks);
        let max = |v: &[f32]| v.iter().fold(0.0f32, |m, x| m.max(x.abs())) as f64;
        let spirit_end = HashMap::from([
            ("strongest leaning", max(&h.affinity)),
            ("top toy liking", max(&h.toys)),
            ("top food liking", max(&h.food)),
            ("top room liking", max(&h.rooms)),
            ("best spot", h.spots.iter().map(|s| s.confidence()).fold(0.0f32, f32::max) as f64),
            ("moments", sp.moments.ring.len() as f64),
        ]);
        Run {
            seed,
            samples: std::mem::take(&mut sim.samples),
            actions: std::mem::take(&mut sim.actions),
            attribution: sim.attribution(),
            behavior_time: std::mem::take(&mut sim.behavior_time),
            failed_actions: sim.failed_actions,
            tells: std::mem::take(&mut sim.tells),
            spirit_events: std::mem::take(&mut sim.spirit_events),
            mood_secs: std::mem::take(&mut sim.mood_secs),
            room_secs: std::mem::take(&mut sim.room_secs),
            spirit_end,
            hours,
        }
    }
}

// --- Routines ---------------------------------------------------------------

/// Feed twice a day, affection once, groom and play every other day.
/// The cadence the game is aiming for.
pub fn routine_care() -> Routine {
    Routine {
        rules: vec![
            Rule::daily(&[8.0, 19.0], player::meals()),
            Rule::daily(&[20.0], player::affection()),
            Rule::every(48.0, vec![Action::Groom]),
            Rule::every(48.0, player::toys()),
            Rule::daily(&[8.5], vec![Action::WaterPlants]),
        ],
        responsive_medicine: true,
        empties_litterbox: true,
        ..Default::default()
    }
}

/// Everything, often: an enthusiastic player.
pub fn devoted_care() -> Routine {
    Routine {
        rules: vec![
            Rule::daily(&[8.0, 19.0], player::meals()),
            Rule::daily(&[8.2, 13.0, 21.0], player::affection()),
            Rule::daily(&[20.0], vec![Action::Groom]),
            Rule::daily(&[18.0], player::toys()),
            Rule::daily(&[12.0], player::minigames()).bursts(MINIGAME_DAY_CHANCE, 2, 4),
            Rule::every(72.0, vec![
                Action::Train(TrainingKind::Intelligence),
                Action::Train(TrainingKind::Fitness),
                Action::Train(TrainingKind::Behavior),
                Action::Train(TrainingKind::Sociability),
            ]),
            Rule::every(168.0, vec![Action::VetGroom, Action::VetTrain]),
            Rule::daily(&[8.5], vec![Action::WaterPlants]),
        ],
        responsive_medicine: true,
        empties_litterbox: true,
        ..Default::default()
    }
}

pub fn office_worker() -> Routine {
    Routine {
        calendar: Calendar::office_worker(),
        rules: vec![
            Rule::daily(&[7.5, 18.0], player::meals()),
            Rule::daily(&[7.6], vec![Action::WaterPlants]),
            Rule::daily(&[21.0], player::affection()),
            Rule::daily(&[11.0], player::affection()).on(Days::Weekends),
            Rule::every(48.0, vec![Action::Groom]),
            Rule::every(48.0, player::toys()),
            Rule::daily(&[15.0], player::toys()).on(Days::Weekends),
            Rule::daily(&[14.0], player::minigames()).bursts(MINIGAME_DAY_CHANCE, 2, 4).on(Days::Weekends),
        ],
        skip_day_chance: 0.05,
        responsive_medicine: true,
        empties_litterbox: true,
        ..Default::default()
    }
}

pub fn student() -> Routine {
    Routine {
        calendar: Calendar::student(),
        rules: vec![
            Rule::daily(&[7.5, 18.0], player::meals()),
            Rule::daily(&[7.6], vec![Action::WaterPlants]),
            Rule::daily(&[12.5], player::affection()).on(Days::Weekdays).if_free(),
            Rule::daily(&[22.0], player::affection()),
            Rule::every(48.0, vec![Action::Groom]),
            Rule::daily(&[17.0], player::toys()),
            Rule::daily(&[20.0], player::minigames()).bursts(MINIGAME_DAY_CHANCE, 2, 4),
        ],
        skip_day_chance: 0.05,
        responsive_medicine: true,
        empties_litterbox: true,
        ..Default::default()
    }
}

pub fn weekend_player() -> Routine {
    Routine {
        calendar: Calendar::office_worker(),
        rules: vec![
            Rule::daily(&[7.5, 19.0], player::meals()).on(Days::Weekdays),
            Rule::daily(&[9.0, 13.0, 19.0], player::meals()).on(Days::Weekends),
            Rule::daily(&[10.0, 15.0, 21.0], player::affection()).on(Days::Weekends),
            Rule::daily(&[11.0], vec![Action::Groom]).on(Days::Weekends),
            Rule::daily(&[12.0, 17.0], player::toys()).on(Days::Weekends),
            Rule::daily(&[14.0, 20.0], player::minigames()).bursts(MINIGAME_DAY_CHANCE, 2, 4).on(Days::Weekends),
            Rule::daily(&[9.5], vec![Action::WaterPlants]).on(Days::Weekends),
        ],
        responsive_medicine: true,
        empties_litterbox: true,
        ..Default::default()
    }
}

/// A routine with each need on its own interval (for the cadence sweep).
pub fn cadence(feed_h: f64, care_h: f64, play_h: f64) -> Routine {
    Routine {
        rules: vec![
            Rule::every(feed_h, player::meals()),
            Rule::every(care_h, player::affection()),
            Rule::every(care_h * 2.0, vec![Action::Groom]),
            Rule::every(play_h, player::toys()),
            Rule::daily(&[8.5], vec![Action::WaterPlants]),
        ],
        responsive_medicine: true,
        empties_litterbox: true,
        ..Default::default()
    }
}

/// Players play minigames in bursts: on about a third of the days they'd
/// play, 2-4 in a row (about one a day on average).
pub const MINIGAME_DAY_CHANCE: f64 = 1.0 / 3.0;

pub const SWEEP_FEED: [f64; 5] = [6.0, 12.0, 24.0, 36.0, 48.0];
pub const SWEEP_CARE: [f64; 3] = [8.0, 24.0, 72.0];
pub const SWEEP_PLAY: [f64; 3] = [24.0, 72.0, 168.0];

pub fn sweep_key(feed: f64, care: f64, play: f64) -> String {
    format!("sweep:f{}:c{}:p{}", feed, care, play)
}

/// The main personas. `n` is the base run length in days.
pub fn catalog(n: f64) -> Vec<Scenario> {
    let mut v = Vec::new();

    v.push(Scenario::new(
        "devoted",
        "Devoted",
        "Feeds 2×/day, affection 3×/day, grooms and plays daily, a burst of 2–4 minigames every few days, trains every 3 days, a spa or pro-training visit weekly.",
        n,
        devoted_care(),
    ));
    v.push(Scenario::new(
        "routine",
        "Routine (target cadence)",
        "Feeds 2×/day, affection daily, grooms and plays every 2 days.",
        n,
        routine_care(),
    ));

    let mut pedantic = routine_care();
    pedantic.rules[0] = Rule::every(6.0, player::meals());
    v.push(Scenario::new(
        "pedantic",
        "Pedantic feeder",
        "Routine, but feeds once per game day (every ~6 real hours while awake).",
        n,
        pedantic,
    ));

    let mut leeway = routine_care();
    leeway.skip_day_chance = 0.15;
    leeway.gaps.push((24.0 * 7.0, 48.0));
    v.push(Scenario::new(
        "leeway",
        "Routine with real life",
        "Routine, misses about 1 day in 7 at random, and is away for 48 h starting day 7.",
        n,
        leeway,
    ));

    v.push(Scenario::new(
        "office_worker",
        "Office worker",
        "Works 9–5 (some evenings busy until 7). Feeds at breakfast and dinner, pets in the evening, grooms and plays every couple of days, plays more and sometimes a burst of minigames on weekends. Misses about 1 day in 20.",
        n,
        office_worker(),
    ));
    v.push(Scenario::new(
        "student",
        "Student",
        "In class 9–4, free over lunch about half the time. Feeds twice a day, pets at lunch when free and at night, plays every evening and has a burst of minigames every few evenings.",
        n,
        student(),
    ));
    v.push(Scenario::new(
        "weekend_player",
        "Weekend player",
        "Works 9–5. Only feeds on weekdays; on weekends feeds 3×, pets 3×, grooms, plays twice and sometimes plays a burst of minigames.",
        n,
        weekend_player(),
    ));

    v.push(Scenario::new(
        "minimal",
        "Feed-only, once a day",
        "Feeds once a day. Nothing else.",
        n,
        Routine { rules: vec![Rule::daily(&[19.0], player::meals())], ..Default::default() },
    ));
    v.push(Scenario::new(
        "feed_only",
        "Feed-only, twice a day",
        "Feeds 2×/day. No affection, grooming, or play.",
        n,
        Routine { rules: vec![Rule::daily(&[8.0, 19.0], player::meals())], ..Default::default() },
    ));
    v.push(Scenario::new(
        "affection_only",
        "Affection-only",
        "Pets and scratches 2×/day, grooms every 2 days. Never feeds or plays.",
        n,
        Routine {
            rules: vec![
                Rule::daily(&[8.0, 20.0], player::affection()),
                Rule::every(48.0, vec![Action::Groom]),
            ],
            ..Default::default()
        },
    ));
    v.push(Scenario::new(
        "play_only",
        "Play-only",
        "Plays with a toy daily and a burst of minigames every few days. Never feeds or pets.",
        n,
        Routine {
            rules: vec![
                Rule::daily(&[18.0], player::toys()),
                Rule::daily(&[12.0], player::minigames()).bursts(MINIGAME_DAY_CHANCE, 2, 4),
            ],
            ..Default::default()
        },
    ));
    v.push(Scenario::new(
        "neglect",
        "Neglect",
        "A new pet nobody looks after.",
        n,
        Routine::default(),
    ));

    let mut abandoned = devoted_care();
    abandoned.stop_after = Some(24.0 * 7.0);
    v.push(Scenario::new(
        "abandoned",
        "Abandoned",
        "Devoted care for 7 days, then nothing.",
        7.0 + n,
        abandoned,
    ));

    let mut fasting = devoted_care();
    fasting.stop_feeding_after = Some(24.0 * 3.0);
    v.push(Scenario::new(
        "fasting",
        "Fasting",
        "Devoted care, but meals stop after day 3. Everything else continues.",
        7.0,
        fasting,
    ));

    let mut recovery = devoted_care();
    recovery.start_after = 24.0 * 7.0;
    v.push(Scenario::new(
        "recovery",
        "Recovery",
        "Neglected for 7 days, then devoted care.",
        7.0 + n,
        recovery,
    ));

    let mut exhaustion = Routine {
        rules: vec![Rule::daily(&[8.0, 19.0], player::meals())],
        ..Default::default()
    };
    let mut burst = Vec::new();
    for i in 0..40 {
        burst.push(Action::Minigame(Minigame::Zoomies, Perf::Great));
        burst.push(Action::Play([PlayVariant::Ball, PlayVariant::Feather, PlayVariant::Mouse][i % 3]));
    }
    exhaustion.bursts.push(Burst { at: 26.0, actions: burst, until_energy_below: 12.0, max_actions: 80 });
    v.push(Scenario::new(
        "exhaustion",
        "Exhaustion",
        "Fed 2×/day. On day 2 (09:00) the player plays and runs Zoomies until energy is below 12, then leaves the pet be.",
        4.0,
        exhaustion,
    ));

    let mut rainy = Scenario::new(
        "rainy",
        "Routine · constant rain",
        "Routine, but it rains the whole time.",
        n,
        routine_care(),
    );
    rainy.forced_weather = Some(Weather::Rain);
    v.push(rainy);

    let mut no_plants = Scenario::new(
        "no_plants",
        "Routine · no plants",
        "Routine in a home with no plants.",
        n,
        routine_care(),
    );
    no_plants.plants = Plants::None;
    v.push(no_plants);

    let mut dry_plants = routine_care();
    dry_plants.rules.retain(|r| !matches!(r.actions[0], Action::WaterPlants));
    v.push(Scenario::new(
        "dry_plants",
        "Routine · plants never watered",
        "Routine, but the starter plants are never watered.",
        n,
        dry_plants,
    ));

    let mut dirty_litter = routine_care();
    dirty_litter.empties_litterbox = false;
    v.push(Scenario::new(
        "dirty_litter",
        "Routine · litterbox never emptied",
        "Routine, but the litterbox is never emptied.",
        n,
        dirty_litter,
    ));

    let mut summer = Scenario::new(
        "summer",
        "Routine · summer",
        "Routine, starting in midsummer instead of winter.",
        n,
        routine_care(),
    );
    summer.season_offset = 200;
    v.push(summer);

    v
}

pub fn sweep(n: f64) -> Vec<Scenario> {
    let mut v = Vec::new();
    for &f in &SWEEP_FEED {
        for &c in &SWEEP_CARE {
            for &p in &SWEEP_PLAY {
                let key: &'static str = Box::leak(sweep_key(f, c, p).into_boxed_str());
                let mut s = Scenario::new(key, key, "", n, cadence(f, c, p));
                s.featured = false;
                v.push(s);
            }
        }
    }
    v
}

/// Run every scenario over `seeds` seeds, in parallel.
pub fn run_all(scenarios: &[Scenario], seeds: &[u64]) -> Vec<ScenarioResult> {
    let jobs: Vec<(usize, u64)> = (0..scenarios.len())
        .flat_map(|i| seeds.iter().map(move |&s| (i, s)))
        .collect();
    let next = AtomicUsize::new(0);
    let done: Mutex<Vec<(usize, Run)>> = Mutex::new(Vec::new());
    let threads = std::thread::available_parallelism().map(|n| n.get()).unwrap_or(4);
    std::thread::scope(|scope| {
        for _ in 0..threads {
            scope.spawn(|| loop {
                let j = next.fetch_add(1, Ordering::Relaxed);
                let Some(&(i, seed)) = jobs.get(j) else { break };
                let run = scenarios[i].run(seed);
                done.lock().unwrap().push((i, run));
            });
        }
    });
    let mut done = done.into_inner().unwrap();
    done.sort_by_key(|(i, r)| (*i, r.seed));
    let mut out: Vec<ScenarioResult> = scenarios
        .iter()
        .map(|s| ScenarioResult { scenario: s.clone(), runs: Vec::new() })
        .collect();
    for (i, run) in done {
        out[i].runs.push(run);
    }
    out
}
