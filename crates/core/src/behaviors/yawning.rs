//! A yawn: the ears go back and the lids droop, the jaw opens, gapes wide
//! with the eyes squeezed shut, closes again. The cat yawns in whatever
//! stance it was in (sitting, sitting with its tail wrapped, standing,
//! facing out). Facing out it borrows the vocalizing yell's open mouth,
//! opened and shut more quickly and held wide for longer.
//! It comes after waking (then a stretch), sometimes after a stretch, and
//! on its own when the cat is tired or it's late; that last kind can lead
//! into bed or a stretch.

use crate::{
    assets::character::{
        PoseId, BODY_FRONT_SITTING, BODY_SIDE_SITTING, BODY_SIDE_STANDING, TAIL_WRAP,
    },
    behavior::{Behavior, BehaviorId, BehaviorState, NextBehavior, YawnThen},
    behaviors::{common, SleepingBehavior},
    context::GameContext,
    entities::character::Character,
    rand,
};

/// How often waking from a sleep or a nap brings a yawn before the stretch.
pub const WAKE_YAWN_CHANCE: f32 = 0.6;

/// Below this energy a cat may yawn at any hour.
const TIRED_ENERGY: f32 = 40.0;

/// From this hour until `LATE_UNTIL` a cat may yawn however rested it is.
const LATE_FROM: u8 = 22;
const LATE_UNTIL: u8 = 5;

/// How often a cat getting up from lying down yawns facing out.
const FRONT_CHANCE: f32 = 0.35;

/// The yell's eyes (`EYES_FRONT_YELL`), which carry its mouth: shut, the
/// jaw opening over three frames, wide, and closing over three.
const FRONT_SHUT: usize = 0;
const FRONT_OPENING: [usize; 3] = [1, 2, 3];
const FRONT_WIDE: usize = 4;
const FRONT_CLOSING: [usize; 3] = [5, 6, 7];

#[derive(Clone, Copy, PartialEq, Eq)]
enum Stance {
    Sit,
    SitWrapped,
    Stand,
    Front,
}

impl Stance {
    /// The drowsy lead-in, jaw part open, and wide open.
    fn poses(self) -> [PoseId; 3] {
        match self {
            Stance::Sit => [
                PoseId::SittingSideDrowsy,
                PoseId::SittingSideYawnOpen,
                PoseId::SittingSideYawnWide,
            ],
            Stance::SitWrapped => [
                PoseId::SittingSideDrowsyWrapped,
                PoseId::SittingSideYawnOpenWrapped,
                PoseId::SittingSideYawnWideWrapped,
            ],
            Stance::Stand => [
                PoseId::StandingSideDrowsy,
                PoseId::StandingSideYawnOpen,
                PoseId::StandingSideYawnWide,
            ],
            // One pose throughout; the steps pick its eye frames.
            Stance::Front => [PoseId::YellingForwardLiftAndYell; 3],
        }
    }

    /// Where it settles once the yawn is over.
    fn settled(self) -> PoseId {
        match self {
            Stance::Sit => PoseId::SittingSideNeutral,
            Stance::SitWrapped => PoseId::SittingSideNeutralWrapped,
            Stance::Stand => PoseId::StandingSideNeutral,
            Stance::Front => PoseId::SittingForwardNeutral,
        }
    }
}

/// The yawn's steps, in order.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Step {
    Drowsy,
    Opening,
    Wide,
    Closing,
    Drowsing,
    Settling,
}

impl Step {
    fn next(self) -> Option<Step> {
        match self {
            Step::Drowsy => Some(Step::Opening),
            Step::Opening => Some(Step::Wide),
            Step::Wide => Some(Step::Closing),
            Step::Closing => Some(Step::Drowsing),
            Step::Drowsing => Some(Step::Settling),
            Step::Settling => None,
        }
    }

    /// How long the step lasts, in seconds.
    fn duration(self, rng: &mut u32) -> f32 {
        let (lo, hi) = match self {
            Step::Drowsy => (0.5, 1.0),
            Step::Opening | Step::Closing => (0.25, 0.4),
            Step::Wide => (1.2, 2.5),
            Step::Drowsing => (0.6, 1.2),
            Step::Settling => (1.0, 2.0),
        };
        rand::rand_range_f32(rng, lo, hi)
    }
}

pub struct YawningBehavior {
    then: YawnThen,
    stance: Stance,
    step: Step,
    step_timer: f32,
    step_duration: f32,
}

