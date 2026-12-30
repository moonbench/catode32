//! Hearing something up there: the cat looks up and about at the ceiling,
//! its eyes going back and forth between overhead and up ahead, in whatever
//! stance it was in. Rain or a storm drumming on the roof often sets it off;
//! otherwise it's a critter in the attic, a ghost, or just greebles.
//!
//! It follows on from a finished idle or lounge indoors ([`maybe_hear`]) and
//! is never picked on its own.

use crate::{
    assets::character::{
        Look, PoseId, BODY_FRONT_SITTING, BODY_SIDE_LAYING, BODY_SIDE_SITTING, BODY_SIDE_SITTING2, BODY_SIDE_STANDING,
        HEAD_SIDE_SLEEP1, HEAD_SIDE_SLEEP3, TAIL_WRAP,
    },
    behavior::{Behavior, BehaviorId, BehaviorState, NextBehavior},
    behaviors::common,
    context::{GameContext, StatId},
    entities::character::Character,
    rand,
    time_system::Weather,
};

/// Chance a finished idle or lounge turns into this: a storm or rain on the
/// roof, nothing in particular, and nothing in particular in Halloween
/// season.
const STORM_CHANCE: f32 = 0.35;
const RAIN_CHANCE: f32 = 0.2;
const GREEBLES_CHANCE: f32 = 0.04;
const SPOOKY_CHANCE: f32 = 0.12;

/// How many times it looks one way or the other, and how long each lasts.
const LOOKS_MIN: u32 = 4;
const LOOKS_MAX: u32 = 9;
const LOOK_MIN_SECS: f32 = 1.0;
const LOOK_MAX_SECS: f32 = 3.5;
/// Eyes back down before it gets on with things.
const SETTLE_SECS: f32 = 4.0;

/// Whether the cat, done idling or lounging, hears something overhead.
pub fn maybe_hear(ctx: &GameContext) -> Option<NextBehavior> {
    // It takes a roof.
    if ctx.on_vacation
        || common::is_outdoor(ctx.last_main_scene)
        || ctx.visit.is_some()
        || ctx.sickness >= 5.0
        || ctx.recent_index(BehaviorId::LookingUp).is_some()
    {
        return None;
    }
    let chance = match ctx.weather {
        Weather::Storm => STORM_CHANCE,
        Weather::Rain => RAIN_CHANCE,
        _ if ctx.spooky_season() => SPOOKY_CHANCE,
        _ => GREEBLES_CHANCE,
    };
    // A stream of its own, so it doesn't roll the same as what else might
    // follow.
    let mut rng = ctx.rng ^ 0x6EEB_1E55;
    rand::rand_bool(&mut rng, chance).then_some(NextBehavior::LookingUp)
}

pub struct LookingUpBehavior {
    /// The stance it's in, eyes level.
    base: PoseId,
    look: Look,
    looks: u32,
    looks_done: u32,
    timer: f32,
    look_secs: f32,
}

impl LookingUpBehavior {
    pub fn new() -> Self {
        Self {
            base: PoseId::SittingSideNeutral,
            look: Look::Up,
            looks: LOOKS_MIN,
            looks_done: 0,
            timer: 0.0,
            look_secs: LOOK_MIN_SECS,
        }
    }

    /// The neutral pose for the stance `from` is in. One that can't look up
    /// (facing away, say) becomes a side sit.
    fn stance(rng: &mut u32, from: PoseId) -> PoseId {
        let pose = from.data();
        let body = |b| core::ptr::eq(pose.body, b);
        if body(&BODY_SIDE_STANDING) {
            PoseId::StandingSideNeutral
        } else if body(&BODY_SIDE_SITTING2) {
            PoseId::SittingSillySideNeutral
        } else if body(&BODY_FRONT_SITTING) {
            PoseId::SittingForwardOut
        } else if body(&BODY_SIDE_LAYING) && core::ptr::eq(pose.head, &HEAD_SIDE_SLEEP1) {
            PoseId::LayingSideOut
        } else if body(&BODY_SIDE_LAYING) && core::ptr::eq(pose.head, &HEAD_SIDE_SLEEP3) {
            PoseId::LayingSideOut2
        } else if body(&BODY_SIDE_LAYING) {
            PoseId::LayingSideNeutral
        } else if core::ptr::eq(pose.tail, &TAIL_WRAP) {
            PoseId::SittingSideNeutralWrapped
        } else if body(&BODY_SIDE_SITTING) {
            PoseId::SittingSideNeutral
        } else {
            common::maybe_wrap_tail(rng, PoseId::SittingSideNeutral)
        }
    }

    /// Somewhere else up there: from side-on it's one or the other, facing
    /// out there are three ways to look.
    fn look_elsewhere(&mut self, rng: &mut u32) {
        self.look = match (self.look, self.base.looks_out() && rand::rand_bool(rng, 0.5)) {
            (Look::Up, true) => Look::UpBack,
            (Look::Up, false) => Look::UpAhead,
            (Look::UpAhead, true) => Look::UpBack,
            (Look::UpBack, true) => Look::UpAhead,
            _ => Look::Up,
        };
    }

    fn settling(&self) -> bool {
        self.looks_done >= self.looks
    }
}

impl Behavior for LookingUpBehavior {
    fn id(&self) -> BehaviorId {
        BehaviorId::LookingUp
    }

    fn progress(&self) -> f32 {
        self.looks_done as f32 / self.looks as f32
    }

    fn pose(&self) -> PoseId {
        if self.settling() {
            self.base
        } else {
            self.base.looking(self.look).unwrap_or(self.base)
        }
    }

    fn enter(&mut self, ctx: &mut GameContext, character: &mut Character) {
        self.base = Self::stance(&mut ctx.rng, character.pose_id);
        self.look = if rand::rand_bool(&mut ctx.rng, 0.5) { Look::Up } else { Look::UpAhead };
        self.looks = rand::rand_range_u32(&mut ctx.rng, LOOKS_MIN, LOOKS_MAX);
        self.looks_done = 0;
        self.timer = 0.0;
        self.look_secs = rand::rand_range_f32(&mut ctx.rng, LOOK_MIN_SECS, LOOK_MAX_SECS);
    }

    fn update(&mut self, ctx: &mut GameContext, _: &mut Character, dt: f32) -> BehaviorState {
        self.timer += dt;
        if self.settling() {
            return if self.timer >= SETTLE_SECS { BehaviorState::Completed } else { BehaviorState::Running };
        }
        if self.timer >= self.look_secs {
            self.timer = 0.0;
            self.looks_done += 1;
            self.look_elsewhere(&mut ctx.rng);
            self.look_secs = rand::rand_range_f32(&mut ctx.rng, LOOK_MIN_SECS, LOOK_MAX_SECS);
        }
        BehaviorState::Running
    }

    fn apply_completion_bonus(&self, ctx: &mut GameContext, progress: f32) {
        ctx.apply_stat_changes(&[
            (StatId::Curiosity, 0.05 * progress),
            (StatId::Focus, -0.05 * progress),
        ]);
    }
}
