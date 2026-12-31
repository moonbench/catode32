//! Training: a short game played with the cat, one per kind.
//!
//! - Fitness: a reaction bar (press A while the arrow is over the zone).
//! - Intelligence: Simon (repeat the squares with the d-pad).
//! - Behavior: a gate (up/down moves the gap in a wall to let a wave of
//!   dots through).
//! - Sociability: balance (left/right keeps an arrow on a slippery arch).
//!
//! No text: each game reads from its shapes alone. They're drawn over the
//! top of the room while the cat reacts below. The stat gains follow the
//! score, hits over rounds played. The costs (energy, focus, playfulness)
//! follow how much of the session was played, whatever the score. A cat
//! that isn't up to it still refuses before the game starts.

mod balance;
mod gate;
mod reaction;
mod simon;

use embedded_graphics::prelude::{Point, Size};

use crate::{
    assets::character::PoseId,
    behavior::{partial_reward_scale, Behavior, BehaviorId, BehaviorState, NextBehavior, TrainingKind},
    behaviors::common,
    context::{GameContext, InputSnapshot, StatId},
    entities::character::Character,
    rand,
    render::Renderer,
};

const REJECTION_DURATION: f32 = 5.0;

const REJECTION_POSES: &[PoseId] = &[
    PoseId::StandingSideNeutralLookingDown,
    PoseId::SittingSideLookingDown,
    PoseId::LayingSideNeutral2,
    PoseId::LayingSideBored,
    PoseId::SittingSillySideNeutral,
    PoseId::StandingSideAnnoyed,
    PoseId::SittingSideIrked,
    PoseId::LayingSideIrked,
    PoseId::LayingSideAnnoyed,
    PoseId::LayingSideContent,
    PoseId::SittingLickingSideLickingLeg,
];

/// The game is on screen and the cat is ready before the first round.
const WARMUP_SECS: f32 = 1.5;
/// How long a round's result shows (the cat's reaction, the game frozen)
/// before the next round.
const FEEDBACK_SECS: f32 = 0.7;

fn rejection_chance(ctx: &GameContext) -> f32 {
    // Rejection thresholds: energy 30, focus 30, courage 25, sociability 25.
    let mut complement: f32 = 1.0;
    let checks = [
        (ctx.energy, 30.0_f32),
        (ctx.focus, 30.0),
        (ctx.courage, 25.0),
        (ctx.sociability, 25.0),
    ];
    for (val, threshold) in checks {
        if val < threshold {
            let deficit = (threshold - val) / threshold;
            complement *= 1.0 - deficit;
        }
    }
    1.0 - complement
}

/// How a round went.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Outcome {
    Hit,
    Miss,
}

/// A d-pad direction. The order is the Simon square order.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Dir {
    Up,
    Left,
    Right,
    Down,
}

impl Dir {
    const ALL: [Dir; 4] = [Dir::Up, Dir::Left, Dir::Right, Dir::Down];
}

/// The buttons as the games see them this frame.
#[derive(Clone, Copy, Default)]
struct Keys {
    a_pressed: bool,
    dir_pressed: Option<Dir>,
    up: bool,
    down: bool,
    left: bool,
    right: bool,
}

impl Keys {
    fn from_input(input: &InputSnapshot) -> Self {
        let dir_pressed = if input.up_just_pressed {
            Some(Dir::Up)
        } else if input.left_just_pressed {
            Some(Dir::Left)
        } else if input.right_just_pressed {
            Some(Dir::Right)
        } else if input.down_just_pressed {
            Some(Dir::Down)
        } else {
            None
        };
        Self {
            a_pressed: input.a_just_pressed,
            dir_pressed,
            up: input.up,
            down: input.down,
            left: input.left,
            right: input.right,
        }
    }
}

enum Game {
    Reaction(reaction::Reaction),
    Simon(simon::Simon),
    Gate(gate::Gate),
    Balance(balance::Balance),
}

