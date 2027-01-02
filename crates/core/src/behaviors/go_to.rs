//! Walk somewhere, and maybe on into another room. A long way is sometimes
//! partly run, by a cat that's up to it (see `plan_run`).

use crate::{
    assets::character::PoseId,
    behavior::{Behavior, BehaviorId, BehaviorState, GoToParams, NextBehavior},
    behaviors::common,
    context::{GameContext, StatId},
    entities::character::Character,
    rand,
    scene::SceneId,
};

/// Shortest trip (px) worth running any of: about a screen.
const RUN_MIN_DISTANCE: i32 = 120;
/// Too sick to run from here up, as for other lively behaviors
/// (`common::sick_blocks`).
const RUN_MAX_SICKNESS: f32 = 2.0;

/// Chance to run a long trip, from a so-so cat to a lively one, and the
/// average of energy, playfulness and fitness that each stands for.
const RUN_CHANCE: (f32, f32) = (0.25, 0.7);
const LIVELY: (f32, f32) = (40.0, 90.0);
const RUN_MIN_ENERGY: f32 = 35.0;
/// Getting in out of the weather with the strongest `common::shelter_urge`
/// (soaked, say), even a little tired. With less, nearer its usual chance.
const SHELTER_RUN_CHANCE: f32 = 0.85;
const SHELTER_MIN_ENERGY: f32 = 20.0;
/// The dash out of the bathroom after using the litterbox.
const LITTERBOX_RUN_CHANCE: f32 = 0.8;
const LITTERBOX_MIN_ENERGY: f32 = 25.0;

/// Pixels walked before breaking into a run.
const LEAD_IN: (f32, f32) = (10.0, 30.0);
/// Share of the rest that's run.
const RUN_SHARE: (f32, f32) = (0.5, 1.0);
/// Fewer pixels than this left to walk at the end, and it just runs them.
const MIN_WALK_OUT: i32 = 24;
const RUN_SPEED: (f32, f32) = (42.0, 50.0);
/// About what zoomies cost for the distance.
const ENERGY_PER_PX: f32 = 0.002;

/// The part of the trip that's run, from `start_left` to `stop_left` pixels
/// from the target.
struct Run {
    start_left: i32,
    stop_left: i32,
    speed: f32,
    pose: PoseId,
}

pub struct GoToBehavior {
    params: GoToParams,
    pose_id: PoseId,
    walker_accum: f32,
    run: Option<Run>,
    /// Pixels run so far.
    ran: i32,
}

impl GoToBehavior {
    pub fn new(params: GoToParams) -> Self {
        Self {
            params,
            pose_id: PoseId::WalkingSideNeutral,
            walker_accum: 0.0,
            run: None,
            ran: 0,
        }
    }
}

/// Whether to run some of a trip of `distance` pixels, and which part.
fn plan_run(params: &GoToParams, distance: i32, ctx: &mut GameContext) -> Option<Run> {
    // Off to settle down somewhere (`then`) is no time to run.
    if distance < RUN_MIN_DISTANCE || ctx.sickness >= RUN_MAX_SICKNESS || params.then.is_some() {
        return None;
    }
    let room = ctx.last_main_scene;
    let to_shelter = common::caught_in_weather(ctx)
        && params.pending_scene.is_some_and(|to| to != SceneId::Treehouse);
    let after_litterbox = room == SceneId::Bathroom
        && params.pending_scene.is_some()
        && ctx.recent_behaviors.iter().take(2).any(|b| *b == BehaviorId::Litterbox);

    let lively = (ctx.energy + ctx.playfulness + ctx.fitness) / 3.0;
    let t = ((lively - LIVELY.0) / (LIVELY.1 - LIVELY.0)).clamp(0.0, 1.0);
    let usual = RUN_CHANCE.0 + (RUN_CHANCE.1 - RUN_CHANCE.0) * t;

    let (chance, min_energy, pose) = if to_shelter {
        let chance = usual + (SHELTER_RUN_CHANCE - usual) * common::shelter_urge(ctx);
        (chance, SHELTER_MIN_ENERGY, PoseId::RunningSideNeutral)
    } else if after_litterbox {
        (LITTERBOX_RUN_CHANCE, LITTERBOX_MIN_ENERGY, PoseId::RunningSideCrazy)
    } else {
        (usual, RUN_MIN_ENERGY, PoseId::RunningSideNeutral)
    };
    if ctx.energy < min_energy || !rand::rand_bool(&mut ctx.rng, chance) {
        return None;
    }

    let start_left = distance - rand::rand_range_f32(&mut ctx.rng, LEAD_IN.0, LEAD_IN.1) as i32;
    let share = rand::rand_range_f32(&mut ctx.rng, RUN_SHARE.0, RUN_SHARE.1);
    let mut stop_left = start_left - (start_left as f32 * share) as i32;
    if stop_left < MIN_WALK_OUT {
        stop_left = 0;
    }
    log!(Cat, "in a hurry: running {} of {} px", start_left - stop_left, distance);
    Some(Run {
        start_left,
        stop_left,
        speed: rand::rand_range_f32(&mut ctx.rng, RUN_SPEED.0, RUN_SPEED.1),
        pose,
    })
}

impl Behavior for GoToBehavior {
    fn id(&self) -> BehaviorId {
        BehaviorId::GoTo
    }

    fn progress(&self) -> f32 {
        0.5
    }

    fn pose(&self) -> PoseId {
        self.pose_id
    }

    fn enter(&mut self, ctx: &mut GameContext, character: &mut Character) {
        self.pose_id = PoseId::WalkingSideNeutral;
        character.mirror_h = self.params.target_x > character.pos.x;
        self.run = plan_run(&self.params, common::distance_to(character, self.params.target_x), ctx);
        self.ran = 0;
    }

    fn update(
        &mut self,
        ctx: &mut GameContext,
        character: &mut Character,
        dt: f32,
    ) -> BehaviorState {
        let left = common::distance_to(character, self.params.target_x);
        let running = self.run.as_ref().filter(|r| left <= r.start_left && left > r.stop_left);
        let (speed, pose) = match running {
            Some(r) => (r.speed, common::over_shoulder(r.pose, self.ran as f32 / r.speed)),
            None => (self.params.speed, PoseId::WalkingSideNeutral),
        };
        let running = running.is_some();
        self.pose_id = pose;
        common::step_walker_to(
            character,
            ctx,
            self.params.target_x,
            speed,
            dt,
            &mut self.walker_accum,
        );
        let now_left = common::distance_to(character, self.params.target_x);
        if running {
            self.ran += left - now_left;
        }
        if now_left <= 1 {
            character.pos.x = self.params.target_x;
            if let Some(scene) = self.params.pending_scene {
                ctx.pending_scene = Some(scene);
            }
            return BehaviorState::Completed;
        }
        BehaviorState::Running
    }

    fn next(&self, _ctx: &GameContext) -> Option<NextBehavior> {
        self.params.then.map(|t| t.into_next())
    }

    fn apply_completion_bonus(&self, ctx: &mut GameContext, _progress: f32) {
        if self.ran > 0 {
            ctx.apply_stat_changes(&[(StatId::Energy, -(self.ran as f32) * ENERGY_PER_PX)]);
        }
    }
}
