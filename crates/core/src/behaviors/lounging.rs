use crate::{
    assets::character::PoseId,
    behavior::{Behavior, BehaviorId, BehaviorState, NextBehavior},
    behaviors::{common, looking_up},
    context::{GameContext, StatId},
    entities::character::Character,
    rand,
    scene::SceneId,
};

const NEUTRAL_LOUNGE: &[PoseId] = &[
    PoseId::LayingSideNeutral,
    PoseId::LayingSideNeutral2,
    PoseId::LayingSideOut,
    PoseId::LayingSideOut2,
];

/// A happy cat (`idle::mood`: all four happy gates met, or a bright inner
/// mood): the neutral lies, plus aloof and happy ones.
const HAPPY_LOUNGE: &[PoseId] = &[
    PoseId::LayingSideNeutral,
    PoseId::LayingSideNeutral2,
    PoseId::LayingSideOut,
    PoseId::LayingSideOut2,
    PoseId::LayingSideAloof,
    PoseId::LayingSideHappy,
];

/// An upset cat (`idle::mood`) lies down cross: the neutral lies, plus
/// irked, annoyed and angry ones.
const UPSET_LOUNGE: &[PoseId] = &[
    PoseId::LayingSideNeutral,
    PoseId::LayingSideNeutral2,
    PoseId::LayingSideOut,
    PoseId::LayingSideOut2,
    PoseId::LayingSideIrked,
    PoseId::LayingSideAnnoyed,
    PoseId::LayingSideAngry,
];

/// Lying down wet from the rain (`ctx.wetness`), and soaked through.
const WET_LOUNGE: &[PoseId] = &[PoseId::LayingSideIrked, PoseId::LayingSideAnnoyed];
const SOAKED_LOUNGE: &[PoseId] = &[PoseId::LayingSideAnnoyed, PoseId::LayingSideAngry];

#[derive(Clone, Copy, PartialEq, Eq)]
enum Phase {
    Settling,
    Lounging,
    Rousing,
}

pub struct LoungingBehavior {
    phase: Phase,
    phase_timer: f32,
    settle_duration: f32,
    lounge_duration: f32,
    rouse_duration: f32,
    pose_id: PoseId,
    lounge_pose: PoseId,
    /// Whether it was wet when it picked `lounge_pose`.
    wet: bool,
    /// Something's up there, so it stays lying there to look up at it.
    looking_up: bool,
    glances: common::Glances,
}

impl LoungingBehavior {
    pub fn new() -> Self {
        Self {
            phase: Phase::Settling,
            phase_timer: 0.0,
            settle_duration: 6.0,
            lounge_duration: 60.0,
            rouse_duration: 3.0,
            pose_id: PoseId::KneadingSideNeutral,
            lounge_pose: PoseId::LayingSideNeutral,
            wet: false,
            looking_up: false,
            glances: common::Glances::default(),
        }
    }

    pub fn can_trigger(ctx: &GameContext) -> bool {
        ctx.focus > 30.0 && ctx.serenity > 30.0
    }

    fn pick_lounge_pose(&mut self, ctx: &mut GameContext) {
        self.wet = ctx.wetness.is_wet();
        let pool = match crate::behaviors::idle::mood(ctx) {
            _ if ctx.wetness.is_soaked() => SOAKED_LOUNGE,
            _ if self.wet => WET_LOUNGE,
            crate::behaviors::idle::Mood::Happy => HAPPY_LOUNGE,
            crate::behaviors::idle::Mood::Upset => UPSET_LOUNGE,
            crate::behaviors::idle::Mood::Neutral => NEUTRAL_LOUNGE,
        };
        self.lounge_pose = common::pick_pose(&mut ctx.rng, pool);
        self.lounge_pose = common::maybe_other_eyes(ctx, self.lounge_pose);
    }

    pub fn priority(ctx: &GameContext, rng: &mut u32) -> u32 {
        let lo = ctx.serenity * 0.5;
        let hi = (ctx.serenity * 1.5).min(90.0);
        let mut base = 100.0 - rand::rand_range_f32(rng, lo, hi);
        if ctx.in_familiar_location {
            base *= 0.8;
        }
        base.max(5.0) as u32
    }
}

impl Behavior for LoungingBehavior {
    fn id(&self) -> BehaviorId {
        BehaviorId::Lounging
    }
    fn progress(&self) -> f32 {
        match self.phase {
            Phase::Settling => 0.0,
            Phase::Lounging => (self.phase_timer / self.lounge_duration).clamp(0.0, 1.0),
            Phase::Rousing => 1.0,
        }
    }
    fn pose(&self) -> PoseId {
        self.pose_id
    }

    fn enter(&mut self, ctx: &mut GameContext, _: &mut Character) {
        self.phase = Phase::Settling;
        self.phase_timer = 0.0;
        self.settle_duration = rand::rand_range_f32(&mut ctx.rng, 4.0, 10.0);
        self.lounge_duration = rand::rand_range_f32(&mut ctx.rng, 30.0, 120.0);
        self.rouse_duration = rand::rand_range_f32(&mut ctx.rng, 1.0, 5.0);
        self.pick_lounge_pose(ctx);
        self.pose_id = PoseId::KneadingSideNeutral;
        self.looking_up = false;
        self.glances.stop();
    }

