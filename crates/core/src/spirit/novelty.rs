//! New things: new places, and new things at home.
//!
//! **Places.** Each radio scan (Wi-Fi, or Bluetooth on boards without it)
//! is compared with what the cat knows (`places`): the share of what it
//! heard that it has never heard before is the place's *novelty*. The cat
//! keeps an [`Expectation`] of novelty, so a cat that travels a lot gets
//! used to strange places, and a homebody is struck by one. A surprising
//! amount of novelty stirs interest (more in curious cats) and alarm (more
//! in timid ones). Leaving home behind stirs both a little.
//!
//! **Things.** The cat notices toys, food and accessories it has never had
//! before ([`first_encounter`]) and goes to investigate them. What it has
//! seen is kept by save id, so it survives updates that add new things.

use super::expect::Expectation;
use crate::behavior::{BehaviorId, NextBehavior};
use crate::context::GameContext;
use crate::places::Strangeness;
use crate::save_v1::{food_from_id, food_id, toy_id};

/// Default novelty: a little, give or take.
pub const fn default_novelty() -> Expectation {
    Expectation::new(0.1, 0.2, 0.1)
}

/// What the cat makes of places. Saved.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PlaceSense {
    /// How much of what a scan hears is usually new.
    pub novelty: Expectation,
    /// Novelty of the last scan (RAM only, debug page).
    pub last: f32,
}

impl PlaceSense {
    pub const fn new() -> Self {
        Self {
            novelty: default_novelty(),
            last: 0.0,
        }
    }
}

impl Default for PlaceSense {
    fn default() -> Self {
        Self::new()
    }
}

/// A scan finished: `st` says how much of what it heard was never heard
/// before (its novelty) and how much is being learned; `was_home` /
/// `now_home` whether a familiar source was around before and after it.
pub fn on_scan(ctx: &mut GameContext, st: Strangeness, was_home: bool, now_home: bool) {
    let novelty = st.new;
    super::curiosity::on_scan(ctx, st, ctx.spirit.place.novelty.mean);
    let z = ctx.spirit.place.novelty.observe(novelty, 0.2);
    ctx.spirit.place.last = novelty;
    let curious = (ctx.curiosity / 100.0).clamp(0.0, 1.0);
    let timid = 1.0 - (ctx.courage / 100.0).clamp(0.0, 1.0);
    if z > 1.0 && novelty > 0.2 {
        ctx.spirit.affect.interest(novelty * (0.4 + 0.6 * curious));
        ctx.spirit.affect.alarm(novelty * 0.6 * timid);
    }
    if was_home && !now_home {
        ctx.spirit.affect.interest(0.2 * curious);
        ctx.spirit.affect.alarm(0.3 * timid);
    }
    log!(
        Spirit, "what the scan heard: new {:.2} (z {:.2}), learning {:.2}, home {} -> {}",
        novelty, z, st.learning, was_home, now_home
    );
}

/// What the cat has seen of the things it's owned, by save id. Saved.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Seen {
    pub food: u32,
    pub toys: u16,
    pub accessories: u32,
    /// False until the first look: a cat (or a save from before this) takes
    /// what's already there as known, not as a pile of firsts.
    pub ready: bool,
}

impl Seen {
    pub const fn new() -> Self {
        Self {
            food: 0,
            toys: 0,
            accessories: 0,
            ready: false,
        }
    }
}

fn owned(ctx: &GameContext) -> Seen {
    let mut s = Seen::new();
    for id in 0..32u8 {
        if let Some(item) = food_from_id(id) {
            if ctx.food_stock[item as usize] > 0 {
                s.food |= 1 << food_id(item);
            }
        }
    }
    for t in ctx.toys.iter() {
        s.toys |= 1 << toy_id(t.variant);
    }
    for a in ctx.accessories.iter() {
        let id = a.id.id();
        if id < 32 {
            s.accessories |= 1 << id;
        }
    }
    s.ready = true;
    s
}

/// Something the cat has never had is here: go and see. Called at each
/// behaviour pick; `None` when there's nothing new (or it can't go and look).
pub fn first_encounter(ctx: &mut GameContext) -> Option<NextBehavior> {
    // On a playdate it's in someone else's world; it'll notice back home.
    if ctx.visit.is_some() {
        return None;
    }
    let have = owned(ctx);
    let seen = &mut ctx.spirit.seen;
    if !seen.ready {
        *seen = have;
        return None;
    }
    let new = (have.food & !seen.food) != 0
        || (have.toys & !seen.toys) != 0
        || (have.accessories & !seen.accessories) != 0;
    if !new {
        return None;
    }
    seen.food |= have.food;
    seen.toys |= have.toys;
    seen.accessories |= have.accessories;
    ctx.spirit.affect.interest(0.4);
    ctx.spirit.brain.matters(0.5);

    let id = if ctx.curiosity >= 40.0 { BehaviorId::Investigating } else { BehaviorId::Sniffing };
    if crate::behaviors::common::sick_blocks(id, ctx) {
        return None;
    }
    log!(Spirit, "something it has never had is here: {}", id.name());
    Some(match id {
        BehaviorId::Investigating => NextBehavior::Investigating,
        _ => NextBehavior::Sniffing,
    })
}
