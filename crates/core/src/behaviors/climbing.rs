//! Hopping up onto furniture and back down.
//!
//! A scene lists its raised spots in `ctx.perches`. Before a settled
//! behavior (sleeping, grooming, ...) the manager sometimes sends the cat up
//! one first; before anything that moves around, it brings the cat back
//! down. While the cat is up there `ctx.perch` is set and the location scene
//! pins it to the furniture every frame, so it stays put as the layers
//! scroll at their own parallax speeds.

use crate::{
    assets::character::PoseId,
    behavior::{Behavior, BehaviorId, BehaviorState},
    behaviors::common,
    context::GameContext,
    entities::character::Character,
    environment::{foreground_x, Layer},
    rand,
};

/// A raised spot the cat can sit on.
#[derive(Clone, Copy)]
pub struct Perch {
    /// The layer the furniture is drawn in.
    pub layer: Layer,
    /// Where the cat may sit, in that layer's world x.
    pub x_min: i32,
    pub x_max: i32,
    /// The cat's `pos.y` when sitting on top.
    pub top_y: i32,
    /// A chair with its back on the right, only big enough for a cat curled
    /// up facing left with its tail in: just for sleeping in.
    pub snug: bool,
    /// How much further right the cat lies down when facing left, so that its
    /// head and paws don't hang off the left end of something small.
    pub lie_dx: i32,
}

impl Perch {
    /// The foreground world-x that's on screen at the same spot as `x` on
    /// this perch's layer.
    pub fn fg_x(&self, x: i32, camera_x: i32) -> i32 {
        foreground_x(x, self.layer, camera_x)
    }

    /// `fg_x` of a cat sitting at `x`, or lying there, in `pose`.
    pub fn cat_fg_x(&self, x: i32, pose: PoseId, mirror_h: bool, camera_x: i32) -> i32 {
        let dx = if pose.lies_down() && !mirror_h { self.lie_dx } else { 0 };
        self.fg_x(x + dx, camera_x)
    }
}

/// Where the cat is sitting while up on a perch.
#[derive(Clone, Copy)]
pub struct Perched {
    pub idx: u8,
    /// In the perch's layer.
    pub x: i32,
    /// The cat's `pos.y` back on the floor.
    pub floor_y: i32,
}

/// Behaviors that keep still enough to happen up on the furniture. Anything
/// else hops down first.
pub fn perch_safe(id: BehaviorId) -> bool {
    matches!(
        id,
        BehaviorId::Idle
            | BehaviorId::Sleeping
            | BehaviorId::Napping
            | BehaviorId::Stretching
            | BehaviorId::Kneading
            | BehaviorId::Lounging
            | BehaviorId::Observing
            | BehaviorId::Chattering
            | BehaviorId::Vocalizing
            | BehaviorId::SelfGrooming
            | BehaviorId::BeingGroomed
            | BehaviorId::Sulking
            | BehaviorId::Affection
            | BehaviorId::Attention
            | BehaviorId::Startled
            | BehaviorId::Hearing
            | BehaviorId::Training
            | BehaviorId::Climbing
            | BehaviorId::Bewitched
            | BehaviorId::Yawning
            | BehaviorId::LookingUp
            | BehaviorId::Crying
    )
}

/// Of those, the ones for a snug perch: rest, and what the player does
/// with it. The cat hops down for anything it needs room for.
pub fn snug_safe(id: BehaviorId) -> bool {
    matches!(
        id,
        BehaviorId::Sleeping
            | BehaviorId::Napping
            | BehaviorId::Yawning
            | BehaviorId::BeingGroomed
            | BehaviorId::Affection
            | BehaviorId::Attention
            | BehaviorId::Hearing
            | BehaviorId::Climbing
    )
}

