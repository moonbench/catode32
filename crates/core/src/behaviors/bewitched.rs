//! The witch-moon easter egg. During the last full moon of fall (see
//! [`crate::time_system::witch_moon`]) a cat idling outside or in the
//! treehouse sometimes vanishes in a poof, sits around for a while in its
//! witch costume, and poofs back. It happens more often at night.
//!
//! Chained from [`super::idle::IdleBehavior`] through [`maybe_transform`];
//! never auto-selected. Cut short while in costume, it leaves
//! `ctx.pending_poof` set so the room plays the poof as the cat turns back.

use embedded_graphics::prelude::Point;

use crate::{
    assets::{
        character::PoseId,
        effects::{POOF, POOF_FRAME_DUR},
    },
    behavior::{Behavior, BehaviorId, BehaviorState, NextBehavior},
    behaviors::idle::{idle_bonus, mood, Mood},
    context::GameContext,
    entities::character::Character,
    rand,
    render::{Renderer, SpriteOpts},
    scene::SceneId,
    time_system::witch_moon,
};

/// Chance a finished idle turns into a witch, by day and by night.
const DAY_CHANCE: f32 = 0.15;
const NIGHT_CHANCE: f32 = 0.40;
/// Game minutes from one transformation to the earliest next one, by day
/// and by night (1 game minute is 15 real seconds).
const DAY_COOLDOWN_MIN: u32 = 120;
const NIGHT_COOLDOWN_MIN: u32 = 40;

/// Real seconds spent in costume.
const MIN_WITCH_SECS: f32 = 90.0;
const MAX_WITCH_SECS: f32 = 240.0;
/// Real seconds between costume expressions.
const MIN_POSE_SECS: f32 = 20.0;
const MAX_POSE_SECS: f32 = 45.0;

/// How far into a poof the cat swaps forms: when the cloud is thickest.
const SWAP_AT: f32 = 0.25;

/// Puffs in the cloud as (dx, dy) of each puff's center from the cat's
/// feet, for a cat facing left, bottom first. From there the witch spans
/// about x -24..13 and y -50..0 (the hat), the plain sitting cat about
/// x -14..22 and y -40..0.
const PUFFS: [(i32, i32); 5] = [(-11, -9), (6, -10), (-3, -24), (-12, -38), (3, -41)];
/// Delay between one puff starting and the next.
const PUFF_STAGGER: f32 = 0.07;
/// One whole cloud, from first puff to last puff gone.
pub const POOF_CLOUD_SECS: f32 =
    PUFF_STAGGER * (PUFFS.len() - 1) as f32 + POOF_FRAME_DUR * POOF.frames.len() as f32;

/// Draw the poof cloud `t` seconds in, over a cat whose feet are at
/// `anchor` on screen. False once the cloud is gone.
pub fn draw_poof_cloud(renderer: &mut Renderer, anchor: Point, mirror_h: bool, t: f32) -> bool {
    if t >= POOF_CLOUD_SECS {
        return false;
    }
    for (i, &(dx, dy)) in PUFFS.iter().enumerate() {
        let local = t - i as f32 * PUFF_STAGGER;
        if local < 0.0 {
            continue;
        }
        let frame = (local / POOF_FRAME_DUR) as usize;
        if frame >= POOF.frames.len() {
            continue;
        }
        let dx = if mirror_h { -dx } else { dx };
        let pos = Point::new(
            anchor.x + dx - POOF.width as i32 / 2,
            anchor.y + dy - POOF.height as i32 / 2,
        );
        renderer.draw_sprite(&POOF, pos, SpriteOpts { frame, transparent: true, ..Default::default() });
    }
    true
}

/// The game hour counts as night for the witch moon.
fn is_night(ctx: &GameContext) -> bool {
    !ctx.is_daytime()
}

/// Whether a finished idle should turn into a witch right now.
pub fn maybe_transform(ctx: &GameContext) -> Option<NextBehavior> {
    if !witch_moon(ctx.day_number, ctx.season_offset)
        || !matches!(ctx.last_main_scene, SceneId::Outside | SceneId::Treehouse)
        || ctx.visit.is_some()
        || ctx.sickness >= 2.0
    {
        return None;
    }
    let night = is_night(ctx);
    let cooldown = if night { NIGHT_COOLDOWN_MIN } else { DAY_COOLDOWN_MIN };
    if let Some(last) = ctx.last_witch_minute {
        if ctx.game_minute().saturating_sub(last) < cooldown {
            return None;
        }
    }
    let chance = if night { NIGHT_CHANCE } else { DAY_CHANCE };
    let mut rng = ctx.rng;
    if !rand::rand_bool(&mut rng, chance) {
        return None;
    }
    println!("[Witch moon] Poof!");
    Some(NextBehavior::Bewitched)
}

