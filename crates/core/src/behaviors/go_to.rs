use crate::{
    assets::character::PoseId,
    behavior::{Behavior, BehaviorId, BehaviorState, GoToParams, NextBehavior},
    behaviors::common,
    context::GameContext,
    entities::character::Character,
};

pub struct GoToBehavior {
    params: GoToParams,
    pose_id: PoseId,
    walker_accum: f32,
}

impl GoToBehavior {
    pub fn new(params: GoToParams) -> Self {
        Self {
            params,
            pose_id: PoseId::WalkingSideNeutral,
            walker_accum: 0.0,
        }
    }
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

    fn enter(&mut self, _ctx: &mut GameContext, character: &mut Character) {
        self.pose_id = PoseId::WalkingSideNeutral;
        character.mirror_h = self.params.target_x > character.pos.x;
    }

    fn update(
        &mut self,
        ctx: &mut GameContext,
        character: &mut Character,
        dt: f32,
    ) -> BehaviorState {
        common::step_walker_to(
            character,
            ctx,
            self.params.target_x,
            self.params.speed,
            dt,
            &mut self.walker_accum,
        );
        if common::distance_to(character, self.params.target_x) <= 1 {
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
}