    fn update(&mut self, ctx: &mut GameContext, _: &mut Character, dt: f32) -> BehaviorState {
        self.phase_timer += dt;
        match self.phase {
            Phase::Settling if self.phase_timer >= self.settle_duration => {
                self.phase = Phase::Lounging;
                self.phase_timer = 0.0;
                self.pose_id = self.lounge_pose;
            }
            Phase::Lounging
                if self.phase_timer >= self.lounge_duration && self.glances.settled() =>
            {
                if looking_up::maybe_look_up(ctx).is_some() {
                    self.looking_up = true;
                    return BehaviorState::Completed;
                }
                self.phase = Phase::Rousing;
                self.phase_timer = 0.0;
                self.pose_id = PoseId::LeaningForwardSideStretch;
            }
            Phase::Lounging => {
                // Dried off, it has nothing to look cross about (and the
                // reverse).
                if self.wet != ctx.wetness.is_wet() && self.glances.settled() {
                    self.pick_lounge_pose(ctx);
                    self.glances.stop();
                }
                self.pose_id = self.glances.update(&mut ctx.rng, self.lounge_pose, dt);
            }
            Phase::Rousing if self.phase_timer >= self.rouse_duration => {
                return BehaviorState::Completed;
            }
            _ => {}
        }
        BehaviorState::Running
    }

    fn next(&self, ctx: &GameContext) -> Option<NextBehavior> {
        if self.looking_up {
            return Some(NextBehavior::LookingUp);
        }
        let mut rng = ctx.rng;
        // Low serenity -> more likely to knead. 0% at serenity=100, 35% at serenity=0.
        let kneading_p = (100.0 - ctx.serenity) * 0.35;
        if rand::rand_f32(&mut rng) * 100.0 < kneading_p {
            return Some(NextBehavior::Kneading);
        }
        // Low energy -> more likely to nap. 0% at energy=100, 45% at energy=0.
        let napping_p = (100.0 - ctx.energy) * 0.45;
        if rand::rand_f32(&mut rng) * 100.0 < napping_p {
            return Some(NextBehavior::Napping);
        }
        None
    }

    fn apply_completion_bonus(&self, ctx: &mut GameContext, progress: f32) {
        let mut bonus = common::Bonus::new(&[
            (StatId::Energy, -0.2),
            (StatId::Comfort, 1.0),
            (StatId::Focus, -0.05),
            (StatId::Playfulness, -0.05),
            (StatId::Fulfillment, -0.02),
            (StatId::Sociability, -0.02),
            (StatId::Intelligence, -0.005),
            (StatId::Maturity, 0.02),
            (StatId::Fitness, -0.015),
        ]);

        let hf = common::hungry_factor(ctx);
        if hf > 0.0 {
            bonus.scale(StatId::Comfort, 1.0 - 0.5 * hf);
        }
        bonus.add_at(common::fed_factor(ctx), &[
            (StatId::Comfort, 0.8),
            (StatId::Fulfillment, 0.25),
            (StatId::Loyalty, 0.03),
        ]);

        // Where it lounged.
        let scene = ctx.last_main_scene;
        if matches!(scene, SceneId::Inside | SceneId::Outside | SceneId::Treehouse) {
            bonus.scale(StatId::Comfort, 1.3);
        }
        if common::caught_in_weather(ctx) {
            bonus.add(StatId::Comfort, -6.0);
        }
        let wf = common::serenity_wellbeing_factor(ctx);
        if ctx.in_familiar_location {
            bonus.add(StatId::Serenity, 1.5 * wf);
            bonus.scale(StatId::Comfort, 1.15);
        } else {
            bonus.add(StatId::Serenity, -1.0);
            bonus.scale(StatId::Comfort, 0.9);
        }
        if Some(scene) == ctx.fav_location {
            bonus.scale(StatId::Comfort, 1.2);
            bonus.scale(StatId::Serenity, 1.2);
        } else if Some(scene) == ctx.least_fav_location {
            bonus.scale(StatId::Comfort, 0.85);
            bonus.scale(StatId::Serenity, 0.85);
        }
        if ctx.meteor_shower_happening() {
            bonus.add(StatId::Serenity, 2.0);
            bonus.add(StatId::Fulfillment, 1.5);
            bonus.add(StatId::Comfort, 3.0);
            bonus.add(StatId::Maturity, 0.5);
        }
        if ctx.in_cat_bed {
            bonus.add(StatId::Comfort, 5.0);
            bonus.add(StatId::Serenity, 2.0 * wf);
        }
        bonus.add_at(ctx.scene_plant_health as f32, &[
            (StatId::Serenity, 0.2),
            (StatId::Comfort, 0.15),
            (StatId::Fulfillment, 0.05),
        ]);
        common::add_fav_weather(&mut bonus, ctx);

        bonus.scale_all(progress);
        ctx.apply_stat_changes(&bonus);
    }
}
