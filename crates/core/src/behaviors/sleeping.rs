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
    time_system::Weather,
    ui::bubble::{self, BubbleIcon},
};

/// How long a dream's thought bubble shows, in seconds.
const DREAM_SECS: f32 = 6.0;

const SLEEP_POSES: &[PoseId] = &[
    PoseId::SleepingSideSploot,
    PoseId::SleepingSideModest,
    PoseId::SleepingSideCrossed,
];

#[derive(Clone, Copy, PartialEq, Eq)]
enum Phase {
    Considering,
    Settling,
    Sleeping,
    Waking,
}

pub struct SleepingBehavior {
    phase: Phase,
    phase_timer: f32,
    considering_duration: f32,
    settle_duration: f32,
    sleep_duration: f32,
    wake_duration: f32,
    pose_id: PoseId,
    sleep_pose: PoseId,
    z_timer: f32,
    /// Seconds asleep not yet credited (see `common::apply_rest`).
    rest_pending: f32,
    /// What it dreams of this sleep, if anything (`spirit::moments`),
    /// when, and how far into showing it.
    dream: Option<BubbleIcon>,
    dream_at: f32,
    dream_t: Option<f32>,
}

impl SleepingBehavior {
    pub fn new() -> Self {
        Self {
            phase: Phase::Considering,
            phase_timer: 0.0,
            considering_duration: 2.0,
            settle_duration: 5.0,
            sleep_duration: 240.0,
            wake_duration: 5.0,
            pose_id: PoseId::SittingSideLookingDown,
            sleep_pose: PoseId::SleepingSideModest,
            z_timer: 0.0,
            rest_pending: 0.0,
            dream: None,
            dream_at: 0.0,
            dream_t: None,
        }
    }

    /// Wake in about 3 seconds, unless it was about to anyway.
    fn rouse(&mut self) {
        self.sleep_duration = self.sleep_duration.min(self.phase_timer + 3.0);
    }

    pub fn can_trigger(ctx: &GameContext) -> bool {
        if ctx.sickness >= 8.0 {
            return true;
        }
        let threshold = if ctx.sickness >= 5.0 {
            95.0
        } else if ctx.sickness >= 2.0 {
            75.0
        } else {
            let mut t = if ctx.time_hours >= 21 || ctx.time_hours < 6 {
                70.0
            } else {
                40.0
            };
            if ctx.last_main_scene == SceneId::Bedroom {
                t += 20.0;
            }
            t
        };
        ctx.energy < threshold
    }

    pub fn priority(ctx: &GameContext, rng: &mut u32) -> u32 {
        let lo = ctx.energy * 0.25;
        let hi = (ctx.energy * 2.0).max(lo);
        let mut base = rand::rand_range_f32(rng, lo, hi);
        if ctx.time_hours >= 19 || ctx.time_hours < 6 {
            base *= 0.4;
        }
        if ctx.last_main_scene == SceneId::Bedroom {
            base *= 0.55;
        }
        base.max(0.0) as u32
    }
}

impl Behavior for SleepingBehavior {
    fn id(&self) -> BehaviorId {
        BehaviorId::Sleeping
    }

    fn progress(&self) -> f32 {
        match self.phase {
            Phase::Considering | Phase::Settling => 0.0,
            Phase::Sleeping => (self.phase_timer / self.sleep_duration).clamp(0.0, 1.0),
            Phase::Waking => 1.0,
        }
    }

    fn pose(&self) -> PoseId {
        self.pose_id
    }

