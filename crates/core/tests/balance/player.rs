//! The modeled player: a routine of care, with real-life gaps.

use catode32_core::{
    behavior::{AffectionVariant, PlayVariant},
    context::FoodItem,
};

use crate::minigames::{Minigame, Perf};
use crate::sim::{Action, Sim, START_REAL_HOUR};

/// Which days a rule applies on. The simulation starts on a Monday at 07:00.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Days {
    #[default]
    All,
    Weekdays,
    Weekends,
}

impl Days {
    fn includes(self, day: usize) -> bool {
        match self {
            Days::All => true,
            Days::Weekdays => !is_weekend(day),
            Days::Weekends => is_weekend(day),
        }
    }
}

pub fn is_weekend(day: usize) -> bool {
    day % 7 >= 5
}

/// When a rule fires.
#[derive(Clone, Debug)]
pub enum When {
    /// At these real clock hours on each included day.
    Daily(Vec<f64>),
    /// Every `hours` real hours (first at `first`, in hours since start).
    Every { hours: f64, first: f64 },
}

/// One habit: when it happens and what the player does. `actions` rotate,
/// one per occurrence, like a player varying meals or toys. A habit that
/// falls while the player is busy or asleep waits for their next free time.
#[derive(Clone, Debug)]
pub struct Rule {
    pub when: When,
    pub actions: Vec<Action>,
    /// Random +/- hours applied to each occurrence.
    pub jitter: f64,
    pub days: Days,
    /// If the player is busy at that moment: do it at the next free moment
    /// (true), or skip it (false, e.g. "if I get a lunch break").
    pub defer: bool,
    /// Chance each occurrence happens at all.
    pub chance: f64,
    /// How many actions in a row each occurrence is (inclusive range), like
    /// a few minigames back to back.
    pub run: (usize, usize),
}

impl Rule {
    pub fn daily(times: &[f64], actions: Vec<Action>) -> Self {
        Self { when: When::Daily(times.to_vec()), actions, jitter: 0.5, days: Days::All, defer: true, chance: 1.0, run: (1, 1) }
    }

    pub fn every(hours: f64, actions: Vec<Action>) -> Self {
        Self { when: When::Every { hours, first: 1.0 }, actions, jitter: 0.5, days: Days::All, defer: true, chance: 1.0, run: (1, 1) }
    }

    /// Each occurrence happens with `chance`, as a run of `min..=max`
    /// actions back to back (a burst of minigames).
    pub fn bursts(mut self, chance: f64, min: usize, max: usize) -> Self {
        self.chance = chance;
        self.run = (min, max);
        self
    }

    pub fn on(mut self, days: Days) -> Self {
        self.days = days;
        self
    }

    /// Skip occurrences that land while the player is busy.
    pub fn if_free(mut self) -> Self {
        self.defer = false;
        self
    }
}

/// When the player is free to pick up the device (real clock hours).
#[derive(Clone, Debug)]
pub struct Calendar {
    pub name: &'static str,
    /// Free windows on a weekday.
    pub weekday: Vec<(f64, f64)>,
    /// Free windows on a weekend day.
    pub weekend: Vec<(f64, f64)>,
    /// A weekday lunch window and the chance it's free on a given day.
    pub lunch: Option<((f64, f64), f64)>,
    /// Chance a weekday's evening starts at `late_until` instead (errands,
    /// shopping, picking up kids).
    pub late_chance: f64,
    pub late_until: f64,
}

impl Calendar {
    /// Free 07:00 to 23:00 every day. For controlled experiments.
    pub fn free() -> Self {
        Self {
            name: "free all day",
            weekday: vec![(7.0, 23.0)],
            weekend: vec![(7.0, 23.0)],
            lunch: None,
            late_chance: 0.0,
            late_until: 0.0,
        }
    }

    /// Works 09:00-17:00 on weekdays, and some evenings are taken until 19:00.
    pub fn office_worker() -> Self {
        Self {
            name: "office worker",
            weekday: vec![(7.0, 8.5), (17.5, 23.0)],
            weekend: vec![(8.0, 23.0)],
            lunch: None,
            late_chance: 0.4,
            late_until: 19.0,
        }
    }

    /// In class 09:00-16:00, often free over lunch.
    pub fn student() -> Self {
        Self {
            name: "student",
            weekday: vec![(7.0, 8.5), (16.0, 23.0)],
            weekend: vec![(9.0, 23.0)],
            lunch: Some(((12.0, 13.0), 0.5)),
            late_chance: 0.2,
            late_until: 18.5,
        }
    }

