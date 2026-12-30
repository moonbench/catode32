//! Player-steered play sessions. Mirrors `entities/behaviors/playing.py`.
//!
//! Eight variants:
//! - `Ball`, `Mouse`, `Hand`: shared sliding-toy physics (push / friction /
//!   wall-bounce), pounce / recover / catch state machine.
//! - `FeatherBall`: a rolling ball like `Ball`, trailing a short verlet tail
//!   pinned to its rim, so rolling flaps the tail around.
//! - `Laser`: user-steered base with sine wobble around it.
//! - `String`, `Feather`: 8-segment verlet rope dangling from a user-steered
//!   anchor; cat pounces toward the tip.
//! - `Bubbles`: bubble-wand sliding toy plus particle bubbles that spawn from
//!   wand motion and fall to the floor / pop.
//!
//! Camera lock and player input routing live in `LocationScene`. The
//! behavior reads `ctx.input` (held + just-pressed bits) and writes the
//! character's eye-frame override via `Behavior::eye_frame_override`.

use embedded_graphics::{
    prelude::{Point, PointsIter},
    primitives::Line,
};
use heapless::Vec;
#[cfg(not(feature = "desktop"))]
use micromath::F32Ext;

use crate::{
    assets::{
        character::{Look, PoseId},
        items::{
            BUBBLE1, BUBBLE2, BUBBLE_POP, BUBBLE_WAND, HAND_SCRATCH, MOUSE_TOY, YARN_BALL,
        },
    },
    behavior::{Behavior, BehaviorId, BehaviorState, NextBehavior, PlayVariant},
    behaviors::{common, pawing},
    context::{GameContext, StatId, ToyVariant},
    entities::character::Character,
    rand,
    render::{Renderer, SpriteOpts},
    scene::SceneId,
};

/// Toy variants the pet can play with on its own (no player input).
pub const SOLO_PLAY_VARIANTS: &[ToyVariant] = &[
    ToyVariant::Ball,
    ToyVariant::String_,
    ToyVariant::Feather,
    ToyVariant::Mouse,
    ToyVariant::FeatherBall,
];

fn is_solo(v: ToyVariant) -> bool {
    SOLO_PLAY_VARIANTS.iter().any(|&s| s == v)
}

/// Returns the list of solo-toy variants currently present in the player's
/// inventory. Used by both `can_trigger` and auto-select variant choice.
pub fn solo_toys_in_inventory(
    ctx: &GameContext,
) -> heapless::Vec<ToyVariant, { SOLO_PLAY_VARIANTS.len() }> {
    let mut out: heapless::Vec<ToyVariant, { SOLO_PLAY_VARIANTS.len() }> =
        heapless::Vec::new();
    for entry in ctx.toys.iter() {
        if is_solo(entry.variant) {
            let _ = out.push(entry.variant);
        }
    }
    out
}

// -- Tuning constants (mirrors playing.py top-of-file constants) ---------

const POUNCE_SLIDE_SPEED: f32 = 28.0;
const POUNCE_SLIDE_DURATION: f32 = 0.9;
const POUNCE_RECOVER_DURATION: f32 = 0.8;
const POUNCE_CATCH_DURATION: f32 = 1.5;
const POUNCE_COUNT_MIN: u32 = 4;
const POUNCE_COUNT_MAX: u32 = 8;

const PLAY_MIN_DURATION: f32 = 15.0;
/// The cat batting a toy around alone wears it at this fraction of the rate
/// of play with the player, so solo play doesn't use up the player's toys.
const SELF_PLAY_WEAR_SCALE: f32 = 0.25;
const TOY_SCREEN_MARGIN: f32 = 8.0;

const BALL_PUSH_FORCE: f32 = 140.0;
const BALL_MAX_SPEED: f32 = 65.0;
const BALL_FRICTION: f32 = 0.20;
/// Intelligence from a play session (training gives ~4, a puzzle game ~3.5).
const PLAY_INTELLIGENCE: f32 = 0.75;
const BALL_BOUNCE_DAMPING: f32 = 0.55;
const BALL_ROLL_RANGE: f32 = 60.0;
const BALL_Y_OFFSET: i32 = 8;
const MOUSE_Y_OFFSET: i32 = 4;
const HAND_Y_OFFSET: i32 = 6;
const HAND_ANIM_STEP: f32 = 10.0;
const HAND_PUSH_FORCE: f32 = 300.0;
const HAND_MAX_SPEED: f32 = 90.0;
const HAND_FRICTION: f32 = 0.08;
const HAND_BOUNCE_DAMPING: f32 = 0.20;
const BALL_POUNCE_DELAY_MIN: f32 = 2.5;
const BALL_POUNCE_DELAY_MAX: f32 = 6.0;

const LASER_WOBBLE_AMPLITUDE: f32 = 8.0;
const LASER_WOBBLE_SPEED: f32 = 2.5;
const LASER_USER_SPEED: f32 = 50.0;
const LASER_Y_OFFSET: i32 = 1;
const LASER_POUNCE_DELAY_MIN: f32 = 2.0;
const LASER_POUNCE_DELAY_MAX: f32 = 5.0;
const LASER_DOT_RADIUS: i32 = 2;
const LASER_LINE_TOP_Y: i32 = -64;

const STRING_SEGMENTS: usize = 8;
const STRING_SEG_LEN_TOP: f32 = 20.0;
const STRING_SEG_LEN_BOT: f32 = 4.0;
const STRING_GRAVITY: f32 = 120.0;
const STRING_DAMPING: f32 = 0.45;
const STRING_ITERATIONS: usize = 3;
const STRING_ANCHOR_SPEED: f32 = 60.0;
const STRING_ANCHOR_Y: i32 = -70;
const STRING_POUNCE_DELAY_MIN: f32 = 2.0;
const STRING_POUNCE_DELAY_MAX: f32 = 8.0;
const FEATHER_SEGMENTS: usize = 8;

// Feather ball: a plain masked circle with a short feathery tail.
const FBALL_RADIUS: i32 = 5;
/// Ball centre height above the floor line; its bottom sits where the yarn
/// ball's does.
const FBALL_Y_OFFSET: i32 = 7;
/// Tail rope: a long plain stem off the rim, then shorter feathered
/// segments. The long stem holds the feathers clear of the ball so rolling
/// can flip them up over the top.
const TAIL_NODES: usize = 4;
const TAIL_SEG_LENS: [f32; TAIL_NODES - 1] = [10.0, 6.0, 6.0];
/// Light gravity and little drag let the tail whip over the ball as it rolls
/// (string uses 120 / 0.45); it still settles ~0.2s after the ball stops.
const TAIL_GRAVITY: f32 = 30.0;
const TAIL_DAMPING: f32 = 0.5;
/// Where the tail attaches at the start, in degrees (180 = left side).
const TAIL_ATTACH_START: f32 = 180.0;
/// A feather is stamped on every Nth pixel of the rasterised tail.
const FEATHER_SPACING: usize = 2;
/// Each feather is a hollow 5x5 diamond: every pixel with |dx|+|dy| == 2.
const FEATHER_RADIUS: i32 = 2;
const FEATHER_DIAMOND: [(i32, i32); 8] = [
    (0, -2),
    (-1, -1),
    (1, -1),
    (-2, 0),
    (2, 0),
    (-1, 1),
    (1, 1),
    (0, 2),
];

const WAND_PUSH_FORCE: f32 = 200.0;
const WAND_MAX_SPEED: f32 = 80.0;
const WAND_FRICTION: f32 = 0.15;
const WAND_BOUNCE_DAMPING: f32 = 0.4;
const WAND_RANGE: f32 = 60.0;
const WAND_SCREEN_TOP: i32 = 8;
const WAND_POUNCE_DELAY_MIN: f32 = 2.5;
const WAND_POUNCE_DELAY_MAX: f32 = 6.5;
const BUBBLE_MAX: usize = 20;
const BUBBLE_SPAWN_DIST: f32 = 12.0;
const BUBBLE_SPAWN_SPEED_MIN: f32 = 12.0;
const BUBBLE_FALL_SPEED: f32 = 9.0;
const BUBBLE_SPAWN_VX: f32 = 10.0;
const BUBBLE_SPAWN_VY_UP: f32 = 10.0;
const BUBBLE_SPAWN_VY_DOWN: f32 = 4.0;
const BUBBLE_GRAVITY: f32 = 8.0;
const BUBBLE_WANDER_SPEED: f32 = 7.0;
const BUBBLE_WANDER_EASE: f32 = 1.5;
const BUBBLE_WANDER_MIN: f32 = 0.6;
const BUBBLE_WANDER_MAX: f32 = 1.6;
const BUBBLE_POP_FPS: f32 = 7.0;
const BUBBLE_POP_DURATION: f32 = 4.0 / BUBBLE_POP_FPS;

