//! Playing with the critters. A playful, curious, fit cat with energy to
//! spare, idling where there are critters about, sometimes spots one in
//! the foreground, creeps up on it, crouches with a wiggle and bats at it.
//! Frogs and grasshoppers hop off and flyers dart up out of reach, and
//! the cat runs after them for another go or two before it loses
//! interest and sits watching them go. A worm can't get away, so it just
//! gets batted about until the cat's bored of it. Very occasionally a
//! swipe pins one: the cat holds it a moment, pleased with itself, then
//! lifts its paw and lets it go.
//!
//! Chained from [`super::idle::IdleBehavior`] through
//! [`maybe_play_with_critter`]; never auto-selected. The scene lists its
//! foreground critters in `ctx.critters` and takes the swipes back from
//! `ctx.critter_poke` and `ctx.critter_held` (see
//! [`crate::entities::critters`]).

use crate::{
    assets::character::PoseId,
    behavior::{Behavior, BehaviorId, BehaviorState, NextBehavior},
    behaviors::{
        common,
        idle::idle_bonus,
        pawing::{self, PAW_HIT_X_MAX, PAW_HIT_X_MIN},
    },
    context::{CritterSpot, GameContext},
    entities::{character::Character, critters::CritterKind},
    rand,
};

/// Chance a finished idle turns into playing with a critter, for the most
/// playful, curious cat (scaled down with both).
const MAX_CHANCE: f32 = 0.4;
const MIN_PLAYFULNESS: f32 = 40.0;
const MIN_CURIOSITY: f32 = 40.0;
const MIN_FITNESS: f32 = 30.0;
const MIN_ENERGY: f32 = 35.0;
/// Game minutes from one go to the earliest next one (1 game minute is
/// 15 real seconds).
const COOLDOWN_MIN: u32 = 20;
/// How far off the cat notices a critter.
const SPOT_RANGE: i32 = 100;
/// Highest a critter's middle can be above the floor for a paw to reach.
const REACH_HEIGHT: i32 = 22;
/// Flyers bob about: the cat keeps at one, crouched waiting for it to
/// dip low, until it's this much higher than a paw can reach.
const LOSE_MARGIN: i32 = 20;
/// How far from a critter the cat stands to paw at it: the middle of the
/// paw's reach.
const STANDOFF: i32 = ((PAW_HIT_X_MIN + PAW_HIT_X_MAX) / 2.0) as i32;
const STALK_SPEED: f32 = 14.0;
const CHASE_SPEED: f32 = 45.0;
/// Seconds: longest creep up, the crouch, longest batting without a hit,
/// longest run after one, holding one pinned, and watching it go.
const STALK_MAX_SECS: f32 = 12.0;
const CROUCH_SECS: f32 = 1.0;
/// All the time it'll spend crouched waiting for a flyer to come down.
const PATIENCE_SECS: f32 = 8.0;
/// Longest the whole thing goes on before it loses interest regardless.
const MAX_SECS: f32 = 45.0;
const PAW_MAX_SECS: f32 = 3.0;
const CHASE_MAX_SECS: f32 = 4.0;
const PIN_SECS: f32 = 2.0;
const WATCH_MIN_SECS: f32 = 2.0;
const WATCH_MAX_SECS: f32 = 4.0;
/// Swipes that land on a worm before the cat's bored of it.
const WORM_HITS_MIN: u32 = 3;
const WORM_HITS_MAX: u32 = 6;
/// Chance a go at a critter ends with it pinned (on the first swipe that
/// lands), plus more for a fitter cat.
const PIN_CHANCE: f32 = 0.04;
const PIN_CHANCE_FITNESS: f32 = 0.04;

/// Whether the cat could get at `spot` from somewhere in the scene.
fn reachable(ctx: &GameContext, spot: &CritterSpot) -> bool {
    spot.height <= REACH_HEIGHT
        && spot.x + STANDOFF >= ctx.scene_x_min
        && spot.x - STANDOFF <= ctx.scene_x_max
}