/// Costume expressions to pick from for each mood.
fn witch_poses(mood: Mood) -> &'static [PoseId] {
    match mood {
        Mood::Happy => &[
            PoseId::CostumeSittingSideWitchHappy,
            PoseId::CostumeSittingSideWitchHappy,
            PoseId::CostumeSittingSideWitch,
        ],
        Mood::Upset => &[
            PoseId::CostumeSittingSideWitchAnnoyed,
            PoseId::CostumeSittingSideWitchAnnoyed,
            PoseId::CostumeSittingSideWitch,
        ],
        Mood::Neutral => &[
            PoseId::CostumeSittingSideWitch,
            PoseId::CostumeSittingSideWitch,
            PoseId::CostumeSittingSideWitch,
            PoseId::CostumeSittingSideWitchHappy,
        ],
    }
}

/// The ordinary pose the cat comes back as: the same sitting shape as the
/// costume, so only the outfit changes under the cloud.
fn plain_pose(mood: Mood) -> PoseId {
    match mood {
        Mood::Happy => PoseId::SittingSideHappy,
        Mood::Upset => PoseId::SittingSideAnnoyed,
        Mood::Neutral => PoseId::SittingSideNeutral,
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Phase {
    PoofIn,
    Witch,
    PoofOut,
}

pub struct BewitchedBehavior {
    phase: Phase,
    /// Seconds into the current phase.
    timer: f32,
    /// The pose shown before the swap in PoofIn, and after it in PoofOut.
    plain: PoseId,
    witch: PoseId,
    witch_secs: f32,
    pose_change_in: f32,
}

impl BewitchedBehavior {
    pub fn new() -> Self {
        Self {
            phase: Phase::PoofIn,
            timer: 0.0,
            plain: PoseId::SittingSideNeutral,
            witch: PoseId::CostumeSittingSideWitch,
            witch_secs: MIN_WITCH_SECS,
            pose_change_in: MIN_POSE_SECS,
        }
    }

    fn pick_witch_pose(&mut self, ctx: &mut GameContext) {
        let pool = witch_poses(mood(ctx));
        let i = rand::rand_range_u32(&mut ctx.rng, 0, pool.len() as u32 - 1) as usize;
        self.witch = pool[i];
    }

    /// The costume is showing.
    fn in_costume(&self) -> bool {
        match self.phase {
            Phase::PoofIn => self.timer >= SWAP_AT,
            Phase::Witch => true,
            Phase::PoofOut => self.timer < SWAP_AT,
        }
    }
}

impl Behavior for BewitchedBehavior {
    fn id(&self) -> BehaviorId {
        BehaviorId::Bewitched
    }

    fn progress(&self) -> f32 {
        match self.phase {
            Phase::PoofIn => 0.0,
            Phase::Witch => (self.timer / self.witch_secs).clamp(0.0, 1.0),
            Phase::PoofOut => 1.0,
        }
    }

    fn pose(&self) -> PoseId {
        if self.in_costume() {
            self.witch
        } else {
            self.plain
        }
    }

    fn enter(&mut self, ctx: &mut GameContext, character: &mut Character) {
        self.phase = Phase::PoofIn;
        self.timer = 0.0;
        self.plain = character.pose_id;
        self.witch_secs = rand::rand_range_f32(&mut ctx.rng, MIN_WITCH_SECS, MAX_WITCH_SECS);
        self.pose_change_in = rand::rand_range_f32(&mut ctx.rng, MIN_POSE_SECS, MAX_POSE_SECS);
        self.pick_witch_pose(ctx);
        ctx.last_witch_minute = Some(ctx.game_minute());
    }

    fn update(
        &mut self,
        ctx: &mut GameContext,
        _character: &mut Character,
        dt: f32,
    ) -> BehaviorState {
        self.timer += dt;
        match self.phase {
            Phase::PoofIn => {
                if self.timer >= POOF_CLOUD_SECS {
                    self.phase = Phase::Witch;
                    self.timer = 0.0;
                }
            }
            Phase::Witch => {
                self.pose_change_in -= dt;
                if self.pose_change_in <= 0.0 {
                    self.pose_change_in =
                        rand::rand_range_f32(&mut ctx.rng, MIN_POSE_SECS, MAX_POSE_SECS);
                    self.pick_witch_pose(ctx);
                }
                if self.timer >= self.witch_secs {
                    self.phase = Phase::PoofOut;
                    self.timer = 0.0;
                    self.plain = plain_pose(mood(ctx));
                }
            }
            Phase::PoofOut => {
                if self.timer >= POOF_CLOUD_SECS {
                    return BehaviorState::Completed;
                }
            }
        }
        BehaviorState::Running
    }

    fn exit(&mut self, ctx: &mut GameContext, completed: bool) {
        // Every phase shows the costume or a cloud, so cut short anywhere
        // the room finishes with a poof rather than snapping back.
        if !completed {
            ctx.pending_poof = true;
        }
    }

    fn apply_completion_bonus(&self, ctx: &mut GameContext, progress: f32) {
        // Time in costume stands in for an ordinary idle.
        idle_bonus(ctx, progress);
    }

    fn draw(&self, renderer: &mut Renderer, _ctx: &GameContext, char_screen: Point, mirror_h: bool) {
        if matches!(self.phase, Phase::PoofIn | Phase::PoofOut) {
            draw_poof_cloud(renderer, char_screen, mirror_h, self.timer);
        }
    }
}
