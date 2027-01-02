use embedded_graphics::prelude::Point;
use crate::t;

use crate::{
    assets::character::PoseId,
    behavior::{Behavior, BehaviorId, BehaviorState, NextBehavior, YawnThen},
    behaviors::common,
    context::{GameContext, StatId},
    entities::character::Character,
    rand,
    render::Renderer,
    scene::SceneId,
};

const NAP_POSES: &[PoseId] = &[
    PoseId::SleepingSideModest,
    PoseId::SleepingSideCrossed,
];

#[derive(Clone, Copy, PartialEq, Eq)]
enum Phase {
    Settling,
    Napping,
    Waking,
}

pub struct NappingBehavior {
    phase: Phase,
    phase_timer: f32,
    settle_duration: f32,
    nap_duration: f32,
    wake_duration: f32,
    pose_id: PoseId,
    nap_pose: PoseId,
    z_timer: f32,
    /// Seconds asleep not yet credited (see `common::apply_rest`).
    rest_pending: f32,
}

impl NappingBehavior {
    pub fn new() -> Self {
        Self {
            phase: Phase::Settling,
            phase_timer: 0.0,
            settle_duration: 3.0,
            nap_duration: 20.0,
            wake_duration: 3.0,
            pose_id: PoseId::SittingSideLookingDown,
            nap_pose: PoseId::SleepingSideModest,
            z_timer: 0.0,
            rest_pending: 0.0,
        }
    }

    /// Wake in about 3 seconds, unless it was about to anyway.
    fn rouse(&mut self) {
        self.nap_duration = self.nap_duration.min(self.phase_timer + 3.0);
    }

    pub fn can_trigger(ctx: &GameContext) -> bool {
        if ctx.sickness >= 8.0 {
            return true;
        }
        let threshold = if ctx.sickness >= 5.0 {
            97.0
        } else if ctx.sickness >= 2.0 {
            85.0
        } else {
            let mut t = if ctx.time_hours >= 21 || ctx.time_hours < 6 {
                85.0
            } else {
                60.0
            };
            if ctx.last_main_scene == SceneId::Bedroom {
                t += 20.0;
            }
            t
        };
        ctx.energy < threshold
    }

    pub fn priority(ctx: &GameContext, rng: &mut u32) -> u32 {
        let lo = ctx.energy * 0.3;
        let hi = (ctx.energy * 2.5).max(ctx.energy * 0.5);
        let mut base = rand::rand_range_f32(rng, lo, hi);
        if ctx.time_hours >= 19 || ctx.time_hours < 6 {
            base *= 0.5;
        }
        if ctx.last_main_scene == SceneId::Bedroom {
            base *= 0.55;
        }
        base.max(0.0) as u32
    }
}

impl Behavior for NappingBehavior {
    fn id(&self) -> BehaviorId {
        BehaviorId::Napping
    }

    fn progress(&self) -> f32 {
        match self.phase {
            Phase::Settling => 0.0,
            Phase::Napping => (self.phase_timer / self.nap_duration).clamp(0.0, 1.0),
            Phase::Waking => 1.0,
        }
    }

    fn pose(&self) -> PoseId {
        self.pose_id
    }

    fn enter(&mut self, ctx: &mut GameContext, _character: &mut Character) {
        self.phase = Phase::Settling;
        self.phase_timer = 0.0;
        self.settle_duration = rand::rand_range_f32(&mut ctx.rng, 1.0, 5.0);
        let (lo, hi) = crate::needs::NAP.secs;
        self.nap_duration = rand::rand_range_u32(&mut ctx.rng, lo, hi) as f32;
        self.rest_pending = 0.0;
        self.wake_duration = rand::rand_range_f32(&mut ctx.rng, 1.0, 5.0);
        self.nap_pose = common::pick_sleep_pose(ctx, NAP_POSES);
        let pose = common::vary_down(&mut ctx.rng, PoseId::SittingSideLookingDown);
        self.pose_id = common::maybe_wrap_tail(&mut ctx.rng, pose);
    }

    fn update(
        &mut self,
        ctx: &mut GameContext,
        character: &mut Character,
        dt: f32,
    ) -> BehaviorState {
        self.phase_timer += dt;
        self.z_timer += dt;
        match self.phase {
            Phase::Settling if self.phase_timer >= self.settle_duration => {
                self.phase = Phase::Napping;
                self.phase_timer = 0.0;
                self.pose_id = self.nap_pose;
                crate::save::save_if_needed(ctx);
            }
            Phase::Napping => {
                self.rest_pending += dt;
                let done = self.phase_timer >= self.nap_duration;
                if done || self.rest_pending >= crate::needs::REST_STEP_SECS {
                    let secs = core::mem::take(&mut self.rest_pending);
                    common::apply_rest(ctx, &crate::needs::NAP, secs);
                }
                if !done {
                    return BehaviorState::Running;
                }
                self.phase = Phase::Waking;
                self.phase_timer = 0.0;
                // The nap pose is kept on waking.
            }
            Phase::Waking if self.phase_timer >= self.wake_duration => {
                // Bedroom-location burst.
                if ctx.last_main_scene == SceneId::Bedroom {
                    character.play_bursts(&mut ctx.rng, 5);
                }
                return BehaviorState::Completed;
            }
            _ => {}
        }
        BehaviorState::Running
    }