impl Game {
    fn new(kind: TrainingKind) -> Self {
        match kind {
            TrainingKind::Fitness => Game::Reaction(reaction::Reaction::new()),
            TrainingKind::Intelligence => Game::Simon(simon::Simon::new()),
            TrainingKind::Behavior => Game::Gate(gate::Gate::new()),
            TrainingKind::Sociability => Game::Balance(balance::Balance::new()),
        }
    }

    fn rounds(&self) -> u8 {
        match self {
            Game::Reaction(_) => reaction::ROUNDS,
            Game::Simon(_) => simon::ROUNDS,
            Game::Gate(_) => gate::ROUNDS,
            Game::Balance(_) => balance::ROUNDS,
        }
    }

    #[cfg(feature = "desktop")]
    fn sim_round_secs(&self) -> f32 {
        match self {
            Game::Reaction(_) => reaction::SIM_ROUND_SECS,
            Game::Simon(_) => simon::SIM_ROUND_SECS,
            Game::Gate(_) => gate::SIM_ROUND_SECS,
            Game::Balance(_) => balance::SIM_ROUND_SECS,
        }
    }

    fn start_round(&mut self, round: u8, rng: &mut u32) {
        match self {
            Game::Reaction(g) => g.start_round(rng),
            Game::Simon(g) => g.start_round(round, rng),
            Game::Gate(g) => g.start_round(round, rng),
            Game::Balance(g) => g.start_round(round, rng),
        }
    }

    fn update(&mut self, keys: Keys, dt: f32, rng: &mut u32) -> Option<Outcome> {
        match self {
            Game::Reaction(g) => g.update(keys, dt),
            Game::Simon(g) => g.update(keys, dt),
            Game::Gate(g) => g.update(keys, dt, rng),
            Game::Balance(g) => g.update(keys, dt),
        }
    }

    fn draw(&self, renderer: &mut Renderer) {
        match self {
            Game::Reaction(g) => g.draw(renderer),
            Game::Simon(g) => g.draw(renderer),
            Game::Gate(g) => g.draw(renderer),
            Game::Balance(g) => g.draw(renderer),
        }
    }
}

/// How the cat watches the game, picked each round: its paw, the player, or
/// up at what they're doing. It cheers a hit, and grumbles at a miss.
const WATCH_POSES: &[PoseId] = &[
    PoseId::BeggingSideArmUp2,
    PoseId::BeggingSideStare,
    PoseId::BeggingSideUp,
    PoseId::BeggingSideUpAhead,
];