    /// Free windows for each day, in hours since the start.
    fn windows(&self, days: usize, rng: &mut Lcg) -> Vec<(f64, f64)> {
        let mut out = Vec::new();
        for d in 0..days {
            let base = d as f64 * 24.0 - START_REAL_HOUR;
            let weekend = is_weekend(d);
            let late = !weekend && rng.next() < self.late_chance;
            let lunch = !weekend && self.lunch.map(|(_, p)| rng.next() < p).unwrap_or(false);
            let list = if weekend { &self.weekend } else { &self.weekday };
            for &(a, b) in list {
                let a = if late && a >= 15.0 { a.max(self.late_until) } else { a };
                if b > a {
                    out.push((base + a, base + b));
                }
            }
            if lunch {
                let (a, b) = self.lunch.unwrap().0;
                out.push((base + a, base + b));
            }
        }
        out.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap());
        out
    }
}

impl Default for Calendar {
    fn default() -> Self {
        Self::free()
    }
}

/// A one-off flurry of actions at a set time, repeated until a stat falls
/// below a bound (or the list runs out).
#[derive(Clone, Debug)]
pub struct Burst {
    pub at: f64,
    pub actions: Vec<Action>,
    pub until_energy_below: f32,
    pub max_actions: usize,
}

#[derive(Clone, Debug, Default)]
pub struct Routine {
    pub rules: Vec<Rule>,
    pub calendar: Calendar,
    /// Chance the player misses a whole day.
    pub skip_day_chance: f64,
    /// (start hour, length in hours) windows with no care at all.
    pub gaps: Vec<(f64, f64)>,
    /// No care at all before this many hours.
    pub start_after: f64,
    /// No care at all after this many hours.
    pub stop_after: Option<f64>,
    /// Meals (not snacks) stop after this many hours.
    pub stop_feeding_after: Option<f64>,
    /// Give medicine on any visit while sickness is at or over 2.
    pub responsive_medicine: bool,
    /// Empty the litterbox on any visit once it smells.
    pub empties_litterbox: bool,
    pub bursts: Vec<Burst>,
}

/// The earliest free moment at or after `t`, or `None` past the last window.
fn next_free(windows: &[(f64, f64)], t: f64, rng: &mut Lcg) -> Option<f64> {
    for &(a, b) in windows {
        if t < a {
            // Waited for free time: a little after it starts.
            return Some(a + rng.next() * 0.5);
        }
        if t < b {
            return Some(t);
        }
    }
    None
}

fn is_free(windows: &[(f64, f64)], t: f64) -> bool {
    windows.iter().any(|&(a, b)| t >= a && t < b)
}

/// Two occurrences of one habit closer than this collapse into one (a
/// deferred habit catching up with its next occurrence).
const MIN_GAP_HOURS: f64 = 1.5;

pub struct Lcg(pub u64);
impl Lcg {
    pub fn next(&mut self) -> f64 {
        self.0 = self.0.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        ((self.0 >> 11) as f64) / ((1u64 << 53) as f64)
    }
}

