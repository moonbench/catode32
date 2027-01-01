use embedded_graphics::prelude::Point;

use crate::{
    assets::character::PoseId,
    behavior::{Behavior, BehaviorId, BehaviorState, NextBehavior},
    behaviors::common,
    context::{GameContext, StatId},
    entities::character::Character,
    rand,
    render::Renderer,
    spirit::mind,
    ui::thought,
};

#[derive(Clone, Copy, PartialEq, Eq)]
enum Phase {
    Approaching,
    Sniffing,
    Reacting,
}

pub struct InvestigatingBehavior {
    /// Its eyes wandering over whatever it is.
    scan: common::Scan,
    phase: Phase,
    phase_timer: f32,
    approach_duration: f32,
    sniff_duration: f32,
    react_duration: f32,
    pose_id: PoseId,
    /// Thinking hard about it (really, see `spirit::mind`): the spinner
    /// instead of the question mark, ending in a `!` (`solved`) or a `?`
    /// while it reacts.
    spinning: bool,
    solved: bool,
    /// Seconds it sticks with the problem (its focus), and seconds spent so
    /// far. Giving up early, it sniffs on under a `?`.
    patience: f32,
    thought: f32,
    /// How it went, once it stops thinking.
    verdict: Option<bool>,
}

impl InvestigatingBehavior {
    pub fn new() -> Self {
        Self {
            scan: common::Scan::floor(),
            phase: Phase::Approaching,
            phase_timer: 0.0,
            approach_duration: 2.0,
            sniff_duration: 16.0,
            react_duration: 2.0,
            pose_id: PoseId::SittingSideLookingDown,
            spinning: false,
            solved: false,
            patience: 0.0,
            thought: 0.0,
            verdict: None,
        }
    }

    pub fn can_trigger(ctx: &GameContext) -> bool {
        ctx.curiosity >= 40.0
    }

    pub fn priority(ctx: &GameContext, rng: &mut u32) -> u32 {
        let hi = (100.0 - ctx.curiosity).max(10.0);
        let mut base = rand::rand_range_f32(rng, 10.0, hi);
        if !ctx.in_familiar_location {
            base *= 0.8;
        }
        base.max(0.0) as u32
    }
}

impl Behavior for InvestigatingBehavior {
    fn id(&self) -> BehaviorId {
        BehaviorId::Investigating
    }
    fn progress(&self) -> f32 {
        match self.phase {
            Phase::Approaching => 0.0,
            Phase::Sniffing => (self.phase_timer / self.sniff_duration).clamp(0.0, 1.0),
            Phase::Reacting => 1.0,
        }
    }
    fn pose(&self) -> PoseId {
        self.pose_id
    }

    fn enter(&mut self, ctx: &mut GameContext, _: &mut Character) {
        self.phase = Phase::Approaching;
        self.phase_timer = 0.0;
        self.approach_duration = rand::rand_range_f32(&mut ctx.rng, 1.0, 4.0);
        self.sniff_duration = rand::rand_range_f32(&mut ctx.rng, 13.0, 20.0);
        self.react_duration = rand::rand_range_f32(&mut ctx.rng, 1.0, 3.0);
        self.pose_id = common::vary_down(&mut ctx.rng, PoseId::SittingSideLookingDown);
        self.spinning = common::thinks_hard(ctx);
        self.solved = false;
        self.thought = 0.0;
        self.verdict = None;
        self.patience =
            common::attention_span(ctx) * (self.approach_duration + self.sniff_duration);
        if self.spinning {
            mind::begin(ctx);
        }
    }

    fn update(&mut self, ctx: &mut GameContext, character: &mut Character, dt: f32) -> BehaviorState {
        self.phase_timer += dt;
        if self.spinning && self.phase != Phase::Reacting && self.verdict.is_none() {
            mind::think(ctx, dt);
            self.thought += dt;
            if self.thought >= self.patience {
                self.verdict = Some(mind::settle(ctx));
            }
        }
        match self.phase {
            Phase::Approaching if self.phase_timer >= self.approach_duration => {
                self.phase = Phase::Sniffing;
                self.phase_timer = 0.0;
                self.pose_id = PoseId::LeaningForwardSideSniffing;
            }
            Phase::Sniffing if self.phase_timer >= self.sniff_duration => {
                self.phase = Phase::Reacting;
                self.phase_timer = 0.0;
                self.solved =
                    self.spinning && self.verdict.unwrap_or_else(|| mind::settle(ctx));
                if self.solved {
                    self.pose_id = PoseId::SittingSillySideHappy;
                    character.play_bursts(&mut ctx.rng, 5);
                } else {
                    self.pose_id = common::vary_down(&mut ctx.rng, PoseId::SittingSideLookingDown);
                }
            }
            Phase::Reacting if self.phase_timer >= self.react_duration => {
                return BehaviorState::Completed;
            }
            Phase::Sniffing => {
                self.pose_id = self.scan.update(&mut ctx.rng, PoseId::LeaningForwardSideSniffing, dt);
            }
            _ => {}
        }
        BehaviorState::Running
    }

    fn exit(&mut self, ctx: &mut GameContext, _completed: bool) {
        if self.spinning && self.verdict.is_none() {
            mind::abandon(ctx);
        }
    }

    fn next(&self, ctx: &GameContext) -> Option<NextBehavior> {
        let mut rng = ctx.rng;
        let r = rand::rand_f32(&mut rng);
        // Head of the history is whatever preceded this investigation.
        let after_sniff = ctx.recent_behaviors.first() == Some(&BehaviorId::Sniffing);
        if r < 0.3 {
            Some(NextBehavior::Observing)
        } else if r < 0.55 && !after_sniff {
            Some(NextBehavior::Sniffing)
        } else {
            None
        }
    }

    fn apply_completion_bonus(&self, ctx: &mut GameContext, progress: f32) {
        let bonus = [
            (StatId::Focus, -0.25 * progress),
            (StatId::Comfort, -0.2 * progress),
            (StatId::Playfulness, -0.25 * progress),
            (StatId::Serenity, -0.02 * progress),
            (StatId::Curiosity, -0.05 * progress),
            (StatId::Maturity, 0.025 * progress),
            (StatId::Fulfillment, 0.05 * progress),
        ];
        ctx.apply_stat_changes(&bonus);
    }

    fn draw(
        &self,
        renderer: &mut Renderer,
        _ctx: &GameContext,
        char_screen: Point,
        mirror_h: bool,
    ) {
        match (self.phase, self.spinning) {
            (Phase::Reacting, false) => {}
            (Phase::Reacting, true) if self.solved => {
                thought::draw_exclaim(renderer, char_screen, mirror_h, self.phase_timer)
            }
            (Phase::Reacting, true) => thought::draw_question(renderer, char_screen, mirror_h),
            // Gave up before the end: sniffing on, stumped.
            (_, true) if self.verdict == Some(false) => {
                thought::draw_question(renderer, char_screen, mirror_h)
            }
            (Phase::Approaching, true) => {
                thought::draw_spinner(renderer, char_screen, mirror_h, self.phase_timer)
            }
            // Keeps turning on from where approaching left it.
            (Phase::Sniffing, true) => thought::draw_spinner(
                renderer,
                char_screen,
                mirror_h,
                self.approach_duration + self.phase_timer,
            ),
            (_, false) => thought::draw_question(renderer, char_screen, mirror_h),
        }
    }
}
