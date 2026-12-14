//! Leaf diving. Through the fall-leaves days the backyard has a leaf pile
//! (see [`crate::entities::leaf_pile`]). A playful cat idling outside
//! sometimes lines up a run at it, crouches with a wiggle, charges, and
//! slides right in, scattering leaves everywhere. Then it sits in the
//! remains looking very pleased while they flutter down.
//!
//! Chained from [`super::idle::IdleBehavior`] through [`maybe_dive`];
//! never auto-selected. The room scatters the pile when the cat sets
//! `ctx.leaf_pile_hit`.

use crate::{
    assets::character::PoseId,
    behavior::{Behavior, BehaviorId, BehaviorState, NextBehavior},
    behaviors::{
        common,
        idle::{idle_bonus, mood, Mood},
    },
    context::GameContext,
    entities::character::Character,
    rand,
    scene::SceneId,
};

/// Chance a finished idle turns into a dive, for the most playful cat
/// (scaled down with playfulness).
const MAX_CHANCE: f32 = 0.5;
const MIN_PLAYFULNESS: f32 = 40.0;
const MIN_ENERGY: f32 = 35.0;
/// Game minutes from one dive to the earliest next one (1 game minute is
/// 15 real seconds).
const COOLDOWN_MIN: u32 = 60;
/// How far back from the pile the cat starts its run.
const RUN_UP: i32 = 30;
const WALK_SPEED: f32 = 18.0;
const CHARGE_SPEED: f32 = 55.0;
/// Seconds: longest walk to the run-up spot, the crouch, the slide
/// through the pile and the time spent enjoying it after.
const LINE_UP_MAX_SECS: f32 = 15.0;
const CROUCH_SECS: f32 = 1.2;
const SLIDE_SECS: f32 = 0.6;
const REVEL_MIN_SECS: f32 = 4.0;
const REVEL_MAX_SECS: f32 = 7.0;
/// The cat hits the pile once this far into it.
const HIT_DEPTH: i32 = 3;

/// Where the cat starts its run at the pile spanning `left..=right`, and
/// which way it'll run, from whichever side it's nearer (or the only one
/// with room).
fn run_up(ctx: &GameContext, from_x: i32, left: i32, right: i32) -> Option<(i32, i32)> {
    let ok = |x: i32| x >= ctx.scene_x_min && x <= ctx.scene_x_max;
    let (lx, rx) = (left - RUN_UP, right + RUN_UP);
    let from_left = (from_x - lx).abs() <= (from_x - rx).abs();
    match (ok(lx), ok(rx)) {
        (true, true) if from_left => Some((lx, 1)),
        (true, true) => Some((rx, -1)),
        (true, false) => Some((lx, 1)),
        (false, true) => Some((rx, -1)),
        (false, false) => None,
    }
}