impl Routine {
    /// Every planned (time in hours, action), in time order.
    fn plan(&self, seed: u64, total_hours: f64) -> Vec<(f64, Action)> {
        let mut rng = Lcg(seed ^ 0x9E37_79B9_7F4A_7C15);
        let days = (total_hours / 24.0).ceil() as usize + 1;
        let skipped: Vec<bool> = (0..days).map(|_| rng.next() < self.skip_day_chance).collect();
        let windows = self.calendar.windows(days + 1, &mut rng);
        let day_of = |t: f64| ((t + START_REAL_HOUR) / 24.0).floor().max(0.0) as usize;
        let mut out = Vec::new();
        for rule in &self.rules {
            let mut times = Vec::new();
            match &rule.when {
                When::Daily(clock) => {
                    for d in 0..days {
                        if !rule.days.includes(d) {
                            continue;
                        }
                        for &c in clock {
                            let t = d as f64 * 24.0 + c - START_REAL_HOUR;
                            let t = (t + (rng.next() * 2.0 - 1.0) * rule.jitter).max(0.0);
                            if !rule.defer && !is_free(&windows, t) {
                                continue;
                            }
                            if let Some(w) = next_free(&windows, t, &mut rng) {
                                times.push(w);
                            }
                        }
                    }
                }
                When::Every { hours, first } => {
                    let mut t = *first;
                    while t < total_hours {
                        let jittered = (t + (rng.next() * 2.0 - 1.0) * rule.jitter).max(0.0);
                        let Some(w) = next_free(&windows, jittered, &mut rng) else { break };
                        if rule.days.includes(day_of(w)) {
                            times.push(w);
                        }
                        // The next one counts from when this one really happened.
                        t = w + hours;
                    }
                }
            }
            times.sort_by(|a, b| a.partial_cmp(b).unwrap());
            let mut kept: Vec<f64> = Vec::new();
            for t in times {
                if kept.last().map(|&l| t - l >= MIN_GAP_HOURS).unwrap_or(true) {
                    kept.push(t);
                }
            }
            let mut i = 0;
            for t in kept {
                if rng.next() >= rule.chance {
                    continue;
                }
                let (lo, hi) = rule.run;
                let n = lo + ((rng.next() * (hi - lo + 1) as f64) as usize).min(hi - lo);
                for j in 0..n {
                    // Back to back: each action advances the clock itself,
                    // so these just queue up in order.
                    let tj = t + j as f64 * 0.01;
                    if tj < total_hours {
                        out.push((tj, rule.actions[i % rule.actions.len()]));
                    }
                    i += 1;
                }
            }
        }
        out.retain(|&(t, action)| {
            let in_gap = self.gaps.iter().any(|&(s, len)| t >= s && t < s + len);
            let stopped = self.stop_after.map(|s| t >= s).unwrap_or(false);
            let no_meal = matches!(action, Action::Feed(f) if !f.is_snack())
                && self.stop_feeding_after.map(|s| t >= s).unwrap_or(false);
            t >= self.start_after && !skipped[day_of(t).min(days - 1)] && !in_gap && !stopped && !no_meal
        });
        out.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap());
        out
    }

    /// Run the routine on `sim` for `total_hours`.
    pub fn run(&self, sim: &mut Sim, seed: u64, total_hours: f64) {
        let plan = self.plan(seed, total_hours);
        let mut bursts = self.bursts.clone();
        bursts.sort_by(|a, b| a.at.partial_cmp(&b.at).unwrap());
        let mut bursts = bursts.into_iter().peekable();
        for (t, action) in plan {
            while let Some(b) = bursts.peek() {
                if b.at > t {
                    break;
                }
                let b = bursts.next().unwrap();
                self.run_burst(sim, &b);
            }
            sim.run_until(t * 3600.0);
            self.visit(sim);
            sim.act(action);
        }
        for b in bursts {
            if b.at < total_hours {
                self.run_burst(sim, &b);
            }
        }
        sim.run_until(total_hours * 3600.0);
    }

    fn visit(&self, sim: &mut Sim) {
        if self.responsive_medicine && sim.ctx.sickness >= 2.0 && !sim.ctx.medicine_pending {
            sim.act(Action::Medicine);
        }
        if self.empties_litterbox && sim.ctx.litterbox.smelly() {
            sim.act(Action::CleanLitterbox);
        }
    }

    fn run_burst(&self, sim: &mut Sim, b: &Burst) {
        sim.run_until(b.at * 3600.0);
        for (i, &a) in b.actions.iter().cycle().enumerate() {
            if i >= b.max_actions || sim.ctx.energy < b.until_energy_below {
                break;
            }
            sim.act(a);
        }
    }
}

// --- Building blocks -------------------------------------------------------

/// A varied run of meals, as a player who buys a few kinds would give.
pub fn meals() -> Vec<Action> {
    [FoodItem::Kibble, FoodItem::Chicken, FoodItem::Tuna, FoodItem::Kibble, FoodItem::Turkey, FoodItem::Salmon]
        .into_iter()
        .map(Action::Feed)
        .collect()
}

pub fn affection() -> Vec<Action> {
    vec![
        Action::Affection(AffectionVariant::Pets),
        Action::Affection(AffectionVariant::Scratching),
        Action::Affection(AffectionVariant::Pets),
        Action::Affection(AffectionVariant::Kiss),
    ]
}

pub fn toys() -> Vec<Action> {
    [PlayVariant::Ball, PlayVariant::String, PlayVariant::Feather, PlayVariant::Laser, PlayVariant::Mouse, PlayVariant::Hand]
        .into_iter()
        .map(Action::Play)
        .collect()
}

/// A spread of minigames: arcade, puzzle, and board games.
pub fn minigames() -> Vec<Action> {
    [
        Minigame::Zoomies,
        Minigame::Sudokat,
        Minigame::TreatToss,
        Minigame::TicTacToe,
        Minigame::Snake,
        Minigame::Memory,
        Minigame::PawPong,
        Minigame::Reversi,
    ]
    .into_iter()
    .map(|g| Action::Minigame(g, Perf::Typical))
    .collect()
}