/// Whether a finished idle should turn into playing with a critter.
pub fn maybe_play_with_critter(ctx: &GameContext) -> Option<NextBehavior> {
    if ctx.visit.is_some()
        || ctx.perch.is_some()
        || ctx.sickness >= 2.0
        || ctx.playfulness < MIN_PLAYFULNESS
        || ctx.curiosity < MIN_CURIOSITY
        || ctx.fitness < MIN_FITNESS
        || ctx.energy < MIN_ENERGY
    {
        return None;
    }
    if !ctx.critters.iter().any(|c| !c.fleeing && reachable(ctx, c)) {
        return None;
    }
    if let Some(last) = ctx.last_critter_play_minute {
        if ctx.game_minute().saturating_sub(last) < COOLDOWN_MIN {
            return None;
        }
    }
    // A stream of its own, so it doesn't roll the same as the leaf dive.
    let mut rng = ctx.rng ^ 0xC417_7E25;
    let chance = MAX_CHANCE * (ctx.playfulness / 100.0) * (ctx.curiosity / 100.0);
    if !rand::rand_bool(&mut rng, chance) {
        return None;
    }
    Some(NextBehavior::CritterPlay)
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Phase {
    Stalk,
    Crouch,
    Paw,
    Chase,
    Pin,
    Watch,
}

pub struct CritterPlayBehavior {
    phase: Phase,
    timer: f32,
    pose_id: PoseId,
    /// The critter it's after, if it found one.
    target: Option<u8>,
    kind: CritterKind,
    /// Where it was last seen, for looking after it once it's gone.
    last_x: i32,
    /// Swipes that send it off the cat has left in it: after the last,
    /// it watches the critter go rather than chasing.
    rounds: u32,
    /// Swipes that landed on a worm, and how many it takes to bore the cat.
    hits: u32,
    hits_to_bore: u32,
    last_paw_frame: Option<usize>,
    accum: f32,
    watch_secs: f32,
    elapsed: f32,
    /// Seconds spent crouched waiting so far.
    waited: f32,
    /// This time, the first swipe that lands pins it.
    pins: bool,
    /// Watching, its eyes follow the critter.
    eyes_on: bool,
    gaze: common::Gaze,
}

impl CritterPlayBehavior {
    pub fn new() -> Self {
        Self {
            phase: Phase::Stalk,
            timer: 0.0,
            pose_id: PoseId::WalkingSideNeutral,
            target: None,
            kind: CritterKind::Worm,
            last_x: 0,
            rounds: 1,
            hits: 0,
            hits_to_bore: WORM_HITS_MIN,
            last_paw_frame: None,
            accum: 0.0,
            watch_secs: WATCH_MIN_SECS,
            elapsed: 0.0,
            waited: 0.0,
            pins: false,
            eyes_on: false,
            gaze: common::Gaze::default(),
        }
    }

    fn go(&mut self, phase: Phase, pose: PoseId) {
        self.phase = phase;
        self.timer = 0.0;
        self.pose_id = pose;
        self.accum = 0.0;
    }

    /// The target as the scene last listed it, if it's still about.
    fn spot(&self, ctx: &GameContext) -> Option<CritterSpot> {
        let id = self.target?;
        ctx.critters.iter().find(|c| c.id == id).copied()
    }

    /// Stop and watch it go (or, for a worm, look down at it).
    fn watch(&mut self, ctx: &mut GameContext, pleased: bool) {
        // A worm it may just look down at.
        self.eyes_on = !pleased
            && (self.kind != CritterKind::Worm || rand::rand_bool(&mut ctx.rng, 0.5));
        let pose = if pleased {
            PoseId::SittingSideHappy
        } else if !self.eyes_on {
            common::vary_down(&mut ctx.rng, PoseId::SittingSideLookingDown)
        } else {
            PoseId::SittingSideNeutral
        };
        self.watch_secs = rand::rand_range_f32(&mut ctx.rng, WATCH_MIN_SECS, WATCH_MAX_SECS);
        self.gaze = common::Gaze::new(&mut ctx.rng);
        self.go(Phase::Watch, pose);
    }

    /// Let go of a pinned critter, and it's off.
    fn release(&mut self, ctx: &mut GameContext, character: &Character) {
        if let Some(id) = self.target {
            if ctx.critter_held == Some(id) {
                ctx.critter_held = None;
                ctx.critter_poke = Some((id, away(character, self.last_x)));
            }
        }
    }

    /// After it again, or let it go if that was the last go.
    fn chase(&mut self, ctx: &mut GameContext) {
        if self.rounds > 0 {
            self.go(Phase::Chase, PoseId::RunningSideCrazy);
        } else {
            self.watch(ctx, false);
        }
    }
}

/// Which way is away from the cat, from `x`.
fn away(character: &Character, x: i32) -> i8 {
    if x >= character.pos.x { 1 } else { -1 }
}

fn face(character: &mut Character, x: i32) {
    if x != character.pos.x {
        character.mirror_h = x > character.pos.x;
    }
}

impl Behavior for CritterPlayBehavior {
    fn id(&self) -> BehaviorId {
        BehaviorId::CritterPlay
    }

    fn progress(&self) -> f32 {
        match self.phase {
            Phase::Stalk => 0.0,
            Phase::Crouch => 0.1,
            Phase::Paw | Phase::Chase | Phase::Pin => 0.3,
            Phase::Watch => 0.6 + 0.4 * (self.timer / self.watch_secs).clamp(0.0, 1.0),
        }
    }

    fn pose(&self) -> PoseId {
        self.pose_id
    }

    fn enter(&mut self, ctx: &mut GameContext, character: &mut Character) {
        ctx.last_critter_play_minute = Some(ctx.game_minute());
        self.go(Phase::Stalk, PoseId::WalkingSideDetermined);
        self.hits = 0;
        self.elapsed = 0.0;
        self.waited = 0.0;
        let pin = PIN_CHANCE + PIN_CHANCE_FITNESS * ctx.fitness / 100.0;
        self.pins = rand::rand_bool(&mut ctx.rng, pin);
        self.hits_to_bore = rand::rand_range_u32(&mut ctx.rng, WORM_HITS_MIN, WORM_HITS_MAX);
        self.rounds = 1 + (ctx.playfulness > 70.0) as u32 + (ctx.energy > 70.0) as u32;
        self.last_paw_frame = None;
        // The nearest one it could get at.
        let x = character.pos.x;
        let nearest = ctx
            .critters
            .iter()
            .filter(|c| !c.fleeing && reachable(ctx, c) && (c.x - x).abs() <= SPOT_RANGE)
            .min_by_key(|c| (c.x - x).abs())
            .copied();
        match nearest {
            Some(spot) => {
                self.target = Some(spot.id);
                self.kind = spot.kind;
                self.last_x = spot.x;
            }
            None => {
                // It's moved off already: just sit a moment.
                self.target = None;
                self.watch(ctx, false);
            }
        }
    }

    fn update(&mut self, ctx: &mut GameContext, character: &mut Character, dt: f32) -> BehaviorState {
        self.timer += dt;
        self.elapsed += dt;
        if self.elapsed >= MAX_SECS && self.phase != Phase::Watch {
            self.release(ctx, character);
            self.watch(ctx, false);
        }
        let spot = self.spot(ctx);
        if let Some(s) = spot {
            self.last_x = s.x;
        }
        // Still worth going after (a swipe only lands within `REACH_HEIGHT`).
        let in_reach = spot.is_some_and(|s| s.height <= REACH_HEIGHT + LOSE_MARGIN);

        match self.phase {
            Phase::Stalk => {
                let Some(s) = spot.filter(|_| in_reach) else {
                    self.watch(ctx, false);
                    return BehaviorState::Running;
                };
                if self.timer >= STALK_MAX_SECS {
                    self.watch(ctx, false);
                    return BehaviorState::Running;
                }
                // Come at it from the side the cat's on.
                let side = if character.pos.x <= s.x { -1 } else { 1 };
                let stand = (s.x + side * STANDOFF).clamp(ctx.scene_x_min, ctx.scene_x_max);
                if common::distance_to(character, stand) <= 1 {
                    face(character, s.x);
                    self.go(Phase::Crouch, PoseId::LeaningForwardSidePounce);
                } else {
                    common::step_walker_to(character, ctx, stand, STALK_SPEED, dt, &mut self.accum);
                }
            }
            Phase::Crouch => {
                // Wiggling, then waiting for it to come within reach.
                face(character, self.last_x);
                self.waited += dt;
                let Some(s) = spot.filter(|_| in_reach) else {
                    self.watch(ctx, false);
                    return BehaviorState::Running;
                };
                if (s.x - character.pos.x).abs() > STANDOFF + 8 {
                    // It's drifted off: creep after it.
                    self.go(Phase::Stalk, PoseId::WalkingSideDetermined);
                } else if self.timer >= CROUCH_SECS && s.height <= REACH_HEIGHT {
                    let pose = pawing::paw_pose(ctx, true);
                    self.last_paw_frame = None;
                    self.go(Phase::Paw, pose);
                } else if self.waited >= PATIENCE_SECS {
                    self.watch(ctx, false);
                }
            }
            Phase::Paw => {
                // Flown up out of reach, or gone altogether.
                let Some(s) = spot.filter(|_| in_reach) else {
                    self.watch(ctx, false);
                    return BehaviorState::Running;
                };
                if s.fleeing && (s.x - character.pos.x).abs() > STANDOFF + 4 {
                    // Off it goes: after it!
                    self.chase(ctx);
                    return BehaviorState::Running;
                }
                if s.height > REACH_HEIGHT && !s.fleeing {
                    // Bobbed up just out of reach: crouch and wait for it.
                    self.go(Phase::Crouch, PoseId::LeaningForwardSidePounce);
                    return BehaviorState::Running;
                }
                face(character, s.x);
                let frame = pawing::current_paw_frame(character);
                let swipe = pawing::swipe_edge(self.last_paw_frame, frame);
                self.last_paw_frame = frame;
                if let Some(f) = swipe {
                    let dir = if character.mirror_h { 1 } else { -1 };
                    let ahead = ((s.x - character.pos.x) * dir) as f32;
                    if pawing::paw_hits(f, ahead, s.height as f32) {
                        self.timer = 0.0;
                        if self.pins {
                            self.pins = false;
                            ctx.critter_held = Some(s.id);
                            self.go(Phase::Pin, PoseId::LeaningForwardSidePounce);
                        } else if self.kind == CritterKind::Worm {
                            self.hits += 1;
                            if self.hits >= self.hits_to_bore {
                                self.watch(ctx, false);
                            }
                        } else {
                            ctx.critter_poke = Some((s.id, away(character, s.x)));
                            self.rounds = self.rounds.saturating_sub(1);
                        }
                    }
                }
                if self.phase == Phase::Paw && self.timer >= PAW_MAX_SECS {
                    // Drifted out from under the paw: that's a go wasted.
                    self.rounds = self.rounds.saturating_sub(1);
                    self.chase(ctx);
                }
            }
            Phase::Chase => {
                let Some(s) = spot.filter(|_| in_reach) else {
                    self.watch(ctx, false);
                    return BehaviorState::Running;
                };
                let gap = s.x - character.pos.x;
                // Once poised, it only sets off again if it's left well behind.
                let running = self.pose_id == PoseId::RunningSideCrazy;
                let near = gap.abs() <= if running { STANDOFF + 2 } else { STANDOFF + 10 };
                if near {
                    face(character, s.x);
                    if s.fleeing {
                        // Caught up while it's still going: ready to
                        // pounce once it settles.
                        self.pose_id = PoseId::LeaningForwardSidePounce;
                        if self.timer >= CHASE_MAX_SECS {
                            self.watch(ctx, false);
                        }
                    } else {
                        let pose = pawing::paw_pose(ctx, true);
                        self.last_paw_frame = None;
                        self.go(Phase::Paw, pose);
                    }
                } else if self.timer >= CHASE_MAX_SECS {
                    self.watch(ctx, false);
                } else {
                    self.pose_id = PoseId::RunningSideCrazy;
                    let bounced = common::step_walker(character, ctx, gap.signum(), CHASE_SPEED, dt, &mut self.accum);
                    if bounced {
                        self.watch(ctx, false);
                    }
                }
            }
            Phase::Pin => {
                face(character, self.last_x);
                if spot.is_none() {
                    self.watch(ctx, false);
                } else if self.timer >= PIN_SECS {
                    self.release(ctx, character);
                    self.watch(ctx, true);
                }
            }
            Phase::Watch => {
                // Following it with the eyes, they can look back too, so the
                // cat needn't turn as it goes by.
                if !self.eyes_on {
                    face(character, self.last_x);
                }
                if let Some(s) = spot.filter(|_| self.eyes_on) {
                    let ahead = common::ahead_of(character, s.x);
                    self.pose_id = self.gaze.follow(PoseId::SittingSideNeutral, ahead, s.height, dt);
                }
                if self.timer >= self.watch_secs {
                    return BehaviorState::Completed;
                }
            }
        }
        BehaviorState::Running
    }

    fn exit(&mut self, ctx: &mut GameContext, _completed: bool) {
        // Never leave one stuck under a paw that's gone.
        if let Some(id) = self.target {
            if ctx.critter_held == Some(id) {
                ctx.critter_held = None;
            }
        }
    }

    fn apply_completion_bonus(&self, ctx: &mut GameContext, progress: f32) {
        // Stands in for the idle it came from.
        idle_bonus(ctx, progress);
    }
}
