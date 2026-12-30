//! Crying: for a cat in real misery, and only then. Meant to hit hard, so
//! it has to be rare and its reason plain. A cat somebody looks after never
//! gets here, not even after a missed day (`why`).
//!
//! It cries quietly, and one that's worse off may break down sobbing for a
//! while in the middle. A thought bubble shows what's wrong. Any care stops
//! it, and it doesn't cry again for a good while after (`COMFORT_FADES`).
//! A cat that's comforted mid-cry never refuses (`GameContext::was_crying`).
//!
//! It follows on from a finished idle or sulk, or greets a player waking the
//! screen ([`maybe_cry`]). It's never picked on its own.

use embedded_graphics::prelude::Point;

use crate::{
    assets::character::PoseId,
    behavior::{Behavior, BehaviorId, BehaviorState, NextBehavior},
    care_memory::CareKind,
    context::GameContext,
    entities::character::Character,
    rand,
    render::Renderer,
    ui::bubble::{self, BubbleIcon},
};

/// Starving: nothing in its belly, and ill from it. Hunger alone takes about
/// two and a half days without a meal to make a cat this sick; a missed day
/// gets to about 2.
const STARVING_FULLNESS: f32 = 5.0;
const STARVING_SICKNESS: f32 = 7.0;
/// Unloved: nobody has petted it or played with it for a week and a half or
/// more, even if somebody fills the bowl. A new cat starts at 50.
const UNLOVED_AFFECTION: f32 = 12.0;
const UNLOVED_FULFILLMENT: f32 = 15.0;
/// Left ill in its own filth, by somebody it doesn't much love.
const WRETCHED_SICKNESS: f32 = 8.0;
const WRETCHED_CLEANLINESS: f32 = 15.0;
const WRETCHED_AFFECTION: f32 = 40.0;

/// Even worse than that: it may break down sobbing.
const DESPERATE_FULLNESS: f32 = 1.0;
const DESPERATE_SICKNESS: f32 = 9.0;
const DESPERATE_AFFECTION: f32 = 6.0;
const SOB_CHANCE: f32 = 0.6;

/// How far any one kind of care has to have faded (`CareMemory::freshness`)
/// before it may cry: about an hour and a half.
const COMFORT_FADES: f32 = 0.3;

/// Chance a finished idle or sulk turns into this, and that it's how the cat
/// meets a player waking the screen.
const CRY_CHANCE: f32 = 0.2;
const GREET_CHANCE: f32 = 0.5;

/// Too ill to sit up.
const LIES_DOWN_SICKNESS: f32 = 5.0;

/// Crying quietly, and the same pose sobbing.
type Tears = (PoseId, PoseId);
const SITTING: &[Tears] = &[
    (PoseId::SittingSideCrying, PoseId::SittingSideSobbing),
    (PoseId::SittingSideCryingWrapped, PoseId::SittingSideSobbingWrapped),
    (PoseId::SittingSideCryingEarsBack, PoseId::SittingSideSobbingEarsBack),
];
const LAYING: &[Tears] = &[
    (PoseId::LayingSideCrying, PoseId::LayingSideSobbing),
    (PoseId::LayingSideCryingHeadDown, PoseId::LayingSideSobbingHeadDown),
];

const BUBBLE_SECS: f32 = 3.5;

/// What has the cat in tears, if anything has.
fn why(ctx: &GameContext) -> Option<BubbleIcon> {
    if ctx.fullness <= STARVING_FULLNESS && ctx.sickness >= STARVING_SICKNESS {
        Some(BubbleIcon::Hunger)
    } else if ctx.affection < UNLOVED_AFFECTION && ctx.fulfillment < UNLOVED_FULFILLMENT {
        Some(BubbleIcon::Lonely)
    } else if ctx.sickness >= WRETCHED_SICKNESS
        && ctx.cleanliness < WRETCHED_CLEANLINESS
        && ctx.affection < WRETCHED_AFFECTION
    {
        Some(BubbleIcon::Discomfort)
    } else {
        None
    }
}

fn desperate(ctx: &GameContext) -> bool {
    (ctx.fullness <= DESPERATE_FULLNESS && ctx.sickness >= DESPERATE_SICKNESS)
        || ctx.affection < DESPERATE_AFFECTION
}

/// Whether anybody has done anything for it lately.
fn comforted(ctx: &GameContext) -> bool {
    [
        CareKind::Feed,
        CareKind::Affection,
        CareKind::Groom,
        CareKind::Play,
        CareKind::Train,
        CareKind::Attention,
        CareKind::Vacation,
        CareKind::Vet,
    ]
    .into_iter()
    .any(|k| ctx.care.freshness(k) < COMFORT_FADES)
}