    fn enter(&mut self, ctx: &mut GameContext, _character: &mut Character) {
        self.phase = Phase::Considering;
        self.phase_timer = 0.0;
        self.considering_duration = rand::rand_range_f32(&mut ctx.rng, 1.0, 4.0);
        self.settle_duration = rand::rand_range_f32(&mut ctx.rng, 1.0, 10.0);
        let (lo, hi) = crate::needs::SLEEP.secs;
        self.sleep_duration = rand::rand_range_u32(&mut ctx.rng, lo, hi) as f32;
        self.rest_pending = 0.0;
        self.wake_duration = rand::rand_range_f32(&mut ctx.rng, 1.0, 10.0);
        self.sleep_pose = common::pick_sleep_pose(ctx, SLEEP_POSES);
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
            Phase::Considering if self.phase_timer >= self.considering_duration => {
                self.phase = Phase::Settling;
                self.phase_timer = 0.0;
                self.pose_id = common::vary_down(&mut ctx.rng, PoseId::LeaningForwardSideNeutral);
            }
            Phase::Settling if self.phase_timer >= self.settle_duration => {
                self.phase = Phase::Sleeping;
                self.phase_timer = 0.0;
                self.pose_id = self.sleep_pose;
                self.dream = crate::spirit::moments::dream(ctx);
                self.dream_at = self.sleep_duration * rand::rand_range_f32(&mut ctx.rng, 0.2, 0.6);
                self.dream_t = None;
            }
            Phase::Sleeping => {
                if let Some(t) = self.dream_t.as_mut() {
                    *t += dt;
                } else if self.dream.is_some() && self.phase_timer >= self.dream_at {
                    self.dream_t = Some(0.0);
                }
                self.rest_pending += dt;
                let done = self.phase_timer >= self.sleep_duration;
                if done || self.rest_pending >= crate::needs::REST_STEP_SECS {
                    let secs = core::mem::take(&mut self.rest_pending);
                    common::apply_rest(ctx, &crate::needs::SLEEP, secs);
                }
                if !done {
                    return BehaviorState::Running;
                }
                self.phase = Phase::Waking;
                self.phase_timer = 0.0;
                // Python does NOT change pose on wake; the sleep pose is kept.
            }
            Phase::Waking if self.phase_timer >= self.wake_duration => {
                // Opportunistic save at the wake transition.
                crate::save::save_if_needed(ctx);
                // Bedroom-location burst (Python apply_location_bonus).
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
        let mut bonus: heapless::Vec<(StatId, f32), 14> = heapless::Vec::new();
        common::bonus_add(&mut bonus, StatId::Curiosity, 0.2);
        common::bonus_add(&mut bonus, StatId::Intelligence, -0.05);
        common::bonus_add(&mut bonus, StatId::Fitness, -0.2);

        let hf = common::hungry_factor(ctx);
        if hf > 0.0 {
            common::bonus_add(&mut bonus, StatId::Focus, -4.0 * hf);
            common::bonus_add(&mut bonus, StatId::Serenity, -1.5 * hf);
            common::bonus_add(&mut bonus, StatId::Fulfillment, -0.5 * hf);
        }
        let ff = common::fed_factor(ctx);
        if ff > 0.0 {
            common::bonus_add(&mut bonus, StatId::Focus, 3.0 * ff);
            common::bonus_add(&mut bonus, StatId::Serenity, 1.5 * ff);
            common::bonus_add(&mut bonus, StatId::Fulfillment, 0.5 * ff);
            common::bonus_add(&mut bonus, StatId::Loyalty, 0.15 * ff);
        }

        // Medicine only works on a full rest; an interrupted one keeps it
        // pending. Plain healing is per minute asleep (`needs::rest_healing`).
        let use_medicine = ctx.medicine_pending && progress >= 1.0;
        if use_medicine {
            ctx.medicine_pending = false;
        }
        // A full rest is when worn accessories may wear (once a day).
        if progress >= 1.0 {
            ctx.wear_accessory_after_rest();
        }
        if ctx.sickness > 0.0 {
            let minutes = progress * self.sleep_duration / 60.0;
            let recovery = crate::needs::rest_healing(minutes, ctx.fullness, use_medicine);
            let was = ctx.sickness;
            ctx.sickness = (was - recovery).max(0.0);
            crate::needs::log_sickness(was, ctx.sickness);
        }

        // apply_location_bonus
        let scene = ctx.last_main_scene;
        if matches!(scene, SceneId::Outside | SceneId::Treehouse)
            && matches!(ctx.weather, Weather::Rain | Weather::Storm | Weather::Snow)
        {
            common::bonus_add(&mut bonus, StatId::Comfort, -10.0);
        }
        let wf = common::serenity_wellbeing_factor(ctx);
        if ctx.in_familiar_location {
            common::bonus_add(&mut bonus, StatId::Serenity, 2.25 * wf);
        } else {
            common::bonus_add(&mut bonus, StatId::Serenity, -2.0);
            common::bonus_scale(&mut bonus, StatId::Comfort, 0.85);
        }
        // A meteor shower or an eclipse: the sky putting on a show.
        if ctx.meteor_shower_happening() || ctx.eclipse_happening() {
            common::bonus_add(&mut bonus, StatId::Serenity, 3.0);
            common::bonus_add(&mut bonus, StatId::Fulfillment, 1.5);
        }
        if ctx.in_cat_bed {
            common::bonus_add(&mut bonus, StatId::Comfort, 5.0);
            common::bonus_add(&mut bonus, StatId::Serenity, 1.5 * wf);
        }
        let ph = ctx.scene_plant_health as f32;
        if ph != 0.0 {
            common::bonus_add(&mut bonus, StatId::Serenity, ph * 0.15);
            common::bonus_add(&mut bonus, StatId::Comfort, ph * 0.1);
        }
        let (fc, fs) = common::fav_weather_bonus(ctx);
        if fc != 0.0 {
            common::bonus_add(&mut bonus, StatId::Comfort, fc);
        }
        if fs != 0.0 {
            common::bonus_add(&mut bonus, StatId::Serenity, fs);
        }

        for entry in bonus.iter_mut() {
            entry.1 *= progress;
        }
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
        if self.phase != Phase::Sleeping {
            return;
        }
        // Dreaming: the thought, not the z's.
        if let (Some(icon), Some(t)) = (self.dream, self.dream_t) {
            if t < DREAM_SECS {
                bubble::draw_thought(renderer, icon, char_screen.x, char_screen.y, t / DREAM_SECS, mirror_h);
                return;
            }
        }
        let base_x = char_screen.x + if mirror_h { 20 } else { -20 };
        let base_y = char_screen.y - 35;
        const WAVE_SPEED: f32 = 3.0;
        const WAVE_AMP: f32 = 3.0;
        const SPACING_X: i32 = 8;
        const SPACING_Y: i32 = -2;
        for i in 0..4 {
            let phase_offset = i as f32 * 0.8;
            let wave = (self.z_timer * WAVE_SPEED - phase_offset).sin() * WAVE_AMP;
            let x = base_x + i * SPACING_X;
            let y = base_y + i * SPACING_Y + wave as i32;
            renderer.draw_text(t!("z"), Point::new(x, y));
        }
    }

    fn mark_almost_done(&mut self, ctx: &mut GameContext) {
        // Only meaningful while still sleeping; let considering/settling/waking finish.
        if self.phase != Phase::Sleeping {
            return;
        }
        // More serene cats sleep more deeply and are less likely to stir.
        let stay_chance = 0.1 + (ctx.serenity / 100.0) * 0.7;
        if rand::rand_f32(&mut ctx.rng) < stay_chance {
            ctx.pending_wake_greeting = false;
            return;
        }
        self.rouse();
    }

    fn petted_awake(&mut self, ctx: &mut GameContext) {
        if self.phase != Phase::Sleeping {
            return;
        }
        // A gentle hand: less likely to wake it than the screen lighting up.
        let calm = (ctx.serenity / 100.0).clamp(0.0, 1.0);
        let wake_chance = 0.40 + (0.05 - 0.40) * calm;
        if rand::rand_bool(&mut ctx.rng, wake_chance) {
            self.rouse();
        }
    }
}
