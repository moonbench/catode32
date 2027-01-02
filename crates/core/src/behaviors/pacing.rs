use crate::{
    assets::character::PoseId,
    behavior::{Behavior, BehaviorId, BehaviorState, NextBehavior},
    behaviors::{
        common,
        to_and_fro::{Gait, ToAndFro},
    },
    context::{GameContext, StatId},
    entities::character::Character,
    rand,
};

const GAIT: Gait = Gait {
    pose: PoseId::WalkingSideDetermined,
    pause_secs: (1.0, 3.0),
    walk_secs: (10, 45),
    speed: (15, 25),
    first_turn_secs: (2.0, 7.0),
    turn_secs: (3.0, 6.0),
};

pub struct PacingBehavior {
    walk: ToAndFro,
}

impl PacingBehavior {
    pub fn new() -> Self {
        Self { walk: ToAndFro::new(&GAIT) }
    }

    pub fn can_trigger(ctx: &GameContext) -> bool {
        ctx.comfort < 70.0 && ctx.serenity < 65.0
    }

    pub fn priority(ctx: &GameContext, rng: &mut u32) -> u32 {
        let worst = ctx.comfort.min(ctx.serenity);
        let mut base = rand::rand_range_f32(rng, 10.0, (100.0 - (100.0 - worst) * 0.8).max(10.0));
        if !ctx.in_familiar_location {
            base *= 0.8;
        }
        base.max(0.0) as u32
    }
}

impl Behavior for PacingBehavior {
    fn id(&self) -> BehaviorId {
        BehaviorId::Pacing
    }
    fn progress(&self) -> f32 {
        self.walk.progress()
    }
    fn pose(&self) -> PoseId {
        match self.walk.walking_for() {
            Some(t) => common::over_shoulder(self.walk.pose(), t),
            None => self.walk.pose(),
        }
    }

    fn enter(&mut self, ctx: &mut GameContext, _: &mut Character) {
        self.walk.enter(ctx);
    }

    fn update(&mut self, ctx: &mut GameContext, character: &mut Character, dt: f32) -> BehaviorState {
        self.walk.update(ctx, character, dt)
    }

    fn next(&self, ctx: &GameContext) -> Option<NextBehavior> {
        let mut rng = ctx.rng;
        // Vocalize if immature and social. Each branch uses an independent roll.
        let p_vocalize = (1.0 - ctx.maturity / 100.0) * (ctx.sociability / 100.0);
        if rand::rand_f32(&mut rng) < p_vocalize {
            return Some(NextBehavior::Vocalizing);
        }
        // Sulk if emotionally depleted (50/50 if both fulfillment and affection are low).
        if ctx.fulfillment < 40.0
            && ctx.affection < 40.0
            && rand::rand_f32(&mut rng) < 0.5
        {
            return Some(NextBehavior::Sulking);
        }
        // Act out if immature, devious, playful, and still has energy.
        if ctx.manners < 70.0
            && ctx.maturity < 40.0
            && ctx.playfulness > 60.0
            && ctx.energy > 50.0
            && rand::rand_f32(&mut rng) < 0.5
        {
            return Some(NextBehavior::Mischief);
        }
        // Retreat if scared, depleted, and out of coping resources.
        if ctx.courage < 60.0
            && ctx.affection < 60.0
            && ctx.energy < 60.0
            && rand::rand_f32(&mut rng) < 0.4
        {
            return Some(NextBehavior::Hiding);
        }
        None
    }

    fn apply_completion_bonus(&self, ctx: &mut GameContext, progress: f32) {
        let mut bonus = common::Bonus::new(&[
            (StatId::Cleanliness, -0.1),
            (StatId::Fulfillment, -0.035),
            (StatId::Affection, -0.02),
            (StatId::Comfort, -1.5),
            (StatId::Fitness, 0.01),
            (StatId::Loyalty, -0.01),
            (StatId::Manners, -0.005),
        ]);

        bonus.add_at(common::hungry_factor(ctx), &[
            (StatId::Loyalty, -0.04),
            (StatId::Fulfillment, -0.04),
            (StatId::Affection, -0.03),
            (StatId::Serenity, -0.5),
        ]);

        bonus.scale_all(progress);
        ctx.apply_stat_changes(&bonus);
    }
}
