//! Walking to and fro across the room, which is what pacing and meandering
//! both are (see `behaviors::pacing` and `behaviors::meandering`).

use crate::{
    assets::character::PoseId,
    behavior::BehaviorState,
    behaviors::common,
    context::GameContext,
    entities::character::Character,
    rand,
};

/// How close to the ends of the room it turns back.
const MARGIN: i32 = 20;

/// How one kind of walk goes. Each range is rolled for every walk.
pub struct Gait {
    pub pose: PoseId,
    /// Seconds sitting before it sets off, and again once it stops.
    pub pause_secs: (f32, f32),
    pub walk_secs: (u32, u32),
    /// Pixels a second.
    pub speed: (u32, u32),
    /// Seconds until it turns around, the first time and after that.
    pub first_turn_secs: (f32, f32),
    pub turn_secs: (f32, f32),
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Phase {
    Starting,
    Walking,
    Stopping,
}

pub struct ToAndFro {
    gait: &'static Gait,
    phase: Phase,
    phase_timer: f32,
    pose_id: PoseId,
    start_duration: f32,
    walk_duration: f32,
    stop_duration: f32,
    speed: f32,
    dir: i32,
    turn_timer: f32,
    /// Turns around once `turn_timer` gets here.
    turn_after: f32,
    walker_accum: f32,
}

impl ToAndFro {
    pub fn new(gait: &'static Gait) -> Self {
        Self {
            gait,
            phase: Phase::Starting,
            phase_timer: 0.0,
            pose_id: PoseId::SittingSideNeutral,
            start_duration: gait.pause_secs.0,
            walk_duration: gait.walk_secs.0 as f32,
            stop_duration: gait.pause_secs.0,
            speed: gait.speed.0 as f32,
            dir: 1,
            turn_timer: 0.0,
            turn_after: gait.first_turn_secs.0,
            walker_accum: 0.0,
        }
    }

    pub fn progress(&self) -> f32 {
        match self.phase {
            Phase::Starting => 0.0,
            Phase::Walking => (self.phase_timer / self.walk_duration).clamp(0.0, 1.0),
            Phase::Stopping => 1.0,
        }
    }

    pub fn pose(&self) -> PoseId {
        self.pose_id
    }

    /// Seconds it has been walking, while it is.
    pub fn walking_for(&self) -> Option<f32> {
        (self.phase == Phase::Walking).then_some(self.phase_timer)
    }

    pub fn enter(&mut self, ctx: &mut GameContext) {
        let gait = self.gait;
        let rng = &mut ctx.rng;
        *self = Self::new(gait);
        self.start_duration = rand::rand_range_f32(rng, gait.pause_secs.0, gait.pause_secs.1);
        self.walk_duration = rand::rand_range_u32(rng, gait.walk_secs.0, gait.walk_secs.1) as f32;
        self.stop_duration = rand::rand_range_f32(rng, gait.pause_secs.0, gait.pause_secs.1);
        self.speed = rand::rand_range_u32(rng, gait.speed.0, gait.speed.1) as f32;
        self.dir = if rand::rand_bool(rng, 0.5) { 1 } else { -1 };
        self.turn_after = rand::rand_range_f32(rng, gait.first_turn_secs.0, gait.first_turn_secs.1);
    }

    pub fn update(&mut self, ctx: &mut GameContext, character: &mut Character, dt: f32) -> BehaviorState {
        self.phase_timer += dt;
        match self.phase {
            Phase::Starting if self.phase_timer >= self.start_duration => {
                self.phase = Phase::Walking;
                self.phase_timer = 0.0;
                self.pose_id = self.gait.pose;
            }
            Phase::Walking => {
                common::step_walker(character, ctx, self.dir, self.speed, dt, &mut self.walker_accum);
                character.mirror_h = self.dir > 0;

                let (x_min, x_max) = (ctx.scene_x_min + MARGIN, ctx.scene_x_max - MARGIN);
                if character.pos.x <= x_min {
                    character.pos.x = x_min;
                    self.turn(1, ctx, character);
                } else if character.pos.x >= x_max {
                    character.pos.x = x_max;
                    self.turn(-1, ctx, character);
                }

                self.turn_timer += dt;
                if self.turn_timer >= self.turn_after {
                    self.turn(-self.dir, ctx, character);
                }

                if self.phase_timer >= self.walk_duration {
                    self.phase = Phase::Stopping;
                    self.phase_timer = 0.0;
                    self.pose_id = common::aloof_stop(&mut ctx.rng);
                }
            }
            Phase::Stopping if self.phase_timer >= self.stop_duration => {
                return BehaviorState::Completed;
            }
            _ => {}
        }
        BehaviorState::Running
    }

    fn turn(&mut self, dir: i32, ctx: &mut GameContext, character: &mut Character) {
        self.dir = dir;
        self.turn_timer = 0.0;
        self.turn_after = rand::rand_range_f32(&mut ctx.rng, self.gait.turn_secs.0, self.gait.turn_secs.1);
        character.mirror_h = dir > 0;
    }
}
