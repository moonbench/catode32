use crate::{
    assets::character::PoseId,
    behavior::{Behavior, BehaviorId, BehaviorState},
    behaviors::{
        common,
        to_and_fro::{Gait, ToAndFro},
    },
    context::{GameContext, StatId},
    entities::character::Character,
};

const GAIT: Gait = Gait {
    pose: PoseId::WalkingSideNeutral,
    pause_secs: (1.0, 5.0),
    walk_secs: (20, 60),
    speed: (6, 9),
    first_turn_secs: (3.0, 20.0),
    turn_secs: (3.0, 20.0),
};

pub struct MeanderingBehavior {
    walk: ToAndFro,
}

impl MeanderingBehavior {
    pub fn new() -> Self {
        Self { walk: ToAndFro::new(&GAIT) }
    }

    pub fn can_trigger(ctx: &GameContext) -> bool {
        ctx.energy > 20.0
    }
}

impl Behavior for MeanderingBehavior {
    fn id(&self) -> BehaviorId {
        BehaviorId::Meandering
    }
    fn progress(&self) -> f32 {
        self.walk.progress()
    }
    fn pose(&self) -> PoseId {
        self.walk.pose()
    }

    fn enter(&mut self, ctx: &mut GameContext, _: &mut Character) {
        self.walk.enter(ctx);
    }

    fn update(&mut self, ctx: &mut GameContext, character: &mut Character, dt: f32) -> BehaviorState {
        self.walk.update(ctx, character, dt)
    }

    fn apply_completion_bonus(&self, ctx: &mut GameContext, progress: f32) {
        let mut bonus = common::Bonus::new(&[
            (StatId::Energy, -0.35),
            (StatId::Fullness, -0.25),
            (StatId::Playfulness, -0.15),
            (StatId::Comfort, -0.6),
            (StatId::Intelligence, -0.0015),
            (StatId::Fitness, 0.01),
        ]);

        bonus.add_at(ctx.scene_plant_health as f32, &[
            (StatId::Comfort, 0.1),
            (StatId::Serenity, 0.1),
        ]);
        bonus.scale_all(progress);
        ctx.apply_stat_changes(&bonus);
    }
}