/// Whether a finished idle should turn into a dive at the leaf pile.
pub fn maybe_dive(ctx: &GameContext) -> Option<NextBehavior> {
    let pile = ctx.leaf_pile?;
    if !pile.ready
        || ctx.last_main_scene != SceneId::Outside
        || ctx.visit.is_some()
        || ctx.sickness >= 2.0
        || ctx.playfulness < MIN_PLAYFULNESS
        || ctx.energy < MIN_ENERGY
    {
        return None;
    }
    if let Some(last) = ctx.last_leaf_dive_minute {
        if ctx.game_minute().saturating_sub(last) < COOLDOWN_MIN {
            return None;
        }
    }
    // A stream of its own, so it doesn't roll the same as the witch moon.
    let mut rng = ctx.rng ^ 0x1EAF_D1FE;
    if !rand::rand_bool(&mut rng, MAX_CHANCE * ctx.playfulness / 100.0) {
        return None;
    }
    Some(NextBehavior::LeafDive)
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Phase {
    LineUp,
    Crouch,
    Charge,
    Slide,
    Revel,
}

pub struct LeafDiveBehavior {
    phase: Phase,
    timer: f32,
    pose_id: PoseId,
    run_x: i32,
    /// +1 running right, -1 left.
    dir: i32,
    /// Where it hits the pile.
    hit_x: i32,
    accum: f32,
    revel_secs: f32,
}

impl LeafDiveBehavior {
    pub fn new() -> Self {
        Self {
            phase: Phase::LineUp,
            timer: 0.0,
            pose_id: PoseId::WalkingSideNeutral,
            run_x: 0,
            dir: 1,
            hit_x: 0,
            accum: 0.0,
            revel_secs: REVEL_MIN_SECS,
        }
    }

    fn go(&mut self, phase: Phase, pose: PoseId) {
        self.phase = phase;
        self.timer = 0.0;
        self.pose_id = pose;
    }
}

impl Behavior for LeafDiveBehavior {
    fn id(&self) -> BehaviorId {
        BehaviorId::LeafDive
    }

    fn progress(&self) -> f32 {
        match self.phase {
            Phase::LineUp => 0.0,
            Phase::Crouch => 0.1,
            Phase::Charge => 0.3,
            Phase::Slide => 0.6,
            Phase::Revel => 0.6 + 0.4 * (self.timer / self.revel_secs).clamp(0.0, 1.0),
        }
    }

    fn pose(&self) -> PoseId {
        self.pose_id
    }

    fn enter(&mut self, ctx: &mut GameContext, character: &mut Character) {
        self.go(Phase::LineUp, PoseId::WalkingSideNeutral);
        self.accum = 0.0;
        self.revel_secs = rand::rand_range_f32(&mut ctx.rng, REVEL_MIN_SECS, REVEL_MAX_SECS);
        ctx.last_leaf_dive_minute = Some(ctx.game_minute());
        let Some(pile) = ctx.leaf_pile else {
            return;
        };
        if let Some((x, dir)) = run_up(ctx, character.pos.x, pile.left, pile.right) {
            self.run_x = x;
            self.dir = dir;
            self.hit_x = if dir > 0 { pile.left + HIT_DEPTH } else { pile.right - HIT_DEPTH };
        } else {
            // Nowhere to run from: just sit and enjoy the view.
            self.go(Phase::Revel, PoseId::SittingSideNeutral);
        }
    }

    fn update(&mut self, ctx: &mut GameContext, character: &mut Character, dt: f32) -> BehaviorState {
        self.timer += dt;
        let heaped = ctx.leaf_pile.is_some_and(|p| p.ready);
        match self.phase {
            Phase::LineUp => {
                if !heaped || self.timer >= LINE_UP_MAX_SECS {
                    return BehaviorState::Completed;
                }
                if common::distance_to(character, self.run_x) <= 1 {
                    character.pos.x = self.run_x;
                    character.mirror_h = self.dir > 0;
                    self.go(Phase::Crouch, PoseId::LeaningForwardSidePounce);
                } else {
                    common::step_walker_to(character, ctx, self.run_x, WALK_SPEED, dt, &mut self.accum);
                }
            }
            Phase::Crouch => {
                if !heaped {
                    return BehaviorState::Completed;
                }
                character.mirror_h = self.dir > 0;
                if self.timer >= CROUCH_SECS {
                    self.accum = 0.0;
                    self.go(Phase::Charge, PoseId::RunningSideCrazy);
                }
            }
            Phase::Charge => {
                let bounced = common::step_walker(character, ctx, self.dir, CHARGE_SPEED, dt, &mut self.accum);
                let there = (character.pos.x - self.hit_x) * self.dir >= 0;
                if there {
                    ctx.leaf_pile_hit = Some(self.dir as i8);
                    self.go(Phase::Slide, PoseId::LeaningForwardSidePounce);
                } else if bounced || self.timer >= LINE_UP_MAX_SECS {
                    return BehaviorState::Completed;
                }
            }
            Phase::Slide => {
                // Skidding to a stop in the leaves.
                let left = (1.0 - self.timer / SLIDE_SECS).max(0.0);
                common::step_walker(character, ctx, self.dir, CHARGE_SPEED * left, dt, &mut self.accum);
                if self.timer >= SLIDE_SECS {
                    let pose = match mood(ctx) {
                        Mood::Upset => PoseId::SittingSideNeutral,
                        _ if rand::rand_bool(&mut ctx.rng, 0.5) => PoseId::SittingSideHappy,
                        _ => PoseId::SittingForwardHappy,
                    };
                    self.go(Phase::Revel, pose);
                }
            }
            Phase::Revel => {
                if self.timer >= self.revel_secs {
                    return BehaviorState::Completed;
                }
            }
        }
        BehaviorState::Running
    }

    fn apply_completion_bonus(&self, ctx: &mut GameContext, progress: f32) {
        // Stands in for the idle it came from.
        idle_bonus(ctx, progress);
    }
}