impl YawningBehavior {
    pub fn new(then: YawnThen) -> Self {
        Self {
            then,
            stance: Stance::Sit,
            step: Step::Drowsy,
            step_timer: 0.0,
            step_duration: 1.0,
        }
    }

    fn late(ctx: &GameContext) -> bool {
        ctx.time_hours >= LATE_FROM || ctx.time_hours < LATE_UNTIL
    }

    pub fn can_trigger(ctx: &GameContext) -> bool {
        (ctx.energy < TIRED_ENERGY || Self::late(ctx))
            && ctx.recent_index(BehaviorId::Yawning).is_none()
            && ctx.sickness < 8.0
    }

    pub fn priority(ctx: &GameContext, rng: &mut u32) -> u32 {
        let lo = ctx.energy * 0.5;
        let hi = (ctx.energy * 1.5).max(lo + 10.0);
        let mut p = rand::rand_range_f32(rng, lo, hi);
        if Self::late(ctx) {
            p *= 0.6;
        }
        p.max(0.0) as u32
    }
}

impl Behavior for YawningBehavior {
    fn id(&self) -> BehaviorId {
        BehaviorId::Yawning
    }

    fn progress(&self) -> f32 {
        match self.step {
            Step::Drowsy => 0.0,
            Step::Opening => 0.25,
            Step::Wide => 0.5,
            Step::Closing => 0.75,
            Step::Drowsing | Step::Settling => 1.0,
        }
    }

    fn pose(&self) -> PoseId {
        let [drowsy, open, wide] = self.stance.poses();
        match self.step {
            Step::Drowsy | Step::Drowsing => drowsy,
            Step::Opening | Step::Closing => open,
            Step::Wide => wide,
            Step::Settling => self.stance.settled(),
        }
    }

    fn eye_frame_override(&self) -> Option<usize> {
        if self.stance != Stance::Front {
            return None;
        }
        let third = |frames: [usize; 3]| {
            let i = (3.0 * self.step_timer / self.step_duration) as usize;
            frames[i.min(2)]
        };
        match self.step {
            Step::Drowsy | Step::Drowsing => Some(FRONT_SHUT),
            Step::Opening => Some(third(FRONT_OPENING)),
            Step::Wide => Some(FRONT_WIDE),
            Step::Closing => Some(third(FRONT_CLOSING)),
            Step::Settling => None,
        }
    }

    fn enter(&mut self, ctx: &mut GameContext, character: &mut Character) {
        let current = character.pose_id.data();
        self.stance = if core::ptr::eq(current.body, &BODY_SIDE_STANDING) {
            Stance::Stand
        } else if core::ptr::eq(current.tail, &TAIL_WRAP) {
            Stance::SitWrapped
        } else if core::ptr::eq(current.body, &BODY_SIDE_SITTING) {
            Stance::Sit
        } else if core::ptr::eq(current.body, &BODY_FRONT_SITTING) {
            Stance::Front
        } else if rand::rand_bool(&mut ctx.rng, FRONT_CHANCE) {
            Stance::Front
        } else {
            // Sitting up from something else: lying down after a sleep or
            // a nap, and so on.
            match common::maybe_wrap_tail(&mut ctx.rng, PoseId::SittingSideDrowsy) {
                PoseId::SittingSideDrowsyWrapped => Stance::SitWrapped,
                _ => Stance::Sit,
            }
        };
        self.step = Step::Drowsy;
        self.step_timer = 0.0;
        self.step_duration = self.step.duration(&mut ctx.rng);
    }

    fn update(&mut self, ctx: &mut GameContext, _: &mut Character, dt: f32) -> BehaviorState {
        self.step_timer += dt;
        if self.step_timer < self.step_duration {
            return BehaviorState::Running;
        }
        match self.step.next() {
            Some(step) => {
                self.step = step;
                self.step_timer = 0.0;
                self.step_duration = step.duration(&mut ctx.rng);
                BehaviorState::Running
            }
            None => BehaviorState::Completed,
        }
    }

    fn next(&self, ctx: &GameContext) -> Option<NextBehavior> {
        match self.then {
            YawnThen::Stretch => Some(NextBehavior::Stretching),
            YawnThen::Nothing => None,
            YawnThen::Auto => {
                let mut rng = ctx.rng;
                let roll = rand::rand_f32(&mut rng);
                if SleepingBehavior::can_trigger(ctx) && roll < 0.35 {
                    Some(NextBehavior::Sleeping)
                } else if rand::rand_f32(&mut rng) < 0.25 {
                    Some(NextBehavior::Stretching)
                } else {
                    None
                }
            }
        }
    }
}