fn cries(ctx: &GameContext, chance: f32) -> Option<NextBehavior> {
    if why(ctx).is_none()
        || comforted(ctx)
        || ctx.on_vacation
        || ctx.visit.is_some()
        || ctx.recent_index(BehaviorId::Crying).is_some()
    {
        return None;
    }
    // A stream of its own, so it doesn't roll the same as what else might
    // follow.
    let mut rng = ctx.rng ^ 0x7EA2_5D0F;
    rand::rand_bool(&mut rng, chance).then_some(NextBehavior::Crying)
}

/// Whether the cat, done idling or sulking, starts to cry.
pub fn maybe_cry(ctx: &GameContext) -> Option<NextBehavior> {
    cries(ctx, CRY_CHANCE)
}

/// Whether the player waking the screen finds it in tears.
pub fn greet_crying(ctx: &GameContext) -> Option<NextBehavior> {
    cries(ctx, GREET_CHANCE)
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Phase {
    /// Hanging its head.
    Settling,
    Crying,
    Sobbing,
    /// Crying itself out.
    Easing,
    Spent,
}

pub struct CryingBehavior {
    phase: Phase,
    timer: f32,
    /// How long each phase lasts, by `Phase`. No sobbing: 0.
    secs: [f32; 5],
    laying: bool,
    pose: Tears,
    cause: BubbleIcon,
}

impl CryingBehavior {
    pub fn new() -> Self {
        Self {
            phase: Phase::Settling,
            timer: 0.0,
            secs: [0.0; 5],
            laying: false,
            pose: SITTING[0],
            cause: BubbleIcon::Lonely,
        }
    }
}

impl Behavior for CryingBehavior {
    fn id(&self) -> BehaviorId {
        BehaviorId::Crying
    }

    fn progress(&self) -> f32 {
        let done: f32 = self.secs[..self.phase as usize].iter().sum();
        let total: f32 = self.secs.iter().sum();
        ((done + self.timer) / total.max(1.0)).clamp(0.0, 1.0)
    }

    fn pose(&self) -> PoseId {
        match (self.phase, self.laying) {
            (Phase::Settling | Phase::Spent, false) => PoseId::SittingSideLookingDown,
            (Phase::Settling | Phase::Spent, true) => PoseId::LayingSideSulking,
            (Phase::Sobbing, _) => self.pose.1,
            _ => self.pose.0,
        }
    }

    fn enter(&mut self, ctx: &mut GameContext, _: &mut Character) {
        self.phase = Phase::Settling;
        self.timer = 0.0;
        self.laying = ctx.sickness >= LIES_DOWN_SICKNESS || rand::rand_bool(&mut ctx.rng, 0.5);
        let poses = if self.laying { LAYING } else { SITTING };
        self.pose = poses[rand::rand_range_u32(&mut ctx.rng, 0, poses.len() as u32 - 1) as usize];
        // None only from the debug menu.
        self.cause = why(ctx).unwrap_or(BubbleIcon::Lonely);
        let sobs = desperate(ctx) && rand::rand_bool(&mut ctx.rng, SOB_CHANCE);
        let mut secs = |lo, hi| rand::rand_range_f32(&mut ctx.rng, lo, hi);
        self.secs = [
            secs(2.0, 4.0),
            secs(14.0, 26.0),
            if sobs { secs(8.0, 15.0) } else { 0.0 },
            if sobs { secs(8.0, 14.0) } else { 0.0 },
            secs(3.0, 5.0),
        ];
    }

    fn update(&mut self, _: &mut GameContext, _: &mut Character, dt: f32) -> BehaviorState {
        self.timer += dt;
        while self.timer >= self.secs[self.phase as usize] {
            self.timer = 0.0;
            self.phase = match self.phase {
                Phase::Settling => Phase::Crying,
                Phase::Crying => Phase::Sobbing,
                Phase::Sobbing => Phase::Easing,
                Phase::Easing => Phase::Spent,
                Phase::Spent => return BehaviorState::Completed,
            };
        }
        BehaviorState::Running
    }

    fn draw(&self, renderer: &mut Renderer, _: &GameContext, char_screen: Point, mirror_h: bool) {
        // A few seconds in, once it's clear that it's crying.
        let t = self.timer - self.secs[Phase::Crying as usize] * 0.4;
        if self.phase == Phase::Crying && (0.0..BUBBLE_SECS).contains(&t) {
            bubble::draw_above_char(renderer, self.cause, char_screen.x, char_screen.y, t / BUBBLE_SECS, mirror_h);
        }
    }
}