    fn next(&self, ctx: &GameContext) -> Option<NextBehavior> {
        // Up, a yawn, then a stretch; or straight into the stretch.
        let mut rng = ctx.rng;
        if rand::rand_bool(&mut rng, crate::behaviors::yawning::WAKE_YAWN_CHANCE) {
            Some(NextBehavior::Yawning(YawnThen::Stretch))
        } else {
            Some(NextBehavior::Stretching)
        }
    }

    fn apply_completion_bonus(&self, ctx: &mut GameContext, progress: f32) {
        // Energy, focus, playfulness, and comfort were restored minute by
        // minute while asleep (`common::apply_rest`); fullness and
        // cleanliness drain through metabolism. This is the rest.
        common::log_rested(ctx);
        let mut bonus = common::Bonus::new(&[
            (StatId::Curiosity, 0.1),
            (StatId::Intelligence, -0.025),
            (StatId::Fitness, -0.1),
        ]);

        bonus.add_at(common::hungry_factor(ctx), &[
            (StatId::Focus, -2.0),
            (StatId::Serenity, -0.75),
        ]);
        bonus.add_at(common::fed_factor(ctx), &[
            (StatId::Focus, 1.5),
            (StatId::Serenity, 0.75),
            (StatId::Fulfillment, 0.25),
        ]);

        common::rested(ctx, progress, self.nap_duration);

        // Where it napped.
        if common::caught_in_weather(ctx) {
            bonus.add(StatId::Comfort, -7.0);
        }
        let wf = common::serenity_wellbeing_factor(ctx);
        if ctx.in_familiar_location {
            bonus.add(StatId::Serenity, 1.5 * wf);
        } else {
            bonus.add(StatId::Serenity, -1.0);
            bonus.scale(StatId::Comfort, 0.9);
        }
        if ctx.meteor_shower_happening() {
            bonus.add(StatId::Serenity, 1.5);
            bonus.add(StatId::Fulfillment, 0.75);
        }
        if ctx.in_cat_bed {
            bonus.add(StatId::Comfort, 5.0);
            bonus.add(StatId::Serenity, 1.5 * wf);
        }
        bonus.add_at(ctx.scene_plant_health as f32, &[
            (StatId::Serenity, 0.1),
            (StatId::Comfort, 0.1),
        ]);
        common::add_fav_weather(&mut bonus, ctx);

        bonus.scale_all(progress);
        ctx.apply_stat_changes(&bonus);
    }

    fn draw(
        &self,
        renderer: &mut Renderer,
        _ctx: &GameContext,
        char_screen: Point,
        mirror_h: bool,
    ) {
        #[cfg(not(feature = "desktop"))]
        use micromath::F32Ext;
        if self.phase != Phase::Napping {
            return;
        }
        let base_x = char_screen.x + if mirror_h { 18 } else { -18 };
        let base_y = char_screen.y - 28;
        let wave = (self.z_timer * 2.5).sin() * 2.0;
        renderer.draw_text(t!("z"), Point::new(base_x, base_y + wave as i32));
    }

    fn mark_almost_done(&mut self, ctx: &mut GameContext) {
        // Only meaningful while still napping; let settling/waking finish.
        if self.phase != Phase::Napping {
            return;
        }
        // Lighter sleep, so the stay-asleep ceiling is lower than for sleeping.
        let stay_chance = 0.05 + (ctx.serenity / 100.0) * 0.45;
        if rand::rand_f32(&mut ctx.rng) < stay_chance {
            // Cancel the wake greeting; the pet stays asleep.
            ctx.pending_wake_greeting = false;
            return;
        }
        self.rouse();
    }

    fn petted_awake(&mut self, ctx: &mut GameContext) {
        if self.phase != Phase::Napping {
            return;
        }
        // A gentle hand: less likely to wake it than the screen lighting up.
        let calm = (ctx.serenity / 100.0).clamp(0.0, 1.0);
        let wake_chance = 0.50 + (0.10 - 0.50) * calm;
        if rand::rand_bool(&mut ctx.rng, wake_chance) {
            self.rouse();
        }
    }
}
