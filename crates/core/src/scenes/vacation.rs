//! Being on vacation: what the cat gets out of a stay, and how long it
//! takes before it would rather go home.

use crate::{
    care_memory::CareKind,
    context::{GameContext, StatId},
};

/// The stats a full stay raises, and by how much. A shorter one earns its
/// share.
pub type Rewards = [(StatId, f32); 2];

/// Seconds until the cat has had its fill and starts asking to go home.
const ENJOY_SECS: f32 = 750.0;
/// Seconds after that before staying on wears on it.
const GRACE_SECS: f32 = 120.0;
/// What staying on does, per second.
const PENALTIES: [(StatId, f32); 2] = [(StatId::Comfort, -0.005), (StatId::Serenity, -0.003)];
/// Seconds of penalties applied at a time, so they fire noticeably rather
/// than being lost to the per-frame damping in `apply_stat_changes`.
const PENALTY_INTERVAL: f32 = 90.0;

/// One stay at a vacation spot.
pub struct Vacation {
    rewards: Rewards,
    timer: f32,
    penalty_accum: f32,
}

impl Vacation {
    pub fn new(rewards: Rewards) -> Self {
        Self { rewards, timer: 0.0, penalty_accum: 0.0 }
    }

    /// Sets the flags the behaviors go by (asking to go home, and leaving).
    pub fn start(&mut self, ctx: &mut GameContext) {
        self.timer = 0.0;
        self.penalty_accum = 0.0;
        ctx.on_vacation = true;
        ctx.wants_to_go_home = false;
    }

    /// Pays for the time spent here.
    pub fn end(&self, ctx: &mut GameContext) {
        let share = (self.timer / ENJOY_SECS).clamp(0.0, 1.0);
        if share > 0.0 {
            // A trip the player took the cat on.
            ctx.apply_care(CareKind::Vacation, &self.rewards.map(|(stat, total)| (stat, total * share)));
        }
        ctx.on_vacation = false;
        ctx.wants_to_go_home = false;
    }

    pub fn tick(&mut self, ctx: &mut GameContext, dt: f32) {
        let prev = self.timer;
        self.timer += dt;
        if prev < ENJOY_SECS && self.timer >= ENJOY_SECS {
            ctx.wants_to_go_home = true;
        }
        if self.timer >= ENJOY_SECS + GRACE_SECS {
            self.penalty_accum += dt;
            if self.penalty_accum >= PENALTY_INTERVAL {
                let secs = core::mem::take(&mut self.penalty_accum);
                ctx.apply_stat_changes(&PENALTIES.map(|(stat, per_sec)| (stat, per_sec * secs)));
            }
        }
    }
}