// Pawing: when the toy is within a paw's reach the cat sometimes bats at it
// instead of sliding into a pounce.
/// Toy-center distance from the cat's x where the cat considers pawing.
const PAW_REACH_MIN: f32 = 4.0;
const PAW_REACH_MAX: f32 = 24.0;
/// Height band (px above the floor) a dangling tip or bubble must be in.
const PAW_BAND_BOTTOM: f32 = 4.0;
const PAW_BAND_TOP: f32 = 22.0;
/// Chance to paw rather than pounce when the pounce timer fires in reach.
const PAW_CHANCE: f32 = 0.6;
/// Chance to keep pawing straight out of a pounce when it landed facing the toy.
const PAW_AFTER_POUNCE_CHANCE: f32 = 0.5;
/// Per-second chance to bat at a bubble that drifts into reach.
const PAW_BUBBLE_RATE: f32 = 0.8;
const PAW_DURATION_MIN: f32 = 1.2;
const PAW_DURATION_MAX: f32 = 2.5;
/// Velocity a floor-level swipe adds to a sliding toy, away from the cat.
const PAW_NUDGE: f32 = 35.0;
/// How far a swipe knocks a dangling string/feather tip, in px.
const PAW_TIP_NUDGE: f32 = 3.0;

/// Rounds a rope node to its nearest pixel.
fn round_pt(x: f32, y: f32) -> Point {
    Point::new((x + 0.5).floor() as i32, (y + 0.5).floor() as i32)
}

fn in_paw_reach(offset_x: f32) -> bool {
    (PAW_REACH_MIN..=PAW_REACH_MAX).contains(&offset_x.abs())
}

fn in_paw_band(height: f32) -> bool {
    (PAW_BAND_BOTTOM..=PAW_BAND_TOP).contains(&height)
}

const BUBBLE_SURPRISED_POSES: &[PoseId] = &[
    PoseId::LeaningForwardSideCrazy,
    PoseId::PlayfulForwardWowed,
    PoseId::SittingForwardShocked,
    PoseId::StandingSideCrazy,
];

/// Chance the cat watches a toy with just its eyes following it, sitting
/// side-on or facing out. Otherwise it's wowed.
const SIDE_WATCH_CHANCE: f32 = 0.3;
const OUT_WATCH_CHANCE: f32 = 0.25;
/// Following with its eyes, the chance it watches a string or feather's trailing end rather
/// than up where it hangs from.
const WATCH_TIP_CHANCE: f32 = 0.5;

/// The pose to watch a toy in with only the eyes following it, or `None` to
/// be wowed by it.
fn pick_eyes_follow(rng: &mut u32) -> Option<PoseId> {
    let roll = rand::rand_f32(rng);
    if roll < SIDE_WATCH_CHANCE {
        Some(PoseId::SittingSideNeutral)
    } else if roll < SIDE_WATCH_CHANCE + OUT_WATCH_CHANCE {
        Some(PoseId::SittingForwardOut)
    } else {
        None
    }
}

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

// -- Eye tracking --------------------------------------------------------

pub(crate) fn compute_eye_frame(offset_x: f32, mirror: bool) -> usize {
    let mut t = (offset_x / BALL_ROLL_RANGE).clamp(-1.0, 1.0);
    if mirror {
        t = -t;
    }
    // Round to nearest, then clamp.
    let raw = 2.0 - t * 2.0;
    let rounded = (raw + 0.5).floor() as i32;
    rounded.clamp(0, 4) as usize
}

// -- Phase enum ----------------------------------------------------------

#[derive(Clone, Copy, PartialEq, Eq)]
enum Phase {
    /// Pre-start placeholder. Every variant overrides this in `enter()`.
    Excited,
    Watching,
    Pouncing,
    Recovering,
    Catching,
    /// Sitting and batting at a toy within reach (alternative to Pouncing).
    Pawing,
}

// -- Behavior ------------------------------------------------------------

pub struct PlayingBehavior {
    variant: PlayVariant,
    /// Cat chose to play on its own, so skip the rejection roll.
    self_initiated: bool,
    phase: Phase,
    phase_timer: f32,
    session_timer: f32,
    rejecting: bool,
    /// Refused while upset: storms off afterwards (`common::refusal`).
    storm: bool,
    rejection_timeout: f32,
    completed_natural: bool,
    progress_v: f32,
    pose_id: PoseId,
    eye_frame: Option<usize>,
    /// Watching side-on, its eyes on the toy.
    eyes_follow: Option<PoseId>,
    watch_tip: bool,
    gaze: common::Gaze,

    // Cached character screen position (refreshed from ctx.scene_camera_x).
    play_char_x: f32,
    play_char_y: f32,

    // Shared sliding-toy state.
    toy_x: f32,
    toy_vel_x: f32,
    toy_facing_right: bool,
    toy_anim_dist: f32,
    ball_rotation: f32,

    // Pounce.
    pounce_direction: i32,
    pounce_timer: f32,
    pounces_total: u32,
    pounces_done: u32,

    // Pawing.
    paw_duration: f32,
    last_paw_frame: Option<usize>,

    // Laser.
    laser_base_x: f32,
    laser_wobble_phase: f32,
    laser_line_x_top: i32,

    // String / feather verlet rope.
    str_node_count: usize,
    str_seg_lens: [f32; FEATHER_SEGMENTS],
    str_px: [f32; FEATHER_SEGMENTS],
    str_py: [f32; FEATHER_SEGMENTS],
    str_ox: [f32; FEATHER_SEGMENTS],
    str_oy: [f32; FEATHER_SEGMENTS],
    str_anchor_x: f32,
    str_needs_init: bool,

    // Bubbles.
    bubbles: Vec<Bubble, BUBBLE_MAX>,
    wand_spawn_dist: f32,
    had_bubbles: bool,
    bubble_pose_timer: f32,
}

#[derive(Clone, Copy)]
struct Bubble {
    size: u8,    // 0 = BUBBLE1, 1 = BUBBLE2
    x: f32,
    y: f32,
    vx: f32,
    vy: f32,
    drift_target: f32,
    drift_timer: f32, // re-roll drift_target when it hits 0
    pop_timer: f32,   // <0 = falling, >=0 = popping
}

impl PlayingBehavior {
    pub fn new(variant: PlayVariant, self_initiated: bool) -> Self {
        Self {
            variant,
            self_initiated,
            phase: Phase::Excited,
            phase_timer: 0.0,
            session_timer: 0.0,
            rejecting: false,
            storm: false,
            rejection_timeout: 15.0,
            completed_natural: false,
            progress_v: 0.0,
            pose_id: PoseId::SittingForwardShocked,
            eye_frame: None,
            eyes_follow: None,
            watch_tip: false,
            gaze: common::Gaze::default(),

            play_char_x: 64.0,
            play_char_y: 40.0,

            toy_x: 64.0,
            toy_vel_x: 0.0,
            toy_facing_right: false,
            toy_anim_dist: 0.0,
            ball_rotation: 0.0,

            pounce_direction: 1,
            pounce_timer: 0.0,
            pounces_total: 3,
            pounces_done: 0,

            paw_duration: PAW_DURATION_MIN,
            last_paw_frame: None,

            laser_base_x: 64.0,
            laser_wobble_phase: 0.0,
            laser_line_x_top: 64,

            str_node_count: STRING_SEGMENTS,
            str_seg_lens: [0.0; FEATHER_SEGMENTS],
            str_px: [0.0; FEATHER_SEGMENTS],
            str_py: [0.0; FEATHER_SEGMENTS],
            str_ox: [0.0; FEATHER_SEGMENTS],
            str_oy: [0.0; FEATHER_SEGMENTS],
            str_anchor_x: 64.0,
            str_needs_init: true,

            bubbles: Vec::new(),
            wand_spawn_dist: 0.0,
            had_bubbles: false,
            bubble_pose_timer: 0.0,
        }
    }

    pub fn can_trigger(ctx: &GameContext) -> bool {
        if ctx.playfulness < 40.0 {
            return false;
        }
        !solo_toys_in_inventory(ctx).is_empty()
    }

    pub fn priority(ctx: &GameContext, rng: &mut u32) -> u32 {
        let lo = 100.0 - ctx.playfulness * 1.5;
        let hi = ctx.playfulness * 1.5;
        let mut base = rand::rand_range_f32(rng, lo, hi);
        if ctx.in_familiar_location {
            base *= 0.85;
        }
        base.max(0.0) as u32
    }

    fn rejection_chance(ctx: &GameContext) -> f32 {
        let mut complement = 1.0_f32;
        let thresholds = [
            (ctx.energy, 35.0),
            (ctx.playfulness, 35.0),
            (ctx.fullness, 25.0),
            (ctx.comfort, 30.0),
            (ctx.focus, 25.0),
            (ctx.curiosity, 25.0),
            (ctx.affection, 30.0),
            (ctx.sociability, 25.0),
            (ctx.courage, 25.0),
        ];
        for (val, threshold) in thresholds {
            if val < threshold {
                let deficit = (threshold - val) / threshold;
                complement *= 1.0 - deficit;
            }
        }
        1.0 - complement
    }

    fn scene_bounds(ctx: &GameContext) -> (i32, i32) {
        (ctx.scene_x_min + 15, ctx.scene_x_max - 15)
    }