/// `pose` as it fits on a snug perch: curled up, or sitting side on with the
/// tail in. Poses with no such version become the nearest one in feeling.
pub fn snug_pose(pose: PoseId) -> PoseId {
    use PoseId::*;
    if let Some(wrapped) = pose.tail_wrapped() {
        return wrapped;
    }
    match pose {
        SleepingSideCurled
        | SittingSideNeutralWrapped
        | SittingSideNeutral2Wrapped
        | SittingSideStareWrapped
        | SittingSideUpWrapped
        | SittingSideUpAheadWrapped
        | SittingSideDownWrapped
        | SittingSideDownAheadWrapped
        | SittingSideDownBackWrapped
        | SittingSideNeutralAheadWrapped
        | SittingSideNeutralBackWrapped
        | SittingSideLookingDownAheadWrapped
        | SittingSideLookingDownBackWrapped
        | SittingSideLowWrapped
        | SittingSideLowAheadWrapped
        | SittingSideLowBackWrapped
        | SittingSideLookingDown2Wrapped
        | SittingSideHappyWrapped
        | SittingSideAloofWrapped
        | SittingSideAloofAheadWrapped
        | SittingSideAloofBackWrapped
        | SittingSideLookingDownWrapped
        | SittingSideDrowsyWrapped
        | SittingSideYawnOpenWrapped
        | SittingSideYawnWideWrapped => pose,
        SleepingSideSploot | SleepingSideModest | SleepingSideCrossed => SleepingSideCurled,
        // The big front-on yawn.
        YellingForwardLiftAndYell => SittingSideYawnWideWrapped,
        SittingSillySideHappy | LayingSideHappy | LayingSideContent | LayingSideBliss => SittingSideHappyWrapped,
        SittingSillySideAloof | LayingSideAnnoyed | LayingSideBored | LayingSideSulking | LayingSideAngry
        | StandingSideAnnoyed | SittingSideIrked | SittingSillySideIrked | StandingSideIrked | LayingSideIrked => {
            SittingSideAloofWrapped
        }
        SittingSillySideNeutral2 | StandingSideNeutral2 | LayingSideNeutral3 => SittingSideNeutral2Wrapped,
        LeaningForwardSideNeutral2 | StandingSideNeutralLookingDown2 => SittingSideLookingDown2Wrapped,
        LeaningForwardSideNeutral | StandingSideNeutralLookingDown | SittingLickingSideLickingLeg => {
            SittingSideLookingDownWrapped
        }
        _ => SittingSideNeutralWrapped,
    }
}

/// Whether the cat is up on a snug perch.
pub fn is_snug(ctx: &GameContext) -> bool {
    ctx.perch.and_then(|at| ctx.perches.get(at.idx as usize)).is_some_and(|p| p.snug)
}

/// Whether the cat may hop up on `p` for `id`.
pub fn perch_suits(p: &Perch, id: BehaviorId) -> bool {
    !p.snug || matches!(id, BehaviorId::Sleeping | BehaviorId::Napping)
}

/// Chance the cat hops up somewhere before starting `id`.
pub fn climb_chance(id: BehaviorId) -> f32 {
    match id {
        BehaviorId::Sleeping | BehaviorId::Napping => 0.5,
        BehaviorId::Lounging | BehaviorId::Kneading => 0.4,
        BehaviorId::SelfGrooming => 0.35,
        BehaviorId::Observing => 0.25,
        BehaviorId::Idle => 0.15,
        _ => 0.0,
    }
}

const WALK_SPEED: f32 = 16.0;
/// How far short of the spot the cat stops before hopping up, and how far
/// out it lands hopping down.
const HOP_DX: i32 = 12;
const CROUCH_TIME: f32 = 0.4;
/// Chance it eyes the spot up before hopping up, and for how long.
const LOOK_CHANCE: f32 = 0.5;
const LOOK_MIN: f32 = 0.8;
const LOOK_MAX: f32 = 1.5;
const JUMP_TIME: f32 = 0.45;

#[derive(Clone, Copy, PartialEq)]
enum Phase {
    Walk,
    /// Looking up at the spot.
    Look,
    Crouch,
    Jump,
    Done,
}

pub struct ClimbingBehavior {
    up: bool,
    phase: Phase,
    t: f32,
    pose_id: PoseId,
    walker_accum: f32,
    /// Going up: the perch and the spot on it.
    target: (u8, i32),
    floor_y: i32,
    from: (i32, i32),
    /// Going down: where the cat lands, in foreground world-x.
    land_x: i32,
    /// How long this look up lasts.
    look_time: f32,
}

impl ClimbingBehavior {
    pub fn new(up: bool) -> Self {
        Self {
            up,
            phase: Phase::Done,
            t: 0.0,
            pose_id: PoseId::SittingSideNeutral,
            walker_accum: 0.0,
            target: (0, 0),
            floor_y: 0,
            from: (0, 0),
            land_x: 0,
            look_time: LOOK_MIN,
        }
    }

    fn perched(&self) -> Perched {
        Perched { idx: self.target.0, x: self.target.1, floor_y: self.floor_y }
    }
}

impl Behavior for ClimbingBehavior {
    fn id(&self) -> BehaviorId {
        BehaviorId::Climbing
    }

    fn progress(&self) -> f32 {
        0.5
    }

    fn pose(&self) -> PoseId {
        self.pose_id
    }

