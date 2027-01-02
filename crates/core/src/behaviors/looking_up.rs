//! Something up there: the cat looks up, its eyes going back and forth
//! between overhead and up ahead, in whatever stance it was in.
//!
//! Indoors it hears something, and looks about at the ceiling. Rain or a
//! storm drumming on the roof often sets it off; otherwise it's a critter in
//! the attic, a ghost, or just greebles. Outdoors it gazes at the planets
//! while they're lined up, in fewer, longer looks their way.
//!
//! It follows on from a finished idle or lounge ([`maybe_look_up`]) and is
//! never picked on its own.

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
    sky::{aligned_planets_out, meteor_weather_ok},
    time_system::Weather,
};

/// Chance a finished idle or lounge turns into this: a storm or rain on the
/// roof, nothing in particular, and nothing in particular in Halloween
/// season.
const STORM_CHANCE: f32 = 0.35;
const RAIN_CHANCE: f32 = 0.2;
const GREEBLES_CHANCE: f32 = 0.04;
const SPOOKY_CHANCE: f32 = 0.12;
/// And the chance it notices lined-up planets, when they're out.
const PLANETS_CHANCE: f32 = 0.3;

/// How many times it looks one way or the other, and how long each lasts.
const LOOKS_MIN: u32 = 4;
const LOOKS_MAX: u32 = 9;
const LOOK_MIN_SECS: f32 = 1.0;
const LOOK_MAX_SECS: f32 = 3.5;
/// The same, gazing at the planets.
const GAZES_MIN: u32 = 3;
const GAZES_MAX: u32 = 5;
const GAZE_MIN_SECS: f32 = 3.5;
const GAZE_MAX_SECS: f32 = 8.0;
/// Eyes back down before it gets on with things.
const SETTLE_SECS: f32 = 4.0;

/// Whether the cat, done idling or lounging, looks up: at something
/// overhead indoors, or at the planets outdoors.
pub fn maybe_look_up(ctx: &GameContext) -> Option<NextBehavior> {
    if ctx.on_vacation
        || ctx.visit.is_some()
        || ctx.sickness >= 5.0
        || ctx.recent_index(BehaviorId::LookingUp).is_some()
    {
        return None;
    }
    let chance = if common::is_outdoor(ctx.last_main_scene) {
        planets_to_see(ctx).map(|_| PLANETS_CHANCE)?
    } else {
        match ctx.weather {
            Weather::Storm => STORM_CHANCE,
            Weather::Rain => RAIN_CHANCE,
            _ if ctx.spooky_season() => SPOOKY_CHANCE,
            _ => GREEBLES_CHANCE,
        }
    };
    // A stream of its own, so it doesn't roll the same as what else might
    // follow.
    let mut rng = ctx.rng ^ 0x6EEB_1E55;
    rand::rand_bool(&mut rng, chance).then_some(NextBehavior::LookingUp)
}

/// Lined-up planets to gaze at from here, and the side of the sky they're
/// on: `true` for the right.
fn planets_to_see(ctx: &GameContext) -> Option<bool> {
    let outdoors = common::is_outdoor(ctx.last_main_scene) && meteor_weather_ok(ctx.weather);
    let along = outdoors.then(|| aligned_planets_out(ctx))??;
    Some(along > 0.5)
}

pub struct LookingUpBehavior {
    /// The stance it's in, eyes level.
    base: PoseId,
    look: Look,
    /// Gazing at the planets: whether they're in front of it, not behind.
    gazing: Option<bool>,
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
            gazing: None,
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
    /// out there are three ways to look. Gazing, it's overhead or toward the
    /// planets, as far as it can look that way.
    fn look_elsewhere(&mut self, rng: &mut u32) {
        if let Some(ahead) = self.gazing {
            self.look = match self.look {
                Look::Up if ahead => Look::UpAhead,
                Look::Up if self.base.looks_out() => Look::UpBack,
                _ => Look::Up,
            };
            return;
        }
        self.look = match (self.look, self.base.looks_out() && rand::rand_bool(rng, 0.5)) {
            (Look::Up, true) => Look::UpBack,
            (Look::Up, false) => Look::UpAhead,
            (Look::UpAhead, true) => Look::UpBack,
            (Look::UpBack, true) => Look::UpAhead,
            _ => Look::Up,
        };
    }

    /// How long it looks one way.
    fn look_time(&self, rng: &mut u32) -> f32 {
        match self.gazing {
            Some(_) => rand::rand_range_f32(rng, GAZE_MIN_SECS, GAZE_MAX_SECS),
            None => rand::rand_range_f32(rng, LOOK_MIN_SECS, LOOK_MAX_SECS),
        }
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
        self.gazing = planets_to_see(ctx).map(|right| right == character.mirror_h);
        self.look = Look::Up;
        if self.gazing.is_some() {
            self.look_elsewhere(&mut ctx.rng);
            self.looks = rand::rand_range_u32(&mut ctx.rng, GAZES_MIN, GAZES_MAX);
        } else {
            if rand::rand_bool(&mut ctx.rng, 0.5) {
                self.look = Look::UpAhead;
            }
            self.looks = rand::rand_range_u32(&mut ctx.rng, LOOKS_MIN, LOOKS_MAX);
        }
        self.looks_done = 0;
        self.timer = 0.0;
        self.look_secs = self.look_time(&mut ctx.rng);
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
            self.look_secs = self.look_time(&mut ctx.rng);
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