    // Choose a pounce delay for the current variant.
    fn pounce_delay_range(&self) -> (f32, f32) {
        match self.variant {
            PlayVariant::Laser => (LASER_POUNCE_DELAY_MIN, LASER_POUNCE_DELAY_MAX),
            PlayVariant::String | PlayVariant::Feather => {
                (STRING_POUNCE_DELAY_MIN, STRING_POUNCE_DELAY_MAX)
            }
            PlayVariant::Bubbles => (WAND_POUNCE_DELAY_MIN, WAND_POUNCE_DELAY_MAX),
            _ => (BALL_POUNCE_DELAY_MIN, BALL_POUNCE_DELAY_MAX),
        }
    }

    fn start_sliding_toy(&mut self, ctx: &mut GameContext, pose: PoseId) {
        self.toy_x = self.play_char_x;
        self.toy_vel_x = 0.0;
        self.pounces_total =
            rand::rand_range_u32(&mut ctx.rng, POUNCE_COUNT_MIN, POUNCE_COUNT_MAX);
        self.pounces_done = 0;
        let (lo, hi) = self.pounce_delay_range();
        self.pounce_timer = rand::rand_range_f32(&mut ctx.rng, lo, hi);
        self.eye_frame = Some(compute_eye_frame(0.0, false));
        self.eyes_follow = None;
        self.phase = Phase::Watching;
        self.pose_id = pose;
        if pose == PoseId::PlayfulForwardWowed {
            self.watch_toy(ctx);
        }
    }

    fn start_string(&mut self, ctx: &mut GameContext) {
        self.str_node_count = if matches!(self.variant, PlayVariant::Feather) {
            FEATHER_SEGMENTS
        } else {
            STRING_SEGMENTS
        };
        let n_segs = self.str_node_count - 1;
        for i in 0..n_segs {
            let t = i as f32 / (n_segs.max(1) - 1).max(1) as f32;
            self.str_seg_lens[i] =
                STRING_SEG_LEN_TOP + (STRING_SEG_LEN_BOT - STRING_SEG_LEN_TOP) * t;
        }
        self.str_needs_init = true;
        self.pounces_total =
            rand::rand_range_u32(&mut ctx.rng, POUNCE_COUNT_MIN, POUNCE_COUNT_MAX);
        self.pounces_done = 0;
        let (lo, hi) = self.pounce_delay_range();
        self.pounce_timer = rand::rand_range_f32(&mut ctx.rng, lo, hi);
        self.watch_toy(ctx);
    }

    /// Settle down to watch the toy, from the front or side-on.
    fn watch_toy(&mut self, ctx: &mut GameContext) {
        self.phase = Phase::Watching;
        self.eyes_follow = pick_eyes_follow(&mut ctx.rng);
        self.gaze = common::Gaze::new(&mut ctx.rng);
        self.watch_tip = rand::rand_bool(&mut ctx.rng, WATCH_TIP_CHANCE);
        self.pose_id = self.eyes_follow.unwrap_or(PoseId::PlayfulForwardWowed);
    }

    /// Keep the eyes on something at screen `(x, y)`. Only the eyes move:
    /// they can look back too, so the cat stays facing the way it is.
    fn follow_toy(&mut self, character: &Character, x: f32, y: f32, dt: f32) {
        let Some(base) = self.eyes_follow else { return };
        let offset = (x - self.play_char_x) as i32;
        let ahead = if character.mirror_h { offset } else { -offset };
        let height = (self.play_char_y - y) as i32;
        self.pose_id = self.gaze.follow(base, ahead, height, dt);
    }

    /// The bubble floating nearest the cat, on screen.
    fn nearest_bubble(&self) -> Option<(f32, f32)> {
        self.bubbles
            .iter()
            .filter(|b| b.pop_timer < 0.0)
            .min_by(|a, b| (a.x - self.play_char_x).abs().total_cmp(&(b.x - self.play_char_x).abs()))
            .map(|b| (b.x, b.y))
    }

    /// A new way of watching the bubbles: amazed, or looking up at them.
    fn pick_bubble_pose(&mut self, ctx: &mut GameContext) {
        self.eyes_follow = pick_eyes_follow(&mut ctx.rng);
        self.gaze = common::Gaze::new(&mut ctx.rng);
        self.pose_id = match self.eyes_follow {
            Some(base) => base.looking(Look::Up).unwrap_or(base),
            None => common::pick_pose(&mut ctx.rng, BUBBLE_SURPRISED_POSES),
        };
        self.bubble_pose_timer = rand::rand_range_f32(&mut ctx.rng, 1.5, 3.0);
    }

    fn refresh_screen_xy(&mut self, ctx: &GameContext, character: &Character) {
        self.play_char_x = (character.pos.x - ctx.scene_camera_x) as f32;
        self.play_char_y = character.pos.y as f32;
    }

    fn update_toy_physics(
        &mut self,
        ctx: &GameContext,
        dt: f32,
        push: f32,
        max_spd: f32,
        friction: f32,
        bounce: f32,
    ) {
        if ctx.input.left {
            self.toy_vel_x -= push * dt;
        }
        if ctx.input.right {
            self.toy_vel_x += push * dt;
        }
        if self.toy_vel_x > max_spd {
            self.toy_vel_x = max_spd;
        } else if self.toy_vel_x < -max_spd {
            self.toy_vel_x = -max_spd;
        }
        self.toy_vel_x *= friction.powf(dt);
        self.toy_x += self.toy_vel_x * dt;
        let lo = TOY_SCREEN_MARGIN;
        let hi = 128.0 - TOY_SCREEN_MARGIN;
        if self.toy_x >= hi {
            self.toy_x = hi;
            self.toy_vel_x = -self.toy_vel_x.abs() * bounce;
        } else if self.toy_x <= lo {
            self.toy_x = lo;
            self.toy_vel_x = self.toy_vel_x.abs() * bounce;
        }
    }

    fn dispatch_sliding_phase(
        &mut self,
        ctx: &mut GameContext,
        character: &mut Character,
        dt: f32,
    ) {
        let offset = self.toy_x - self.play_char_x;
        match self.phase {
            Phase::Watching => self.update_watching(ctx, character, dt, offset),
            Phase::Pouncing => self.update_pounce(ctx, character, dt, true),
            Phase::Recovering => self.update_recovering(ctx, character, dt, offset),
            Phase::Catching => self.update_catching(ctx, character),
            Phase::Pawing => self.update_paw_sliding(ctx, character, offset),
            _ => {}
        }
    }

    fn update_watching(
        &mut self,
        ctx: &mut GameContext,
        character: &mut Character,
        dt: f32,
        offset_x: f32,
    ) {
        let (lo, hi) = self.pounce_delay_range();
        self.pounce_timer -= dt;
        if self.pounce_timer <= 0.0 {
            if !self.rejecting {
                self.pounces_done += 1;
                if in_paw_reach(offset_x) && rand::rand_bool(&mut ctx.rng, PAW_CHANCE) {
                    self.begin_paw(ctx, character, offset_x);
                } else {
                    self.begin_pounce(offset_x);
                }
                return;
            }
            self.pounce_timer = rand::rand_range_f32(&mut ctx.rng, lo, hi);
        }
        self.progress_v = self.pounces_done as f32 / self.pounces_total.max(1) as f32;
        if self.eyes_follow.is_some() && !self.rejecting {
            self.follow_toy(character, self.toy_x, self.play_char_y - self.toy_height(), dt);
        }
    }

    fn begin_pounce(&mut self, offset_x: f32) {
        self.pounce_direction = if offset_x >= 0.0 { 1 } else { -1 };
        self.pose_id = PoseId::LeaningForwardSidePounce;
        self.eye_frame = None;
        self.phase = Phase::Pouncing;
        self.phase_timer = 0.0;
    }

    fn update_pounce(
        &mut self,
        ctx: &GameContext,
        character: &mut Character,
        dt: f32,
        zero_vel: bool,
    ) {
        character.pos.x += (self.pounce_direction as f32 * POUNCE_SLIDE_SPEED * dt) as i32;
        character.mirror_h = self.pounce_direction > 0;
        if self.phase_timer >= POUNCE_SLIDE_DURATION {
            let (x_min, x_max) = Self::scene_bounds(ctx);
            character.pos.x = character.pos.x.clamp(x_min, x_max);
            if zero_vel {
                self.toy_vel_x = 0.0;
            }
            self.phase = Phase::Recovering;
            self.phase_timer = 0.0;
            self.pose_id = PoseId::SittingSillySideHappy;
        }
    }

    fn update_recovering(
        &mut self,
        ctx: &mut GameContext,
        character: &mut Character,
        dt: f32,
        offset_x: f32,
    ) {
        if self.phase_timer >= POUNCE_RECOVER_DURATION {
            if self.pounces_done >= self.pounces_total {
                self.phase = Phase::Catching;
                self.phase_timer = 0.0;
            } else if self.try_paw_from_recovery(ctx, character, offset_x) {
                // Landed right next to the toy and facing it: bat at it.
            } else {
                let (lo, hi) = self.pounce_delay_range();
                self.pounce_timer = rand::rand_range_f32(&mut ctx.rng, lo, hi);
                self.eye_frame = Some(compute_eye_frame(offset_x, false));
                self.phase_timer = 0.0;
                self.watch_toy(ctx);
            }
        }
        let _ = dt;
    }