fn outcome_pose(outcome: Outcome) -> PoseId {
    match outcome {
        Outcome::Hit => PoseId::BeggingSideArmUp,
        Outcome::Miss => PoseId::BeggingSideDemanding,
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Phase {
    Rejecting,
    WarmingUp,
    Playing,
    /// A round just ended; its result shows for `FEEDBACK_SECS`.
    Feedback(Outcome),
    CoolingDown,
}

pub struct TrainingBehavior {
    kind: TrainingKind,
    phase: Phase,
    phase_timer: f32,
    cooldown_duration: f32,
    pose_id: PoseId,
    rejected: bool,
    /// Refused while upset: storms off afterwards (`common::refusal`).
    storm: bool,
    /// The player stopped the session with B.
    quit: bool,
    game: Game,
    rounds_done: u8,
    hits: u8,
    /// Bit `i` set: round `i` was a hit.
    hit_bits: u8,
    #[cfg(feature = "desktop")]
    sim_timer: f32,
}

impl TrainingBehavior {
    pub fn new(kind: TrainingKind) -> Self {
        Self {
            kind,
            phase: Phase::WarmingUp,
            phase_timer: 0.0,
            cooldown_duration: 3.0,
            pose_id: PoseId::StandingSideNeutral,
            rejected: false,
            storm: false,
            quit: false,
            game: Game::new(kind),
            rounds_done: 0,
            hits: 0,
            hit_bits: 0,
            #[cfg(feature = "desktop")]
            sim_timer: 0.0,
        }
    }

    /// Share of the rounds played that were won.
    fn score(&self) -> f32 {
        if self.rounds_done == 0 {
            0.0
        } else {
            self.hits as f32 / self.rounds_done as f32
        }
    }

    fn in_game(&self) -> bool {
        matches!(self.phase, Phase::WarmingUp | Phase::Playing | Phase::Feedback(_))
    }

    /// Count a round and show its result, the game frozen meanwhile.
    fn settle(&mut self, outcome: Outcome) {
        if outcome == Outcome::Hit {
            self.hits += 1;
            self.hit_bits |= 1 << self.rounds_done;
        }
        self.rounds_done += 1;
        self.pose_id = outcome_pose(outcome);
        self.phase = Phase::Feedback(outcome);
        log!(
            Cat, "{:?} training, round {} of {}: {}",
            self.kind,
            self.rounds_done,
            self.game.rounds(),
            if outcome == Outcome::Hit { "got it" } else { "missed" }
        );
        self.phase_timer = 0.0;
    }

    fn start_cooldown(&mut self, ctx: &mut GameContext, character: &mut Character) {
        log!(Cat, "{:?} training done: {}/{}", self.kind, self.hits, self.rounds_done);
        self.phase = Phase::CoolingDown;
        self.phase_timer = 0.0;
        self.pose_id = common::vary_down(&mut ctx.rng, PoseId::SittingSideLookingDown);
        self.cheer(ctx, character);
    }

    /// Sparkles at the end, more for a better session.
    fn cheer(&self, ctx: &mut GameContext, character: &mut Character) {
        let n = (self.score() * 5.0 + 0.5) as usize;
        if n > 0 {
            character.play_bursts(&mut ctx.rng, n);
        }
    }

    /// The balance sim settles each round at its skill instead of playing.
    #[cfg(feature = "desktop")]
    fn sim_play(&mut self, ctx: &mut GameContext, dt: f32) -> bool {
        let Some(skill) = crate::sim_hooks::training_skill() else {
            return false;
        };
        if self.phase == Phase::Playing {
            self.sim_timer += dt;
            if self.sim_timer >= self.game.sim_round_secs() {
                self.sim_timer = 0.0;
                let hit = rand::rand_bool(&mut ctx.rng, skill);
                self.settle(if hit { Outcome::Hit } else { Outcome::Miss });
            }
        }
        true
    }
}

impl Behavior for TrainingBehavior {
    fn id(&self) -> BehaviorId {
        BehaviorId::Training
    }

    fn progress(&self) -> f32 {
        match self.phase {
            Phase::Rejecting => (self.phase_timer / REJECTION_DURATION).clamp(0.0, 1.0),
            Phase::CoolingDown => 1.0,
            _ => self.rounds_done as f32 / self.game.rounds() as f32,
        }
    }

    fn pose(&self) -> PoseId {
        self.pose_id
    }

    /// While a game is on, the d-pad doesn't pan the room, even in the
    /// reaction bar, which doesn't use it.
    fn captures_dpad(&self) -> bool {
        self.in_game()
    }

    fn enter(&mut self, ctx: &mut GameContext, _: &mut Character) {
        let p = rejection_chance(ctx);
        self.rejected = rand::rand_f32(&mut ctx.rng) < p;
        self.storm = false;
        self.phase_timer = 0.0;
        self.cooldown_duration = rand::rand_range_f32(&mut ctx.rng, 1.0, 5.0);
        self.quit = false;
        self.game = Game::new(self.kind);
        self.rounds_done = 0;
        self.hits = 0;
        self.hit_bits = 0;

        if self.rejected {
            self.phase = Phase::Rejecting;
            (self.pose_id, self.storm) = common::refusal(ctx, REJECTION_POSES);
            log!(Cat, "refuses to train{}", if self.storm { ", and storms off" } else { "" });
            return;
        }

        self.phase = Phase::WarmingUp;
        self.game.start_round(0, &mut ctx.rng);
        self.pose_id = common::pick_pose(&mut ctx.rng, WATCH_POSES);
    }

    fn update(
        &mut self,
        ctx: &mut GameContext,
        character: &mut Character,
        dt: f32,
    ) -> BehaviorState {
        match self.phase {
            Phase::Rejecting => {
                self.phase_timer += dt;
                if self.phase_timer >= REJECTION_DURATION {
                    return BehaviorState::Completed;
                }
                return BehaviorState::Running;
            }
            Phase::CoolingDown => {
                self.phase_timer += dt;
                if self.phase_timer >= self.cooldown_duration {
                    self.cheer(ctx, character);
                    return BehaviorState::Completed;
                }
                return BehaviorState::Running;
            }
            _ => {}
        }

        #[cfg(feature = "desktop")]
        let simulated = self.sim_play(ctx, dt);
        #[cfg(not(feature = "desktop"))]
        let simulated = false;

        // A menu or popup is open: the game waits for the player.
        if !simulated && !ctx.input.focused {
            return BehaviorState::Running;
        }
        if ctx.input.b_just_pressed {
            self.quit = true;
            log!(Cat, "training stopped by the player: {}/{}", self.hits, self.rounds_done);
            return BehaviorState::Completed;
        }

        self.phase_timer += dt;
        match self.phase {
            Phase::WarmingUp if self.phase_timer >= WARMUP_SECS => {
                self.phase = Phase::Playing;
                self.phase_timer = 0.0;
            }
            Phase::Playing if !simulated => {
                let keys = Keys::from_input(&ctx.input);
                if let Some(outcome) = self.game.update(keys, dt, &mut ctx.rng) {
                    self.settle(outcome);
                }
            }
            Phase::Feedback(outcome) if self.phase_timer >= FEEDBACK_SECS => {
                if outcome == Outcome::Hit {
                    character.play_bursts(&mut ctx.rng, 2);
                }
                if self.rounds_done >= self.game.rounds() {
                    self.start_cooldown(ctx, character);
                } else {
                    self.phase = Phase::Playing;
                    self.phase_timer = 0.0;
                    self.game.start_round(self.rounds_done, &mut ctx.rng);
                    self.pose_id = common::pick_pose(&mut ctx.rng, WATCH_POSES);
                }
            }
            _ => {}
        }
        BehaviorState::Running
    }

    fn next(&self, ctx: &GameContext) -> Option<NextBehavior> {
        if self.rejected {
            return Some(if self.storm { NextBehavior::StormingOff } else { NextBehavior::Meandering });
        }
        if self.quit {
            return None;
        }
        let mut rng = ctx.rng;
        if rand::rand_f32(&mut rng) < 0.5 {
            // Toy variant kept as Mouse until inventory exists.
            Some(NextBehavior::Playing(crate::behavior::PlayVariant::Mouse, false))
        } else {
            None
        }
    }

    fn draw(&self, renderer: &mut Renderer, _ctx: &GameContext, _char_screen: Point, _mirror_h: bool) {
        if !self.in_game() {
            return;
        }
        self.game.draw(renderer);
        draw_pips(renderer, self.game.rounds(), self.rounds_done, self.hit_bits);
    }

    fn apply_completion_bonus(&self, ctx: &mut GameContext, progress: f32) {
        if self.rejected {
            return;
        }
        // Quitting with B ends the behavior "completed" at the progress it
        // reached; pay it like any other cut-short behavior.
        let share = if self.quit { partial_reward_scale(progress) } else { progress };
        let score = self.score();
        if share <= 0.0 {
            return;
        }
        // Stat tables per training_type.
        let mut bonus: heapless::Vec<(StatId, f32), 14> = heapless::Vec::new();
        match self.kind {
            TrainingKind::Intelligence => {
                common::bonus_add(&mut bonus, StatId::Energy, -3.0);
                common::bonus_add(&mut bonus, StatId::Focus, -1.0);
                common::bonus_add(&mut bonus, StatId::Playfulness, -4.0);
                common::bonus_add(&mut bonus, StatId::Intelligence, 4.0);
                common::bonus_add(&mut bonus, StatId::Fulfillment, 2.0);
                common::bonus_add(&mut bonus, StatId::Maturity, 1.0);
                common::bonus_add(&mut bonus, StatId::Courage, 1.0);
                common::bonus_add(&mut bonus, StatId::Sociability, 0.5);
                common::bonus_add(&mut bonus, StatId::Loyalty, 1.0);
                common::bonus_add(&mut bonus, StatId::Manners, 1.0);
            }
            TrainingKind::Behavior => {
                common::bonus_add(&mut bonus, StatId::Energy, -3.5);
                common::bonus_add(&mut bonus, StatId::Focus, -2.0);
                common::bonus_add(&mut bonus, StatId::Playfulness, -5.0);
                common::bonus_add(&mut bonus, StatId::Loyalty, 3.5);
                common::bonus_add(&mut bonus, StatId::Courage, 2.5);
                common::bonus_add(&mut bonus, StatId::Maturity, 2.0);
                common::bonus_add(&mut bonus, StatId::Sociability, 1.5);
                common::bonus_add(&mut bonus, StatId::Fulfillment, 2.0);
                common::bonus_add(&mut bonus, StatId::Intelligence, 1.0);
                common::bonus_add(&mut bonus, StatId::Fitness, 0.5);
                common::bonus_add(&mut bonus, StatId::Manners, 1.5);
            }
            TrainingKind::Fitness => {
                common::bonus_add(&mut bonus, StatId::Energy, -5.0);
                common::bonus_add(&mut bonus, StatId::Focus, -3.0);
                common::bonus_add(&mut bonus, StatId::Playfulness, -8.0);
                common::bonus_add(&mut bonus, StatId::Fitness, 5.0);
                common::bonus_add(&mut bonus, StatId::Courage, 2.0);
                common::bonus_add(&mut bonus, StatId::Fulfillment, 2.0);
                common::bonus_add(&mut bonus, StatId::Loyalty, 1.0);
                common::bonus_add(&mut bonus, StatId::Maturity, 0.5);
                common::bonus_add(&mut bonus, StatId::Intelligence, 0.5);
                common::bonus_add(&mut bonus, StatId::Sociability, 0.5);
                common::bonus_add(&mut bonus, StatId::Manners, 0.5);
            }
            TrainingKind::Sociability => {
                common::bonus_add(&mut bonus, StatId::Energy, -2.0);
                common::bonus_add(&mut bonus, StatId::Focus, -1.0);
                common::bonus_add(&mut bonus, StatId::Playfulness, -3.0);
                common::bonus_add(&mut bonus, StatId::Sociability, 4.0);
                common::bonus_add(&mut bonus, StatId::Loyalty, 2.5);
                common::bonus_add(&mut bonus, StatId::Fulfillment, 3.0);
                common::bonus_add(&mut bonus, StatId::Courage, 1.5);
                common::bonus_add(&mut bonus, StatId::Intelligence, 1.0);
                common::bonus_add(&mut bonus, StatId::Maturity, 0.5);
                common::bonus_add(&mut bonus, StatId::Manners, 0.5);
            }
        }
        // Costs follow the time put in; gains follow how well it went.
        for e in bonus.iter_mut() {
            e.1 *= if e.1 > 0.0 { share * score } else { share };
        }
        ctx.apply_care(crate::care_memory::CareKind::Train, &bonus);
    }
}

/// One small marker per round in the top-right corner: a dot still to
/// play, a filled square won, an x lost.
fn draw_pips(renderer: &mut Renderer, rounds: u8, done: u8, hit_bits: u8) {
    const STEP: i32 = 5;
    let x0 = 128 - rounds as i32 * STEP;
    renderer.fill_rect_off(Point::new(x0 - 1, 0), Size::new(rounds as u32 * STEP as u32 + 1, 3));
    for i in 0..rounds {
        let x = x0 + i as i32 * STEP;
        let y = 0;
        if i >= done {
            renderer.draw_pixel(Point::new(x + 1, y + 1), true);
        } else if hit_bits & (1 << i) != 0 {
            renderer.draw_rect(Point::new(x, y), Size::new(3, 3), true);
        } else {
            for (dx, dy) in [(0, 0), (2, 0), (1, 1), (0, 2), (2, 2)] {
                renderer.draw_pixel(Point::new(x + dx, y + dy), true);
            }
        }
    }
}
