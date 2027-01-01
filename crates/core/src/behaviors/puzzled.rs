//! Puzzled: the cat sits down, tilts its head at something (a `?`), then
//! thinks hard about it (the spinner, see `ui::thought`). The problem is
//! real (`spirit::mind`): the moment it's worked out, a happy `!` and
//! sparkles; if time runs out first, it gives up stumped (a `?`). Cleverer
//! cats come to it a little more often and think better; focused ones
//! stick with it longer. A scattered cat doesn't sit down to ponder at all.

use embedded_graphics::prelude::Point;

use crate::{
    assets::character::PoseId,
    behavior::{Behavior, BehaviorId, BehaviorState},
    behaviors::common,
    context::{GameContext, StatId},
    entities::character::Character,
    rand,
    render::Renderer,
    spirit::mind::{self, Outcome},
    ui::thought,
};

/// Least time on the spinner before an answer shows, so even a quick
/// one reads as thought.
const MIN_THINK_SECS: f32 = 2.0;
/// Too scattered below this to sit down and ponder.
const MIN_FOCUS: f32 = 20.0;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Phase {
    /// Head tilted at it, a question mark.
    Tilt,
    /// Thinking hard, the spinner.
    Thinking,
    /// Got it, or not.
    Reveal,
}

pub struct PuzzledBehavior {
    phase: Phase,
    phase_timer: f32,
    tilt_duration: f32,
    think_duration: f32,
    reveal_duration: f32,
    solved: bool,
    pose_id: PoseId,
}

impl PuzzledBehavior {
    pub fn new() -> Self {
        Self {
            phase: Phase::Tilt,
            phase_timer: 0.0,
            tilt_duration: 1.5,
            think_duration: 7.0,
            reveal_duration: 2.5,
            solved: false,
            pose_id: PoseId::SittingSillySideNeutral,
        }
    }

    pub fn can_trigger(ctx: &GameContext) -> bool {
        ctx.curiosity >= 35.0 && ctx.focus >= MIN_FOCUS
    }

    /// Like investigating, curiosity-driven, but a little rarer; a clever
    /// cat ponders more.
    pub fn priority(ctx: &GameContext, rng: &mut u32) -> u32 {
        let hi = (115.0 - 0.7 * ctx.curiosity - 0.3 * ctx.intelligence).max(20.0);
        rand::rand_range_f32(rng, 20.0, hi).max(0.0) as u32
    }
}

impl Behavior for PuzzledBehavior {
    fn id(&self) -> BehaviorId {
        BehaviorId::Puzzled
    }
    fn progress(&self) -> f32 {
        match self.phase {
            Phase::Tilt => 0.0,
            Phase::Thinking => (self.phase_timer / self.think_duration).clamp(0.0, 1.0),
            Phase::Reveal => 1.0,
        }
    }
    fn pose(&self) -> PoseId {
        self.pose_id
    }

    fn enter(&mut self, ctx: &mut GameContext, _: &mut Character) {
        self.phase = Phase::Tilt;
        self.phase_timer = 0.0;
        self.tilt_duration = rand::rand_range_f32(&mut ctx.rng, 1.0, 2.0);
        self.think_duration = common::puzzle_patience(ctx);
        self.reveal_duration = rand::rand_range_f32(&mut ctx.rng, 2.0, 3.0);
        self.solved = false;
        self.pose_id = PoseId::SittingSillySideNeutral;
        mind::begin(ctx);
    }

    fn update(&mut self, ctx: &mut GameContext, character: &mut Character, dt: f32) -> BehaviorState {
        self.phase_timer += dt;
        match self.phase {
            Phase::Tilt if self.phase_timer >= self.tilt_duration => {
                self.phase = Phase::Thinking;
                self.phase_timer = 0.0;
            }
            Phase::Thinking => {
                let answered = mind::think(ctx, dt) != Outcome::Thinking;
                if self.phase_timer >= self.think_duration
                    || (answered && self.phase_timer >= MIN_THINK_SECS)
                {
                    self.phase = Phase::Reveal;
                    self.phase_timer = 0.0;
                    self.solved = mind::settle(ctx);
                    if self.solved {
                        self.pose_id = PoseId::SittingSillySideHappy;
                        character.play_bursts(&mut ctx.rng, 5);
                    } else {
                        self.pose_id = PoseId::SittingSillySideAloof;
                    }
                }
            }
            Phase::Reveal if self.phase_timer >= self.reveal_duration => {
                return BehaviorState::Completed;
            }
            _ => {}
        }
        BehaviorState::Running
    }

    fn exit(&mut self, ctx: &mut GameContext, _completed: bool) {
        if self.phase != Phase::Reveal {
            mind::abandon(ctx);
        }
    }

    fn apply_completion_bonus(&self, ctx: &mut GameContext, progress: f32) {
        let mut bonus: heapless::Vec<(StatId, f32), 4> = heapless::Vec::new();
        common::bonus_add(&mut bonus, StatId::Focus, -0.2);
        common::bonus_add(&mut bonus, StatId::Curiosity, -0.1);
        common::bonus_add(&mut bonus, StatId::Intelligence, 0.05);
        if self.solved {
            common::bonus_add(&mut bonus, StatId::Fulfillment, 0.05);
        }
        for e in bonus.iter_mut() {
            e.1 *= progress;
        }
        ctx.apply_stat_changes(&bonus);
    }

    fn draw(&self, renderer: &mut Renderer, _ctx: &GameContext, char_screen: Point, mirror_h: bool) {
        match self.phase {
            Phase::Tilt => thought::draw_question(renderer, char_screen, mirror_h),
            Phase::Thinking => {
                thought::draw_spinner(renderer, char_screen, mirror_h, self.phase_timer)
            }
            Phase::Reveal if self.solved => {
                thought::draw_exclaim(renderer, char_screen, mirror_h, self.phase_timer)
            }
            Phase::Reveal => thought::draw_question(renderer, char_screen, mirror_h),
        }
    }
}