    // -- Pawing -------------------------------------------------------------

    /// Sit facing the toy and bat at it. Counts as one of the session's
    /// pounces; the caller has already bumped `pounces_done`.
    fn begin_paw(&mut self, ctx: &mut GameContext, character: &mut Character, offset_x: f32) {
        character.mirror_h = offset_x > 0.0;
        self.pose_id = pawing::paw_pose(ctx, true);
        self.eye_frame = None;
        self.phase = Phase::Pawing;
        self.phase_timer = 0.0;
        self.paw_duration = rand::rand_range_f32(&mut ctx.rng, PAW_DURATION_MIN, PAW_DURATION_MAX);
        self.last_paw_frame = None;
    }

    /// After a pounce the cat sits side-on, facing the way it slid. If the
    /// toy ended up within reach on that side, sometimes paw at it right away.
    fn try_paw_from_recovery(
        &mut self,
        ctx: &mut GameContext,
        character: &mut Character,
        offset_x: f32,
    ) -> bool {
        let facing_toy = (offset_x > 0.0) == character.mirror_h;
        if self.rejecting
            || !facing_toy
            || !in_paw_reach(offset_x)
            || !rand::rand_bool(&mut ctx.rng, PAW_AFTER_POUNCE_CHANCE)
        {
            return false;
        }
        self.pounces_done += 1;
        self.begin_paw(ctx, character, offset_x);
        true
    }

    /// Advance the paw animation tracking. Returns the reach frame the paw
    /// just swung into (once per swipe beat) and the facing sign (+1 right).
    fn paw_swipe(&mut self, character: &Character) -> (Option<usize>, f32) {
        let frame = pawing::current_paw_frame(character);
        let hit = pawing::swipe_edge(self.last_paw_frame, frame);
        self.last_paw_frame = frame;
        let dir = if character.mirror_h { 1.0 } else { -1.0 };
        (hit, dir)
    }

    fn end_paw_if_done(&mut self) {
        if self.phase_timer >= self.paw_duration {
            self.phase = Phase::Recovering;
            self.phase_timer = 0.0;
            self.pose_id = PoseId::SittingSillySideHappy;
        }
    }

    fn toy_height(&self) -> f32 {
        match self.variant {
            PlayVariant::Ball => BALL_Y_OFFSET as f32,
            PlayVariant::FeatherBall => FBALL_Y_OFFSET as f32,
            PlayVariant::Mouse => MOUSE_Y_OFFSET as f32,
            PlayVariant::Hand => HAND_Y_OFFSET as f32,
            _ => LASER_Y_OFFSET as f32,
        }
    }

    fn update_paw_sliding(&mut self, _ctx: &mut GameContext, character: &mut Character, offset_x: f32) {
        // update_ball & co. set the forward-pose gaze tracker every frame;
        // let the side pose's own eyes play instead.
        self.eye_frame = None;
        let (hit, dir) = self.paw_swipe(character);
        // Player yanked the toy away (or behind the cat): give up early.
        let ahead = offset_x * dir;
        if ahead < 0.0 || ahead > PAW_REACH_MAX + 16.0 {
            self.phase_timer = self.paw_duration;
        }
        // The floor-level swipe is the one that connects with a sliding toy.
        // A laser dot can be batted at but not pushed.
        if hit == Some(pawing::PAW_FRAME_LOW)
            && !matches!(self.variant, PlayVariant::Laser)
            && pawing::paw_hits(pawing::PAW_FRAME_LOW, offset_x * dir, self.toy_height())
        {
            self.toy_vel_x += dir * PAW_NUDGE;
        }
        self.end_paw_if_done();
    }

    fn update_catching(&mut self, ctx: &mut GameContext, character: &mut Character) {
        if self.phase_timer >= POUNCE_CATCH_DURATION {
            self.progress_v = 1.0;
            character.play_bursts(&mut ctx.rng, 5);
            self.completed_natural = true;
        }
    }

    // -- Ball / Mouse / Hand -----------------------------------------------

    fn update_ball(&mut self, ctx: &mut GameContext, character: &mut Character, dt: f32) {
        self.update_toy_physics(
            ctx,
            dt,
            BALL_PUSH_FORCE,
            BALL_MAX_SPEED,
            BALL_FRICTION,
            BALL_BOUNCE_DAMPING,
        );
        self.roll(dt, YARN_BALL.width as f32 / 2.0);
        self.eye_frame =
            Some(compute_eye_frame(self.toy_x - self.play_char_x, character.mirror_h));
        self.dispatch_sliding_phase(ctx, character, dt);
    }

    /// Advance `ball_rotation` (degrees, clockwise on screen) as if a ball of
    /// `radius` rolled without slipping at `toy_vel_x`.
    fn roll(&mut self, dt: f32, radius: f32) {
        let angle = self.toy_vel_x * dt / radius * (180.0 / core::f32::consts::PI);
        self.ball_rotation = (self.ball_rotation + angle) % 360.0;
        if self.ball_rotation < 0.0 {
            self.ball_rotation += 360.0;
        }
    }

    // -- Feather ball --------------------------------------------------------

    /// Ball centre in screen coordinates. Physics and drawing both use this
    /// so the tail can't drift off the ball.
    fn fball_center(&self) -> (f32, f32) {
        (self.toy_x, self.play_char_y - FBALL_Y_OFFSET as f32)
    }

    /// The tail's pinned end: a point on the rim that turns with the ball.
    fn fball_attach(&self) -> (f32, f32) {
        let (cx, cy) = self.fball_center();
        let theta = self.ball_rotation * (core::f32::consts::PI / 180.0);
        let r = FBALL_RADIUS as f32;
        (cx + r * theta.cos(), cy + r * theta.sin())
    }

    /// Lowest the tail's centre line may go: feathers rest on the floor the
    /// ball sits on, rather than poking through it.
    fn fball_tail_floor(&self) -> f32 {
        self.play_char_y - FBALL_Y_OFFSET as f32 + FBALL_RADIUS as f32 - FEATHER_RADIUS as f32
    }

    /// Lay the tail flat on the floor, trailing away from the attach point,
    /// at rest.
    fn fball_tail_init(&mut self) {
        let (ax, ay) = self.fball_attach();
        let floor = self.fball_tail_floor();
        let dir = if ax < self.toy_x { -1.0 } else { 1.0 };
        let mut x = ax;
        for i in 0..self.str_node_count {
            let y = if i == 0 { ay } else { floor };
            self.str_px[i] = x;
            self.str_py[i] = y;
            self.str_ox[i] = x;
            self.str_oy[i] = y;
            if i < self.str_node_count - 1 {
                x += dir * self.str_seg_lens[i];
            }
        }
        self.str_needs_init = false;
    }

    fn update_feather_ball(&mut self, ctx: &mut GameContext, character: &mut Character, dt: f32) {
        self.update_toy_physics(
            ctx,
            dt,
            BALL_PUSH_FORCE,
            BALL_MAX_SPEED,
            BALL_FRICTION,
            BALL_BOUNCE_DAMPING,
        );
        self.roll(dt, FBALL_RADIUS as f32);
        if self.str_needs_init {
            self.fball_tail_init();
        }
        // The tail runs in every phase so it keeps settling and flapping
        // while the cat pounces or paws.
        let (ax, ay) = self.fball_attach();
        let floor = self.fball_tail_floor();
        self.str_step_physics(ax, ay, floor, TAIL_GRAVITY, TAIL_DAMPING, dt);
        self.eye_frame =
            Some(compute_eye_frame(self.toy_x - self.play_char_x, character.mirror_h));
        self.dispatch_sliding_phase(ctx, character, dt);
    }

    fn update_mouse(&mut self, ctx: &mut GameContext, character: &mut Character, dt: f32) {
        self.update_toy_physics(
            ctx,
            dt,
            BALL_PUSH_FORCE,
            BALL_MAX_SPEED,
            BALL_FRICTION,
            BALL_BOUNCE_DAMPING,
        );
        if self.toy_vel_x.abs() > 2.0 {
            self.toy_facing_right = self.toy_vel_x > 0.0;
        }
        self.eye_frame =
            Some(compute_eye_frame(self.toy_x - self.play_char_x, character.mirror_h));
        self.dispatch_sliding_phase(ctx, character, dt);
    }

    fn update_hand(&mut self, ctx: &mut GameContext, character: &mut Character, dt: f32) {
        self.update_toy_physics(
            ctx,
            dt,
            HAND_PUSH_FORCE,
            HAND_MAX_SPEED,
            HAND_FRICTION,
            HAND_BOUNCE_DAMPING,
        );
        self.toy_anim_dist += self.toy_vel_x.abs() * dt;
        if self.toy_vel_x.abs() > 2.0 {
            self.toy_facing_right = self.toy_vel_x > 0.0;
        }
        self.eye_frame =
            Some(compute_eye_frame(self.toy_x - self.play_char_x, character.mirror_h));
        self.dispatch_sliding_phase(ctx, character, dt);
    }

    // -- Laser -------------------------------------------------------------

