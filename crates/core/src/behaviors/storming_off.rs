//! Storming off: a cat that refused the player while upset
//! (`common::refusal`) stands glaring at them, irked, then stomps away, head
//! down, to the far side of the room and flops down there, ears back. It is
//! body language only: the refusal already cost what it costs, so there's
//! no stat change here. Only ever chained from a refusal (or the debug
//! screen), never picked on its own.

use crate::{
    assets::character::PoseId,
    behavior::{Behavior, BehaviorId, BehaviorState},
    behaviors::common,
    context::GameContext,
    entities::character::Character,
    rand,
};

/// How far short of the room's edge the march stops.
const EDGE_MARGIN: i32 = 20;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Phase {
    /// Standing irked, glaring.
    Snub,
    /// Head down, marching off.
    March,
    /// Lying down cross at the far end.
    Flop,
}

pub struct StormingOffBehavior {
    phase: Phase,
    phase_timer: f32,
    snub_duration: f32,
    /// The longest the march lasts, so a wide room doesn't take the cat
    /// out of view.
    march_duration: f32,
    flop_duration: f32,
    speed: f32,
    target_x: i32,
    walker_accum: f32,
    pose_id: PoseId,
}

impl StormingOffBehavior {
    pub fn new() -> Self {
        Self {
            phase: Phase::Snub,
            phase_timer: 0.0,
            snub_duration: 2.0,
            march_duration: 4.0,
            flop_duration: 20.0,
            speed: 22.0,
            target_x: 0,
            walker_accum: 0.0,
            pose_id: PoseId::StandingSideIrked,
        }
    }

    fn go(&mut self, phase: Phase, pose: PoseId) {
        self.phase = phase;
        self.phase_timer = 0.0;
        self.pose_id = pose;
    }
}

impl Behavior for StormingOffBehavior {
    fn id(&self) -> BehaviorId {
        BehaviorId::StormingOff
    }

    fn progress(&self) -> f32 {
        match self.phase {
            Phase::Snub | Phase::March => 0.0,
            Phase::Flop => (self.phase_timer / self.flop_duration).clamp(0.0, 1.0),
        }
    }

    fn pose(&self) -> PoseId {
        match self.phase {
            // Is anyone coming after it?
            Phase::March => common::over_shoulder(self.pose_id, self.phase_timer),
            _ => self.pose_id,
        }
    }

    fn enter(&mut self, ctx: &mut GameContext, character: &mut Character) {
        self.snub_duration = rand::rand_range_f32(&mut ctx.rng, 1.5, 3.0);
        self.march_duration = rand::rand_range_f32(&mut ctx.rng, 3.0, 6.0);
        self.flop_duration = rand::rand_range_f32(&mut ctx.rng, 15.0, 30.0);
        self.speed = rand::rand_range_f32(&mut ctx.rng, 20.0, 25.0);
        self.walker_accum = 0.0;
        // Away to whichever side of the room has more of it.
        let left = ctx.scene_x_min + EDGE_MARGIN;
        let right = ctx.scene_x_max - EDGE_MARGIN;
        let x = character.pos.x;
        self.target_x = if x - left > right - x { left } else { right };
        self.go(Phase::Snub, PoseId::StandingSideIrked);
    }

    fn update(
        &mut self,
        ctx: &mut GameContext,
        character: &mut Character,
        dt: f32,
    ) -> BehaviorState {
        self.phase_timer += dt;
        match self.phase {
            Phase::Snub if self.phase_timer >= self.snub_duration => {
                character.mirror_h = self.target_x > character.pos.x;
                self.go(Phase::March, PoseId::WalkingSideDetermined);
            }
            Phase::March => {
                common::step_walker_to(
                    character,
                    ctx,
                    self.target_x,
                    self.speed,
                    dt,
                    &mut self.walker_accum,
                );
                if common::distance_to(character, self.target_x) <= 1
                    || self.phase_timer >= self.march_duration
                {
                    self.go(Phase::Flop, PoseId::LayingSideAngry);
                }
            }
            Phase::Flop if self.phase_timer >= self.flop_duration => {
                return BehaviorState::Completed;
            }
            _ => {}
        }
        BehaviorState::Running
    }
}
