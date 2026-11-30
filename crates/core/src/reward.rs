//! What a finished minigame session or store service gives the pet.
//!
//! Each minigame scene computes its reward in a pure module-level
//! `rewards(...)` function from its session counters, then applies it on
//! exit. Keeping the formula pure lets the balance simulator
//! (`tests/balance.rs`) grant the same reward for a modeled session.

use crate::context::{GameContext, StatId};

#[derive(Clone, Debug, Default)]
pub struct Reward {
    pub stats: heapless::Vec<(StatId, f32), 8>,
    pub coins: i32,
}

impl Reward {
    /// Nothing earned (the session was empty).
    pub fn none() -> Self {
        Self::default()
    }

    pub fn new(stats: &[(StatId, f32)], coins: i32) -> Self {
        let mut v = heapless::Vec::new();
        for &s in stats {
            let _ = v.push(s);
        }
        Self { stats: v, coins }
    }

    pub fn apply(&self, ctx: &mut GameContext) {
        if !self.stats.is_empty() {
            ctx.apply_stat_changes(&self.stats);
        }
        if self.coins > 0 {
            ctx.coins += self.coins;
        }
    }
}