    fn update_laser(&mut self, ctx: &mut GameContext, character: &mut Character, dt: f32) {
        if ctx.input.left {
            self.laser_base_x -= LASER_USER_SPEED * dt;
        }
        if ctx.input.right {
            self.laser_base_x += LASER_USER_SPEED * dt;
        }
        let lo = TOY_SCREEN_MARGIN;
        let hi = 128.0 - TOY_SCREEN_MARGIN;
        if self.laser_base_x < lo {
            self.laser_base_x = lo;
        } else if self.laser_base_x > hi {
            self.laser_base_x = hi;
        }
        self.laser_wobble_phase += LASER_WOBBLE_SPEED * dt;
        self.toy_x = self.laser_base_x + LASER_WOBBLE_AMPLITUDE * self.laser_wobble_phase.sin();
        self.eye_frame =
            Some(compute_eye_frame(self.toy_x - self.play_char_x, character.mirror_h));
        self.dispatch_sliding_phase(ctx, character, dt);
    }

    // -- String / Feather verlet rope --------------------------------------

    fn str_init_positions(
        &mut self,
        ctx: &mut GameContext,
        anchor_sx: f32,
        anchor_sy: f32,
        floor_y: f32,
    ) {
        let n = self.str_node_count;
        let curve_amp = rand::rand_range_f32(&mut ctx.rng, 4.0, 9.0);
        let curve_dir: f32 = if rand::rand_bool(&mut ctx.rng, 0.5) {
            1.0
        } else {
            -1.0
        };
        let mut cumulative_y = 0.0_f32;
        for i in 0..n {
            let t = if n > 1 {
                i as f32 / (n - 1) as f32
            } else {
                0.0
            };
            let x_off = curve_dir * curve_amp * (t * core::f32::consts::PI).sin();
            self.str_px[i] = anchor_sx + x_off;
            self.str_py[i] = anchor_sy + cumulative_y;
            self.str_ox[i] = self.str_px[i];
            self.str_oy[i] = self.str_py[i];
            if i < n - 1 {
                cumulative_y += self.str_seg_lens[i];
            }
        }
        self.str_anchor_x = anchor_sx;

        // Settle for 30 frames at dt = 1/12.
        let settle_dt = 1.0 / 12.0;
        for _ in 0..30 {
            self.str_step_physics(
                anchor_sx,
                anchor_sy,
                floor_y,
                STRING_GRAVITY,
                STRING_DAMPING,
                settle_dt,
            );
        }

        self.str_needs_init = false;
    }

    fn str_step_physics(
        &mut self,
        anchor_sx: f32,
        anchor_sy: f32,
        floor_y: f32,
        gravity: f32,
        damping: f32,
        dt: f32,
    ) {
        let n = self.str_node_count;
        let damp = damping.powf(dt);
        for i in 1..n {
            let px = self.str_px[i];
            let py = self.str_py[i];
            let ox = self.str_ox[i];
            let oy = self.str_oy[i];
            let vx = (px - ox) * damp;
            let vy = (py - oy) * damp + gravity * dt * dt;
            self.str_ox[i] = px;
            self.str_oy[i] = py;
            self.str_px[i] = px + vx;
            self.str_py[i] = py + vy;
        }
        self.str_ox[0] = self.str_px[0];
        self.str_oy[0] = self.str_py[0];
        self.str_px[0] = anchor_sx;
        self.str_py[0] = anchor_sy;

        for _ in 0..STRING_ITERATIONS {
            for i in 0..(n - 1) {
                let ax = self.str_px[i];
                let ay = self.str_py[i];
                let bx = self.str_px[i + 1];
                let by = self.str_py[i + 1];
                let mut dx = bx - ax;
                let mut dy = by - ay;
                let mut dist = (dx * dx + dy * dy).sqrt();
                if dist < 0.001 {
                    dist = 0.001;
                    dx = 0.0;
                    dy = 0.0;
                }
                let correction = (dist - self.str_seg_lens[i]) / dist * 0.5;
                let cx = dx * correction;
                let cy = dy * correction;
                if i == 0 {
                    self.str_px[i + 1] -= cx * 2.0;
                    self.str_py[i + 1] -= cy * 2.0;
                } else {
                    self.str_px[i] += cx;
                    self.str_py[i] += cy;
                    self.str_px[i + 1] -= cx;
                    self.str_py[i + 1] -= cy;
                }
            }
        }
        for i in 1..n {
            if self.str_py[i] > floor_y {
                self.str_py[i] = floor_y;
                self.str_oy[i] = floor_y;
            }
        }
    }

    fn update_string_physics(
        &mut self,
        ctx: &mut GameContext,
        character: &mut Character,
        dt: f32,
    ) {
        self.refresh_screen_xy(ctx, character);
        let char_x = self.play_char_x;
        let char_y = self.play_char_y;
        // The feather is wider than the string, so its centre line rides higher.
        let floor_y = if matches!(self.variant, PlayVariant::Feather) {
            char_y - FEATHER_RADIUS as f32
        } else {
            char_y
        };
        let anchor_sy = char_y + STRING_ANCHOR_Y as f32;

        if self.str_needs_init {
            self.str_init_positions(ctx, char_x, anchor_sy, floor_y);
        }

        if ctx.input.left {
            self.str_anchor_x -= STRING_ANCHOR_SPEED * dt;
        }
        if ctx.input.right {
            self.str_anchor_x += STRING_ANCHOR_SPEED * dt;
        }
        if self.str_anchor_x < TOY_SCREEN_MARGIN {
            self.str_anchor_x = TOY_SCREEN_MARGIN;
        } else if self.str_anchor_x > 128.0 - TOY_SCREEN_MARGIN {
            self.str_anchor_x = 128.0 - TOY_SCREEN_MARGIN;
        }

        self.str_step_physics(
            self.str_anchor_x,
            anchor_sy,
            floor_y,
            STRING_GRAVITY,
            STRING_DAMPING,
            dt,
        );

        let tip_sx = self.str_px[self.str_node_count - 1];
        self.eye_frame = Some(compute_eye_frame(tip_sx - char_x, character.mirror_h));

        if matches!(self.phase, Phase::Watching) {
            self.pounce_timer -= dt;
            if self.pounce_timer <= 0.0 {
                if !self.rejecting {
                    self.pounces_done += 1;
                    let offset = self.str_px[self.str_node_count - 1] - char_x;
                    if self.string_tip_in_reach() && rand::rand_bool(&mut ctx.rng, PAW_CHANCE) {
                        self.begin_paw(ctx, character, offset);
                    } else {
                        self.begin_pounce(offset);
                    }
                    return;
                }
                let (lo, hi) = self.pounce_delay_range();
                self.pounce_timer = rand::rand_range_f32(&mut ctx.rng, lo, hi);
            }
            self.progress_v = self.pounces_done as f32 / self.pounces_total.max(1) as f32;
            if self.eyes_follow.is_some() && !self.rejecting {
                // The end trails on the floor; the second node is up near
                // where it hangs from.
                let i = if self.watch_tip { self.str_node_count - 1 } else { 1 };
                self.follow_toy(character, self.str_px[i], self.str_py[i], dt);
            }
        }
    }

    fn update_string_pounce(
        &mut self,
        ctx: &mut GameContext,
        character: &mut Character,
        dt: f32,
    ) {
        character.pos.x += (self.pounce_direction as f32 * POUNCE_SLIDE_SPEED * dt) as i32;
        character.mirror_h = self.pounce_direction > 0;
        self.update_string_physics(ctx, character, dt);
        if self.phase_timer >= POUNCE_SLIDE_DURATION {
            let (x_min, x_max) = Self::scene_bounds(ctx);
            character.pos.x = character.pos.x.clamp(x_min, x_max);
            self.phase = Phase::Recovering;
            self.phase_timer = 0.0;
            self.pose_id = PoseId::SittingSillySideHappy;
        }
    }

    fn update_string_recovering(
        &mut self,
        ctx: &mut GameContext,
        character: &mut Character,
        dt: f32,
    ) {
        self.update_string_physics(ctx, character, dt);
        if self.phase_timer >= POUNCE_RECOVER_DURATION {
            let tip_offset = self.str_px[self.str_node_count - 1] - self.play_char_x;
            if self.pounces_done >= self.pounces_total {
                self.phase = Phase::Catching;
                self.phase_timer = 0.0;
            } else if self.string_tip_in_reach()
                && self.try_paw_from_recovery(ctx, character, tip_offset)
            {
                // Tip is dangling right in front of the cat: bat at it.
            } else {
                let (lo, hi) = self.pounce_delay_range();
                self.pounce_timer = rand::rand_range_f32(&mut ctx.rng, lo, hi);
                self.phase_timer = 0.0;
                self.watch_toy(ctx);
            }
        }
    }

    fn string_tip_in_reach(&self) -> bool {
        let n = self.str_node_count;
        in_paw_reach(self.str_px[n - 1] - self.play_char_x)
            && in_paw_band(self.play_char_y - self.str_py[n - 1])
    }

