//! The modeled player: a routine of care, with real-life gaps.

use catode32_core::{
    behavior::{AffectionVariant, PlayVariant},
    context::FoodItem,
};

use crate::minigames::{Minigame, Perf};
use crate::sim::{Action, Sim, START_REAL_HOUR};

/// When a rule fires.
#[derive(Clone, Debug)]
pub enum When {
    /// At these real clock hours every day.
    Daily(Vec<f64>),
    /// Every `hours` real hours (first at `first`, in hours since start).
    /// Events that land while the player sleeps wait until morning.
    Every { hours: f64, first: f64 },
}

/// One habit: when it happens and what the player does. `actions` rotate,
/// one per occurrence, like a player varying meals or toys.
#[derive(Clone, Debug)]
pub struct Rule {
    pub when: When,
    pub actions: Vec<Action>,
    /// Random +/- hours applied to each occurrence.
    pub jitter: f64,
}

impl Rule {
    pub fn daily(times: &[f64], actions: Vec<Action>) -> Self {
        Self { when: When::Daily(times.to_vec()), actions, jitter: 0.5 }
    }

    pub fn every(hours: f64, actions: Vec<Action>) -> Self {
        Self { when: When::Every { hours, first: 1.0 }, actions, jitter: 0.5 }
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
    pub bursts: Vec<Burst>,
}

/// Player is awake 07:00 to 23:00.
const WAKE_HOUR: f64 = 7.0;
const SLEEP_HOUR: f64 = 23.0;

fn clock_of(t: f64) -> f64 {
    (START_REAL_HOUR + t).rem_euclid(24.0)
}

/// Push `t` (hours since start) forward into the player's waking hours.
fn into_waking(t: f64) -> f64 {
    let c = clock_of(t);
    if c >= SLEEP_HOUR {
        t + (24.0 - c) + WAKE_HOUR + 0.25
    } else if c < WAKE_HOUR {
        t + (WAKE_HOUR - c) + 0.25
    } else {
        t
    }
}

struct Lcg(u64);
impl Lcg {
    fn next(&mut self) -> f64 {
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
        let mut out = Vec::new();
        for rule in &self.rules {
            let mut times = Vec::new();
            match &rule.when {
                When::Daily(clock) => {
                    for d in 0..days {
                        for &c in clock {
                            // Day d starts at the sim's 07:00.
                            let t = d as f64 * 24.0 + (c - START_REAL_HOUR).rem_euclid(24.0);
                            times.push(t);
                        }
                    }
                }
                When::Every { hours, first } => {
                    let mut t = *first;
                    while t < total_hours {
                        let w = into_waking(t);
                        times.push(w);
                        // The next one counts from when this one really happened.
                        t = w + hours;
                    }
                }
            }
            for (i, t) in times.into_iter().enumerate() {
                let t = t + (rng.next() * 2.0 - 1.0) * rule.jitter;
                let t = into_waking(t.max(0.0));
                if t >= total_hours {
                    continue;
                }
                let action = rule.actions[i % rule.actions.len()];
                out.push((t, action));
            }
        }
        out.retain(|&(t, action)| {
            let day = (t / 24.0) as usize;
            let in_gap = self.gaps.iter().any(|&(s, len)| t >= s && t < s + len);
            let stopped = self.stop_after.map(|s| t >= s).unwrap_or(false);
            let no_meal = matches!(action, Action::Feed(f) if !f.is_snack())
                && self.stop_feeding_after.map(|s| t >= s).unwrap_or(false);
            t >= self.start_after && !skipped[day] && !in_gap && !stopped && !no_meal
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
