//! Using the litterbox: the cat walks over, hops in, sits there looking
//! aloof or determined for a while, and hops back out. `errand` gets it to
//! the bathroom when it needs to go.

use crate::{
    assets::character::PoseId,
    behavior::{Behavior, BehaviorId, BehaviorState, GoToParams, NextBehavior},
    behaviors::common,
    context::{GameContext, StatId},
    entities::character::Character,
    litterbox, rand,
    scene::SceneId,
};

/// How far left of the box's middle the cat hops in from and out to.
const HOP_DX: i32 = 34;
const HOP_SECS: f32 = 0.5;
const HOP_HEIGHT: f32 = 11.0;
/// How far above the floor the cat sits on the litter.
const LITTER_Y: i32 = -4;
const WALK_SPEED: f32 = 16.0;
/// It can be a long way across the room.
const WALK_TIMEOUT: f32 = 90.0;
const SIT_SECS: (f32, f32) = (15.0, 30.0);
const POSE_SECS: (f32, f32) = (3.0, 7.0);

/// Aloof, or determined (the annoyed eyes are the determined walk's).
const POSES: &[PoseId] = &[
    PoseId::SittingSideAloof,
    PoseId::SittingForwardAloof,
    PoseId::SittingSideAnnoyed,
    PoseId::SittingSideNeutral,
    PoseId::SittingSillySideAloof,
];

#[derive(Clone, Copy, PartialEq, Eq)]
enum Phase {
    Walking,
    HoppingIn,
    Sitting,
    HoppingOut,
}

pub struct LitterboxBehavior {
    phase: Phase,
    t: f32,
    sit_secs: f32,
    next_pose_at: f32,
    /// The middle of the box.
    box_x: i32,
    walker_accum: f32,
    pose_id: PoseId,
}

impl LitterboxBehavior {
    pub fn new() -> Self {
        Self {
            phase: Phase::Walking,
            t: 0.0,
            sit_secs: SIT_SECS.0,
            next_pose_at: 0.0,
            box_x: 0,
            walker_accum: 0.0,
            pose_id: PoseId::WalkingSideDetermined,
        }
    }

    fn go(&mut self, phase: Phase) {
        self.phase = phase;
        self.t = 0.0;
    }

    /// Part of the way (0..1) through a hop from `from` to `to`, each an
    /// (x, height) pair.
    fn hop(character: &mut Character, from: (i32, i32), to: (i32, i32), s: f32) {
        let lerp = |a: i32, b: i32| a as f32 + (b - a) as f32 * s;
        character.pos.x = lerp(from.0, to.0) as i32;
        character.draw_y_offset = (lerp(from.1, to.1) - 4.0 * HOP_HEIGHT * s * (1.0 - s)) as i32;
    }
}

/// If the cat needs the litterbox: use it, or head for the next room on the
/// way there.
pub fn errand(ctx: &mut GameContext) -> Option<NextBehavior> {
    if !litterbox::is_due(ctx) {
        return None;
    }
    let next = match ctx.last_main_scene {
        SceneId::Bathroom if ctx.litterbox_x.is_some() => return Some(NextBehavior::Litterbox),
        SceneId::Treehouse => SceneId::Outside,
        SceneId::Outside | SceneId::Kitchen | SceneId::Garage => SceneId::Inside,
        SceneId::Inside | SceneId::Bedroom | SceneId::Study => SceneId::Bathroom,
        _ => return None,
    };
    log!(Pick, "needs the litterbox: off to {:?}", next);
    Some(NextBehavior::GoTo(GoToParams {
        target_x: ctx.scene_x_min,
        speed: 14.0,
        pending_scene: Some(next),
        then: None,
    }))
}

impl Behavior for LitterboxBehavior {
    fn id(&self) -> BehaviorId {
        BehaviorId::Litterbox
    }

    fn progress(&self) -> f32 {
        match self.phase {
            Phase::Walking | Phase::HoppingIn => 0.0,
            Phase::Sitting => (self.t / self.sit_secs).clamp(0.0, 1.0),
            Phase::HoppingOut => 1.0,
        }
    }

    fn pose(&self) -> PoseId {
        match self.phase {
            // Is anyone watching?
            Phase::Walking => common::over_shoulder(self.pose_id, self.t),
            _ => self.pose_id,
        }
    }

    fn enter(&mut self, ctx: &mut GameContext, character: &mut Character) {
        // Only the debug screen starts this where there's no box.
        self.box_x = ctx.litterbox_x.unwrap_or(character.pos.x);
        self.sit_secs = rand::rand_range_f32(&mut ctx.rng, SIT_SECS.0, SIT_SECS.1);
        self.pose_id = PoseId::WalkingSideDetermined;
    }

    fn update(&mut self, ctx: &mut GameContext, character: &mut Character, dt: f32) -> BehaviorState {
        self.t += dt;
        let beside = (self.box_x - HOP_DX).max(ctx.scene_x_min);
        match self.phase {
            Phase::Walking => {
                common::step_walker_to(character, ctx, beside, WALK_SPEED, dt, &mut self.walker_accum);
                if common::distance_to(character, beside) <= 1 {
                    character.pos.x = beside;
                    character.mirror_h = true;
                    self.pose_id = PoseId::RunningSideNeutral;
                    self.go(Phase::HoppingIn);
                } else if self.t >= WALK_TIMEOUT {
                    return BehaviorState::Completed;
                }
            }
            Phase::HoppingIn => {
                let s = (self.t / HOP_SECS).min(1.0);
                Self::hop(character, (beside, 0), (self.box_x, LITTER_Y), s);
                ctx.in_litterbox = s >= 0.5;
                if s >= 1.0 {
                    self.next_pose_at = 0.0;
                    self.go(Phase::Sitting);
                }
            }
            Phase::Sitting => {
                if self.t >= self.next_pose_at {
                    self.next_pose_at = self.t + rand::rand_range_f32(&mut ctx.rng, POSE_SECS.0, POSE_SECS.1);
                    self.pose_id = common::pick_pose(&mut ctx.rng, POSES);
                }
                if self.t >= self.sit_secs {
                    litterbox::record_use(ctx);
                    character.mirror_h = false;
                    self.pose_id = PoseId::RunningSideNeutral;
                    self.go(Phase::HoppingOut);
                }
            }
            Phase::HoppingOut => {
                let s = (self.t / HOP_SECS).min(1.0);
                Self::hop(character, (self.box_x, LITTER_Y), (beside, 0), s);
                ctx.in_litterbox = s < 0.5;
                if s >= 1.0 {
                    return BehaviorState::Completed;
                }
            }
        }
        BehaviorState::Running
    }

    fn exit(&mut self, ctx: &mut GameContext, _completed: bool) {
        ctx.in_litterbox = false;
    }

    fn apply_completion_bonus(&self, ctx: &mut GameContext, progress: f32) {
        if self.phase == Phase::HoppingOut {
            ctx.apply_stat_changes(&[(StatId::Comfort, 1.5 * progress)]);
        }
    }
}