    fn update_string_paw(&mut self, ctx: &mut GameContext, character: &mut Character, dt: f32) {
        self.update_string_physics(ctx, character, dt);
        // Let the pose's own side-eyes play instead of the forward gaze tracker.
        self.eye_frame = None;
        let (hit, dir) = self.paw_swipe(character);
        if let Some(frame) = hit {
            let n = self.str_node_count;
            let ahead = (self.str_px[n - 1] - self.play_char_x) * dir;
            let height = self.play_char_y - self.str_py[n - 1];
            if pawing::paw_hits(frame, ahead, height) {
                // Verlet: shifting the position (not the previous position)
                // turns the knock into velocity.
                self.str_px[n - 1] += dir * PAW_TIP_NUDGE;
                self.str_px[n - 2] += dir * PAW_TIP_NUDGE * 0.5;
            }
        }
        self.end_paw_if_done();
    }

    fn update_string(&mut self, ctx: &mut GameContext, character: &mut Character, dt: f32) {
        match self.phase {
            Phase::Watching => self.update_string_physics(ctx, character, dt),
            Phase::Pouncing => self.update_string_pounce(ctx, character, dt),
            Phase::Recovering => self.update_string_recovering(ctx, character, dt),
            Phase::Catching => self.update_catching(ctx, character),
            Phase::Pawing => self.update_string_paw(ctx, character, dt),
            _ => {}
        }
    }

    // -- Bubbles -----------------------------------------------------------

    fn update_bubble_particles(&mut self, rng: &mut u32, dt: f32, ground_y: f32) {
        let mut i = 0;
        while i < self.bubbles.len() {
            let mut keep = true;
            let b = &mut self.bubbles[i];
            if b.pop_timer < 0.0 {
                b.vy = (b.vy + BUBBLE_GRAVITY * dt).min(BUBBLE_FALL_SPEED);
                b.drift_timer -= dt;
                if b.drift_timer <= 0.0 {
                    b.drift_target =
                        rand::rand_range_f32(rng, -BUBBLE_WANDER_SPEED, BUBBLE_WANDER_SPEED);
                    b.drift_timer =
                        rand::rand_range_f32(rng, BUBBLE_WANDER_MIN, BUBBLE_WANDER_MAX);
                }
                // Spawn velocity eases into the wandering drift.
                b.vx += (b.drift_target - b.vx) * (BUBBLE_WANDER_EASE * dt).min(1.0);
                b.x += b.vx * dt;
                b.y += b.vy * dt;
                if b.y >= ground_y {
                    b.y = ground_y;
                    b.pop_timer = 0.0;
                }
            } else {
                b.pop_timer += dt;
                if b.pop_timer >= BUBBLE_POP_DURATION {
                    keep = false;
                }
            }
            if keep {
                i += 1;
            } else {
                self.bubbles.swap_remove(i);
            }
        }
    }

    /// Offset (bubble x - cat x) of the closest falling bubble within paw reach.
    fn bubble_in_reach(&self) -> Option<f32> {
        self.bubbles
            .iter()
            .filter(|b| b.pop_timer < 0.0)
            .map(|b| (b.x - self.play_char_x, self.play_char_y - b.y))
            .filter(|&(off, h)| in_paw_reach(off) && in_paw_band(h))
            .map(|(off, _)| off)
            .min_by(|a, b| a.abs().total_cmp(&b.abs()))
    }

    fn update_bubbles_paw(&mut self, character: &mut Character) {
        let (hit, dir) = self.paw_swipe(character);
        if let Some(frame) = hit {
            let (cx, cy) = (self.play_char_x, self.play_char_y);
            for b in self.bubbles.iter_mut() {
                if b.pop_timer < 0.0 && pawing::paw_hits(frame, (b.x - cx) * dir, cy - b.y) {
                    b.pop_timer = 0.0;
                }
            }
        }
        self.end_paw_if_done();
    }

    fn update_bubbles_watching(
        &mut self,
        ctx: &mut GameContext,
        character: &mut Character,
        dt: f32,
    ) {
        // A bubble drifting into reach is hard to resist.
        if !self.rejecting && self.pounces_done < self.pounces_total {
            if let Some(off) = self.bubble_in_reach() {
                if rand::rand_bool(&mut ctx.rng, PAW_BUBBLE_RATE * dt) {
                    self.pounces_done += 1;
                    self.begin_paw(ctx, character, off);
                    return;
                }
            }
        }

        let has_bubbles = !self.bubbles.is_empty();
        if has_bubbles && !self.had_bubbles {
            self.pick_bubble_pose(ctx);
            self.had_bubbles = true;
        } else if !has_bubbles && self.had_bubbles {
            self.pose_id = PoseId::SittingForwardNeutral;
            self.had_bubbles = false;
        } else if has_bubbles {
            self.bubble_pose_timer -= dt;
            if self.bubble_pose_timer <= 0.0 {
                self.pick_bubble_pose(ctx);
            }
        }

        if self.eyes_follow.is_some() && has_bubbles && !self.rejecting {
            if let Some((x, y)) = self.nearest_bubble() {
                self.follow_toy(character, x, y, dt);
            }
        }

        self.pounce_timer -= dt;
        if self.pounce_timer <= 0.0 {
            if !self.rejecting {
                self.pounces_done += 1;
                if let Some(off) = self.bubble_in_reach() {
                    if rand::rand_bool(&mut ctx.rng, PAW_CHANCE) {
                        self.begin_paw(ctx, character, off);
                        return;
                    }
                }
                let target = rand::rand_range_f32(
                    &mut ctx.rng,
                    -WAND_RANGE * 0.7,
                    WAND_RANGE * 0.7,
                );
                self.begin_pounce(target);
                return;
            }
            let (lo, hi) = self.pounce_delay_range();
            self.pounce_timer = rand::rand_range_f32(&mut ctx.rng, lo, hi);
        }
        self.progress_v = self.pounces_done as f32 / self.pounces_total.max(1) as f32;
    }

    fn update_bubbles_recovering(&mut self, ctx: &mut GameContext, dt: f32) {
        if self.phase_timer >= POUNCE_RECOVER_DURATION {
            if self.pounces_done >= self.pounces_total {
                self.phase = Phase::Catching;
                self.phase_timer = 0.0;
            } else {
                let (lo, hi) = self.pounce_delay_range();
                self.pounce_timer = rand::rand_range_f32(&mut ctx.rng, lo, hi);
                self.phase = Phase::Watching;
                self.phase_timer = 0.0;
                if !self.bubbles.is_empty() {
                    self.pick_bubble_pose(ctx);
                    self.had_bubbles = true;
                } else {
                    self.pose_id = PoseId::SittingForwardNeutral;
                    self.had_bubbles = false;
                }
            }
        }
        let _ = dt;
    }

    fn update_bubbles_catching(&mut self, ctx: &mut GameContext, character: &mut Character) {
        if self.phase_timer >= POUNCE_CATCH_DURATION && self.bubbles.is_empty() {
            self.progress_v = 1.0;
            character.play_bursts(&mut ctx.rng, 5);
            self.completed_natural = true;
        }
    }

    fn update_bubbles(&mut self, ctx: &mut GameContext, character: &mut Character, dt: f32) {
        self.update_bubble_particles(&mut ctx.rng, dt, self.play_char_y);

        if matches!(self.phase, Phase::Catching) {
            self.update_bubbles_catching(ctx, character);
            return;
        }

        self.update_toy_physics(
            ctx,
            dt,
            WAND_PUSH_FORCE,
            WAND_MAX_SPEED,
            WAND_FRICTION,
            WAND_BOUNCE_DAMPING,
        );
        if self.toy_vel_x.abs() > 2.0 {
            self.toy_facing_right = self.toy_vel_x > 0.0;
        }

        let speed = self.toy_vel_x.abs();
        if speed >= BUBBLE_SPAWN_SPEED_MIN && self.bubbles.len() < BUBBLE_MAX {
            self.wand_spawn_dist += speed * dt;
            while self.wand_spawn_dist >= BUBBLE_SPAWN_DIST
                && self.bubbles.len() < BUBBLE_MAX
            {
                self.wand_spawn_dist -= BUBBLE_SPAWN_DIST;
                let rng = &mut ctx.rng;
                let vx = rand::rand_range_f32(rng, -BUBBLE_SPAWN_VX, BUBBLE_SPAWN_VX);
                let vy = rand::rand_range_f32(rng, -BUBBLE_SPAWN_VY_UP, BUBBLE_SPAWN_VY_DOWN);
                let drift_target =
                    rand::rand_range_f32(rng, -BUBBLE_WANDER_SPEED, BUBBLE_WANDER_SPEED);
                let drift_timer = rand::rand_range_f32(rng, BUBBLE_WANDER_MIN, BUBBLE_WANDER_MAX);
                let size = rand::rand_range_u32(rng, 0, 1) as u8;
                let wy = (WAND_SCREEN_TOP + BUBBLE_WAND.height as i32 / 2) as f32;
                let _ = self.bubbles.push(Bubble {
                    size,
                    x: self.toy_x,
                    y: wy,
                    vx,
                    vy,
                    drift_target,
                    drift_timer,
                    pop_timer: -1.0,
                });
            }
        }

        match self.phase {
            Phase::Watching => self.update_bubbles_watching(ctx, character, dt),
            Phase::Pouncing => self.update_pounce(ctx, character, dt, false),
            Phase::Recovering => self.update_bubbles_recovering(ctx, dt),
            Phase::Pawing => self.update_bubbles_paw(character),
            _ => {}
        }
    }