    fn enter(&mut self, ctx: &mut GameContext, character: &mut Character) {
        self.t = 0.0;
        if self.up {
            if ctx.perch.is_some() || ctx.perches.is_empty() {
                return;
            }
            let (perches, id) = (ctx.perches, ctx.climb_for);
            let suits = |p: &Perch| perch_suits(p, id);
            let n = perches.iter().filter(|p| suits(p)).count() as u32;
            if n == 0 {
                return;
            }
            let pick = rand::rand_range_u32(&mut ctx.rng, 0, n - 1) as usize;
            let Some((idx, &p)) = perches.iter().enumerate().filter(|(_, p)| suits(p)).nth(pick) else {
                return;
            };
            let x = p.x_min + rand::rand_range_u32(&mut ctx.rng, 0, (p.x_max - p.x_min) as u32) as i32;
            self.target = (idx as u8, x);
            self.floor_y = character.pos.y;
            self.phase = Phase::Walk;
            self.pose_id = PoseId::WalkingSideNeutral;
        } else if let Some(at) = ctx.perch {
            self.target = (at.idx, at.x);
            self.floor_y = at.floor_y;
            // Hop down the way the cat is facing, unless that's into a wall.
            // From where it sits, which may not be where it was lying.
            let x = ctx.perches.get(at.idx as usize).map_or(character.pos.x, |p| p.fg_x(at.x, ctx.scene_camera_x));
            let dir = if character.mirror_h { 1 } else { -1 };
            let land = |d: i32| (x + d * HOP_DX).clamp(ctx.scene_x_min, ctx.scene_x_max);
            self.land_x = land(dir);
            if (self.land_x - x).abs() < HOP_DX / 2 {
                self.land_x = land(-dir);
            }
            self.phase = Phase::Crouch;
            self.pose_id = common::vary_down(&mut ctx.rng, PoseId::LeaningForwardSideNeutral);
        }
    }

    fn update(
        &mut self,
        ctx: &mut GameContext,
        character: &mut Character,
        dt: f32,
    ) -> BehaviorState {
        let cam = ctx.scene_camera_x;
        let spot_x = |ctx: &GameContext, target: (u8, i32)| {
            ctx.perches.get(target.0 as usize).map(|p| p.fg_x(target.1, cam))
        };
        match self.phase {
            Phase::Walk => {
                let Some(fx) = spot_x(ctx, self.target) else {
                    return BehaviorState::Completed;
                };
                // Stop a hop short, on whichever side the cat is coming from.
                let side = if character.pos.x <= fx { -1 } else { 1 };
                let goal = (fx + side * HOP_DX).clamp(ctx.scene_x_min, ctx.scene_x_max);
                if (character.pos.x - goal).abs() <= 1 {
                    character.pos.x = goal;
                    if fx != goal {
                        character.mirror_h = fx > goal;
                    }
                    self.t = 0.0;
                    if rand::rand_bool(&mut ctx.rng, LOOK_CHANCE) {
                        self.phase = Phase::Look;
                        self.look_time = rand::rand_range_f32(&mut ctx.rng, LOOK_MIN, LOOK_MAX);
                        self.pose_id = PoseId::StandingSideUpAhead;
                    } else {
                        self.phase = Phase::Crouch;
                        self.pose_id = PoseId::LeaningForwardSidePounce;
                    }
                } else {
                    common::step_walker_to(character, ctx, goal, WALK_SPEED, dt, &mut self.walker_accum);
                    self.pose_id = PoseId::WalkingSideNeutral;
                }
            }
            Phase::Look => {
                self.t += dt;
                if self.t >= self.look_time {
                    self.phase = Phase::Crouch;
                    self.t = 0.0;
                    self.pose_id = PoseId::LeaningForwardSidePounce;
                }
            }
            Phase::Crouch => {
                self.t += dt;
                if self.t >= CROUCH_TIME {
                    self.phase = Phase::Jump;
                    self.t = 0.0;
                    self.from = (character.pos.x, character.pos.y);
                    self.pose_id = PoseId::RunningSideNeutral;
                    if !self.up {
                        ctx.perch = None;
                        character.mirror_h = self.land_x > character.pos.x;
                    }
                }
            }
            Phase::Jump => {
                self.t += dt;
                let s = (self.t / JUMP_TIME).min(1.0);
                let (tx, ty) = if self.up {
                    let Some(fx) = spot_x(ctx, self.target) else {
                        return BehaviorState::Completed;
                    };
                    (fx, ctx.perches[self.target.0 as usize].top_y)
                } else {
                    (self.land_x, self.floor_y)
                };
                let (x0, y0) = self.from;
                // A taller arc for the hop up than the drop down.
                let arc = if self.up { 6.0 + (y0 - ty).max(0) as f32 * 0.35 } else { 4.0 };
                character.pos.x = x0 + ((tx - x0) as f32 * s) as i32;
                character.pos.y = y0 + ((ty - y0) as f32 * s - 4.0 * arc * s * (1.0 - s)) as i32;
                if s >= 1.0 {
                    if self.up {
                        ctx.perch = Some(self.perched());
                    }
                    character.pos.y = ty;
                    self.phase = Phase::Done;
                    self.pose_id = PoseId::SittingSideNeutral;
                }
            }
            Phase::Done => return BehaviorState::Completed,
        }
        BehaviorState::Running
    }

    fn exit(&mut self, ctx: &mut GameContext, completed: bool) {
        // Cut off mid-hop up: finish it, so the cat isn't left in mid-air.
        // A cut-off hop down is put back on the floor by the location scene.
        if !completed && self.up && self.phase == Phase::Jump {
            ctx.perch = Some(self.perched());
        }
    }
}