    fn play_bonus_table(&self) -> heapless::Vec<(StatId, f32), 10> {
        let mut b: heapless::Vec<(StatId, f32), 10> = heapless::Vec::new();
        let (play, energy, focus, fit, ful, cour) = match self.variant {
            PlayVariant::String => (-8.0, -3.0, -1.0, 1.5, 1.5, 0.4),
            PlayVariant::Feather => (-6.0, -5.0, -1.0, 1.5, 1.5, 0.4),
            PlayVariant::Ball => (-8.0, -4.0, -1.0, 1.5, 1.5, 0.4),
            PlayVariant::FeatherBall => (-8.0, -4.0, -1.0, 1.5, 1.5, 0.4),
            PlayVariant::Mouse => (-8.0, -4.0, -1.0, 1.5, 1.5, 0.4),
            PlayVariant::Hand => (-6.0, -3.0, -1.0, 1.0, 1.0, 0.3),
            PlayVariant::Laser => (-6.0, -3.0, -1.0, 1.5, 1.5, 0.4),
            PlayVariant::Bubbles => (-6.0, -3.0, -1.0, 1.5, 1.5, 0.4),
        };
        // Working out how to catch it is a little mental exercise too.
        let _ = b.push((StatId::Intelligence, PLAY_INTELLIGENCE));
        let _ = b.push((StatId::Playfulness, play));
        let _ = b.push((StatId::Energy, energy));
        let _ = b.push((StatId::Focus, focus));
        let _ = b.push((StatId::Fitness, fit));
        let _ = b.push((StatId::Fulfillment, ful));
        let _ = b.push((StatId::Courage, cour));
        b
    }
}

impl Behavior for PlayingBehavior {
    fn id(&self) -> BehaviorId {
        BehaviorId::Playing
    }
    fn progress(&self) -> f32 {
        self.progress_v.clamp(0.0, 1.0)
    }
    fn pose(&self) -> PoseId {
        self.pose_id
    }
    fn eye_frame_override(&self) -> Option<usize> {
        // Only this pose's eyes track the toy frame by frame; on any other
        // the frames are its blink.
        self.eye_frame.filter(|_| self.pose_id == PoseId::PlayfulForwardWowed)
    }
    fn captures_dpad(&self) -> bool {
        true
    }

    fn enter(&mut self, ctx: &mut GameContext, character: &mut Character) {
        self.refresh_screen_xy(ctx, character);
        self.session_timer = 0.0;
        self.phase_timer = 0.0;
        self.eye_frame = None;
        self.progress_v = 0.0;
        self.completed_natural = false;
        self.bubbles.clear();

        let chance = Self::rejection_chance(ctx);
        self.rejecting = !self.self_initiated && rand::rand_f32(&mut ctx.rng) < chance;
        self.storm = false;

        match self.variant {
            PlayVariant::Ball => {
                self.ball_rotation = 0.0;
                self.start_sliding_toy(ctx, PoseId::PlayfulForwardWowed);
            }
            PlayVariant::FeatherBall => {
                self.ball_rotation = TAIL_ATTACH_START;
                self.str_node_count = TAIL_NODES;
                self.str_seg_lens[..TAIL_NODES - 1].copy_from_slice(&TAIL_SEG_LENS);
                self.str_needs_init = true;
                self.start_sliding_toy(ctx, PoseId::PlayfulForwardWowed);
            }
            PlayVariant::Mouse => {
                self.toy_facing_right = false;
                self.start_sliding_toy(ctx, PoseId::PlayfulForwardWowed);
            }
            PlayVariant::Hand => {
                self.toy_facing_right = false;
                self.toy_anim_dist = 0.0;
                self.start_sliding_toy(ctx, PoseId::PlayfulForwardWowed);
            }
            PlayVariant::Laser => {
                self.laser_base_x = self.play_char_x;
                self.laser_wobble_phase = 0.0;
                self.laser_line_x_top =
                    rand::rand_range_u32(&mut ctx.rng, 20, 108) as i32;
                self.start_sliding_toy(ctx, PoseId::PlayfulForwardWowed);
            }
            PlayVariant::String | PlayVariant::Feather => {
                self.start_string(ctx);
            }
            PlayVariant::Bubbles => {
                self.toy_facing_right = true;
                self.wand_spawn_dist = 0.0;
                self.bubbles.clear();
                self.had_bubbles = false;
                self.bubble_pose_timer = 0.0;
                self.start_sliding_toy(ctx, PoseId::SittingForwardNeutral);
            }
        }

        if self.rejecting {
            (self.pose_id, self.storm) = common::refusal(ctx, REJECTION_POSES);
            log!(Cat, "refuses to play{}", if self.storm { ", and storms off" } else { "" });
            self.rejection_timeout = rand::rand_range_f32(&mut ctx.rng, 10.0, 20.0);
        }
    }

    fn update(
        &mut self,
        ctx: &mut GameContext,
        character: &mut Character,
        dt: f32,
    ) -> BehaviorState {
        self.phase_timer += dt;
        self.session_timer += dt;

        self.refresh_screen_xy(ctx, character);

        if self.rejecting && self.session_timer >= self.rejection_timeout {
            return BehaviorState::Completed;
        }

        // Player-initiated stop. Pre-minimum sessions don't earn bonuses.
        if ctx.input.b_just_pressed {
            log!(Cat, "play stopped by the player after {:.0} s", self.session_timer);
            if self.session_timer < PLAY_MIN_DURATION {
                self.progress_v = 0.0;
            }
            return BehaviorState::Completed;
        }

        match self.variant {
            PlayVariant::Ball => self.update_ball(ctx, character, dt),
            PlayVariant::FeatherBall => self.update_feather_ball(ctx, character, dt),
            PlayVariant::Mouse => self.update_mouse(ctx, character, dt),
            PlayVariant::Hand => self.update_hand(ctx, character, dt),
            PlayVariant::Laser => self.update_laser(ctx, character, dt),
            PlayVariant::String | PlayVariant::Feather => self.update_string(ctx, character, dt),
            PlayVariant::Bubbles => self.update_bubbles(ctx, character, dt),
        }

        if self.completed_natural {
            BehaviorState::Completed
        } else {
            BehaviorState::Running
        }
    }

    fn next(&self, _ctx: &GameContext) -> Option<NextBehavior> {
        if self.rejecting {
            Some(if self.storm { NextBehavior::StormingOff } else { NextBehavior::Meandering })
        } else {
            None
        }
    }

    fn exit(&mut self, ctx: &mut GameContext, completed: bool) {
        if self.rejecting {
            return;
        }
        if completed {
            ctx.milestone_played = true;
        }
        // A full session wears the toy by one. A cut-short one wears it with
        // the same odds as its share of the reward, and solo play scales
        // those odds down, so wear averages out without fractional durability.
        let base = if completed {
            1.0
        } else {
            crate::behavior::partial_reward_scale(self.progress())
        };
        let chance = if self.self_initiated {
            base * SELF_PLAY_WEAR_SCALE
        } else {
            base
        };
        let wear = chance >= 1.0 || (chance > 0.0 && rand::rand_bool(&mut ctx.rng, chance));
        if wear {
            if let Some(tv) = self.variant.to_toy_variant() {
                if let Some(idx) = ctx.find_toy(tv) {
                    let t = &mut ctx.toys[idx];
                    let had = t.durability;
                    t.durability = had.saturating_sub(1);
                    if had == 1 {
                        log!(Cat, "{:?} has worn out", tv);
                    } else {
                        detail!(Cat, "{:?} wears to {}/{}", tv, t.durability, tv.max_durability());
                    }
                }
            }
        }
    }

    fn subject(&self) -> Option<crate::spirit::habits::Subject> {
        self.variant.to_toy_variant().map(crate::spirit::habits::Subject::Toy)
    }

    fn apply_completion_bonus(&self, ctx: &mut GameContext, progress: f32) {
        if self.rejecting {
            return;
        }
        let mut bonus = self.play_bonus_table();

        // apply_location_bonus (does NOT call super, no fav_weather)
        if matches!(
            ctx.last_main_scene,
            SceneId::Outside | SceneId::Treehouse | SceneId::Inside
        ) {
            common::bonus_scale(&mut bonus, StatId::Energy, 0.75);
            common::bonus_scale(&mut bonus, StatId::Playfulness, 0.75);
            common::bonus_add(&mut bonus, StatId::Fitness, 1.0);
        }
        // Loyalty is about the player; batting a toy around alone earns none.
        if !self.self_initiated {
            common::bonus_add(&mut bonus, StatId::Loyalty, 0.5);
        }

        // Favourite / least-favourite toy modifier (after location bonus, before
        // progress scaling).
        let fav_match = ctx
            .fav_toy
            .map(|tv| tv.to_play_variant() == self.variant)
            .unwrap_or(false);
        let least_match = ctx
            .least_fav_toy
            .map(|tv| tv.to_play_variant() == self.variant)
            .unwrap_or(false);
        if fav_match {
            common::bonus_scale(&mut bonus, StatId::Fitness, 1.2);
            common::bonus_scale(&mut bonus, StatId::Fulfillment, 1.2);
            common::bonus_scale(&mut bonus, StatId::Courage, 1.2);
            common::bonus_scale(&mut bonus, StatId::Loyalty, 1.2);
        } else if least_match {
            common::bonus_scale(&mut bonus, StatId::Fitness, 0.85);
            common::bonus_scale(&mut bonus, StatId::Fulfillment, 0.85);
            common::bonus_scale(&mut bonus, StatId::Courage, 0.85);
            common::bonus_scale(&mut bonus, StatId::Loyalty, 0.85);
        }

        for entry in bonus.iter_mut() {
            entry.1 *= progress;
        }
        if self.self_initiated {
            // Batting a toy around alone keeps the cat in some shape, but
            // much less than play with the player.
            common::bonus_scale(&mut bonus, StatId::Fitness, 0.5);
            common::bonus_scale(&mut bonus, StatId::Courage, 0.5);
            common::bonus_scale(&mut bonus, StatId::Fulfillment, 0.5);
            common::bonus_scale(&mut bonus, StatId::Intelligence, 0.5);
            ctx.apply_own(crate::care_memory::CareKind::OwnPlay, &bonus);
        } else {
            ctx.apply_care(crate::care_memory::CareKind::Play, &bonus);
        }
    }

    fn draw(
        &self,
        renderer: &mut Renderer,
        _ctx: &GameContext,
        char_screen: Point,
        mirror_h: bool,
    ) {
        let char_x = char_screen.x;
        let char_y = char_screen.y;
        let _ = mirror_h;

        match self.variant {
            PlayVariant::Ball => self.draw_ball(renderer, char_y),
            PlayVariant::FeatherBall => self.draw_feather_ball(renderer),
            PlayVariant::Mouse => self.draw_mouse(renderer, char_y),
            PlayVariant::Hand => self.draw_hand(renderer, char_y),
            PlayVariant::Laser => self.draw_laser(renderer, char_y),
            PlayVariant::String | PlayVariant::Feather => self.draw_string(renderer),
            PlayVariant::Bubbles => self.draw_bubbles(renderer),
        }

        let _ = char_x;
    }
}

impl PlayingBehavior {
    fn in_visible_phase(&self) -> bool {
        matches!(
            self.phase,
            Phase::Watching | Phase::Pouncing | Phase::Recovering | Phase::Pawing
        )
    }

    fn draw_simple_toy(
        &self,
        renderer: &mut Renderer,
        char_y: i32,
        sprite: &crate::render::Sprite,
        y_off: i32,
        frame: usize,
        mirror_h: bool,
    ) {
        if !self.in_visible_phase() {
            return;
        }
        let tx = self.toy_x as i32 - sprite.width as i32 / 2;
        let ty = char_y - y_off - sprite.height as i32 / 2;
        renderer.draw_sprite(
            sprite,
            Point::new(tx, ty),
            SpriteOpts {
                frame,
                mirror_h,
                ..Default::default()
            },
        );
    }

    fn draw_ball(&self, renderer: &mut Renderer, char_y: i32) {
        let frame = ((self.ball_rotation / 90.0) as usize) % 4;
        self.draw_simple_toy(renderer, char_y, &YARN_BALL, BALL_Y_OFFSET, frame, false);
    }

    /// Draws the rope from `first_node` to its tip as a feather.
    fn draw_feather(&self, renderer: &mut Renderer, first_node: usize) {
        // Feathers on every other pixel of the rasterised tail. Each stamp is
        // snapped onto the x+y-even lattice; a diamond only lights pixels of
        // its centre's parity, so the overlapping feathers always form a clean
        // checkerboard band at any angle, and the dither stays put as the
        // tail moves instead of shimmering.
        let mut count = 0usize;
        let mut last: Option<Point> = None;
        for i in first_node..(self.str_node_count - 1) {
            let a = round_pt(self.str_px[i], self.str_py[i]);
            let b = round_pt(self.str_px[i + 1], self.str_py[i + 1]);
            for p in Line::new(a, b).points() {
                // Joints are shared by both segments; count them once.
                if last == Some(p) {
                    continue;
                }
                last = Some(p);
                count += 1;
                if count % FEATHER_SPACING != 1 {
                    continue;
                }
                let cx = p.x + (p.x + p.y).rem_euclid(2);
                for (ox, oy) in FEATHER_DIAMOND {
                    renderer.draw_pixel(Point::new(cx + ox, p.y + oy), true);
                }
            }
        }
    }

    fn draw_feather_ball(&self, renderer: &mut Renderer) {
        if !self.in_visible_phase() || self.str_needs_init {
            return;
        }

        // Plain stem from the rim to the first feather.
        renderer.draw_line(
            round_pt(self.str_px[0], self.str_py[0]),
            round_pt(self.str_px[1], self.str_py[1]),
        );

        self.draw_feather(renderer, 1);

        // Ball on top: black disc masks any tail behind it, then the outline.
        let (cx, cy) = self.fball_center();
        let c = round_pt(cx, cy);
        renderer.draw_circle_filled_color(c, FBALL_RADIUS, false);
        renderer.draw_circle_outline(c, FBALL_RADIUS);
    }

    fn draw_mouse(&self, renderer: &mut Renderer, char_y: i32) {
        self.draw_simple_toy(
            renderer,
            char_y,
            &MOUSE_TOY,
            MOUSE_Y_OFFSET,
            0,
            self.toy_facing_right,
        );
    }

    fn draw_hand(&self, renderer: &mut Renderer, char_y: i32) {
        let frame = (self.toy_anim_dist / HAND_ANIM_STEP) as usize % 2;
        self.draw_simple_toy(
            renderer,
            char_y,
            &HAND_SCRATCH,
            HAND_Y_OFFSET,
            frame,
            self.toy_facing_right,
        );
    }

    fn draw_laser(&self, renderer: &mut Renderer, char_y: i32) {
        if !self.in_visible_phase() {
            return;
        }
        let dot_x = self.toy_x as i32;
        let dot_y = char_y - LASER_Y_OFFSET;
        renderer.draw_line(
            Point::new(self.laser_line_x_top, LASER_LINE_TOP_Y),
            Point::new(dot_x, dot_y),
        );
        renderer.draw_circle_filled(Point::new(dot_x, dot_y), LASER_DOT_RADIUS);
    }

    fn draw_string(&self, renderer: &mut Renderer) {
        if !self.in_visible_phase() || self.str_needs_init {
            return;
        }
        let n = self.str_node_count;
        if matches!(self.variant, PlayVariant::Feather) {
            // The last two segments are the feather, so it bends in the middle.
            let feather_start = n - 3;
            for i in 0..feather_start {
                renderer.draw_line(
                    round_pt(self.str_px[i], self.str_py[i]),
                    round_pt(self.str_px[i + 1], self.str_py[i + 1]),
                );
            }
            self.draw_feather(renderer, feather_start);
        } else {
            for i in 0..(n - 1) {
                renderer.draw_line(
                    Point::new(self.str_px[i] as i32, self.str_py[i] as i32),
                    Point::new(self.str_px[i + 1] as i32, self.str_py[i + 1] as i32),
                );
            }
            let tx = self.str_px[n - 1] as i32;
            let ty = self.str_py[n - 1] as i32;
            renderer.draw_circle_filled(Point::new(tx, ty), 1);
        }
    }

    fn draw_bubbles(&self, renderer: &mut Renderer) {
        if !matches!(
            self.phase,
            Phase::Watching
                | Phase::Pouncing
                | Phase::Recovering
                | Phase::Catching
                | Phase::Pawing
        ) {
            return;
        }

        if !matches!(self.phase, Phase::Catching) {
            let wx = self.toy_x as i32 - BUBBLE_WAND.width as i32 / 2;
            renderer.draw_sprite(
                &BUBBLE_WAND,
                Point::new(wx, WAND_SCREEN_TOP),
                SpriteOpts {
                    mirror_h: !self.toy_facing_right,
                    ..Default::default()
                },
            );
        }

        let pw = BUBBLE_POP.width as i32 / 2;
        let ph = BUBBLE_POP.height as i32 / 2;
        for b in &self.bubbles {
            let bx = b.x as i32;
            let by = b.y as i32;
            if b.pop_timer < 0.0 {
                if b.size == 0 {
                    renderer.draw_sprite(&BUBBLE1, Point::new(bx - 3, by - 3), SpriteOpts::default());
                } else {
                    renderer.draw_sprite(&BUBBLE2, Point::new(bx - 4, by - 4), SpriteOpts::default());
                }
            } else {
                let frame = ((b.pop_timer * BUBBLE_POP_FPS) as usize).min(3);
                renderer.draw_sprite(
                    &BUBBLE_POP,
                    Point::new(bx - pw, by - ph),
                    SpriteOpts {
                        frame,
                        ..Default::default()
                    },
                );
            }
        }
    }
}
