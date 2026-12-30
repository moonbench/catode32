use embedded_graphics::prelude::Point;

use crate::{
    assets::{
        character::PoseId,
        icons::{EXCLAIM, EXCLAIM_H, EXCLAIM_W},
    },
    behavior::{AttentionVariant, Behavior, BehaviorId, BehaviorState, NextBehavior, PlayerView},
    behaviors::common,
    context::{GameContext, StatId},
    entities::character::Character,
    rand,
    render::{Renderer, SpriteOpts},
    ui::bubble::{self, BubbleIcon},
};

const PHASE1_DURATION: f32 = 1.5;
const PHASE2_DURATION: f32 = 1.5;
const PHASE3_DURATION: f32 = 2.0;
const REJECTION_DURATION: f32 = 5.0;
const REJECTION_STAT_MULTIPLIER: f32 = 0.5;

/// How long the player talks or sings.
const TALK_S: f32 = 4.5;
const SING_S: f32 = 5.0;
/// Things the player says in one talk, and what they may be.
const SAID: usize = 3;
const TOPICS: [BubbleIcon; 7] = [
    BubbleIcon::Heart,
    BubbleIcon::Star,
    BubbleIcon::Paw,
    BubbleIcon::Yarn,
    BubbleIcon::Treat,
    BubbleIcon::Flower,
    BubbleIcon::Home,
];

/// One slow blink of the player's: closing, shut, opening, then open for a
/// bit before the next.
const LIDS_CLOSE_S: f32 = 1.1;
const LIDS_SHUT_S: f32 = 0.5;
const LIDS_OPEN_S: f32 = 1.1;
const LIDS_REST_S: f32 = 0.5;
const LIDS_S: f32 = LIDS_CLOSE_S + LIDS_SHUT_S + LIDS_OPEN_S + LIDS_REST_S;

/// The cat's answer: until when it gazes, half shuts its eyes, keeps them
/// shut, half opens them, and looks again.
const CAT_BLINK: [(f32, usize); 5] =
    [(0.5, EYES_OPEN), (0.85, EYES_HALF), (1.75, EYES_SHUT), (2.1, EYES_HALF), (2.6, EYES_OPEN)];
/// Frames of `EYES_SIDE_STARE` and `EYES_FRONT_STARE`.
const EYES_OPEN: usize = 0;
const EYES_HALF: usize = 1;
const EYES_SHUT: usize = 3;

/// Chance of turning to face the player rather than only looking over.
const FACE_PLAYER: f32 = 0.5;

const EXCLAIM_RISE_DURATION: f32 = 1.0;
const EXCLAIM_RISE_AMOUNT: i32 = 15;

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

#[derive(Clone, Copy, PartialEq, Eq)]
enum Phase {
    /// The player talks, sings or blinks, and the cat attends.
    Listening,
    /// It slow blinks back.
    BlinkingBack,
    Noticing,
    Realizing,
    Happy,
    Rejecting,
}

pub struct AttentionBehavior {
    variant: AttentionVariant,
    phase: Phase,
    phase_timer: f32,
    /// Since the player began, whatever the cat makes of it.
    elapsed: f32,
    /// How long the player goes on.
    player_s: f32,
    said: [BubbleIcon; SAID],
    pose_id: PoseId,
    rejected: bool,
    /// Refused while upset: storms off afterwards (`common::refusal`).
    storm: bool,
}

impl AttentionBehavior {
    pub fn new(variant: AttentionVariant) -> Self {
        Self {
            variant,
            phase: Phase::Noticing,
            phase_timer: 0.0,
            elapsed: 0.0,
            player_s: 0.0,
            said: [BubbleIcon::Note; SAID],
            pose_id: PoseId::SittingSillySideNeutral,
            rejected: false,
            storm: false,
        }
    }

    /// The player speaks (or blinks) to it, rather than catching its ear.
    fn addressed(&self) -> bool {
        matches!(self.variant, AttentionVariant::Talk | AttentionVariant::Sing | AttentionVariant::SlowBlink)
    }

    /// How long a refusal lasts: at least until the player is done.
    fn rejection_s(&self) -> f32 {
        REJECTION_DURATION.max(self.player_s)
    }

    /// Pleased, facing the way it already is.
    fn won_over(&self) -> PoseId {
        match self.pose_id {
            PoseId::SittingForwardOutStare | PoseId::SittingForwardHappy => PoseId::SittingForwardHappy,
            _ => PoseId::SittingSideHappy,
        }
    }

    /// Product-of-deficits rejection chance: each stat below its threshold
    /// shaves away `(1 - deficit)` from the complement.
    fn rejection_chance(ctx: &GameContext) -> f32 {
        let mut complement = 1.0_f32;
        for (val, threshold) in [
            (ctx.affection, 25.0_f32),
            (ctx.comfort, 30.0),
            (ctx.sociability, 25.0),
            (ctx.courage, 20.0),
        ] {
            if val < threshold {
                let deficit = (threshold - val) / threshold;
                complement *= 1.0 - deficit;
            }
        }
        1.0 - complement
    }
}

impl Behavior for AttentionBehavior {
    fn id(&self) -> BehaviorId {
        BehaviorId::Attention
    }
    fn progress(&self) -> f32 {
        match self.phase {
            Phase::Listening => (self.phase_timer / self.player_s).clamp(0.0, 1.0),
            Phase::BlinkingBack => (self.phase_timer / CAT_BLINK[CAT_BLINK.len() - 1].0).clamp(0.0, 1.0),
            Phase::Noticing => (self.phase_timer / PHASE1_DURATION).clamp(0.0, 1.0),
            Phase::Realizing => (self.phase_timer / PHASE2_DURATION).clamp(0.0, 1.0),
            Phase::Happy => (self.phase_timer / PHASE3_DURATION).clamp(0.0, 1.0),
            Phase::Rejecting => (self.phase_timer / self.rejection_s()).clamp(0.0, 1.0),
        }
    }
    fn pose(&self) -> PoseId {
        self.pose_id
    }

    fn enter(&mut self, ctx: &mut GameContext, _: &mut Character) {
        self.elapsed = 0.0;
        self.player_s = match self.variant {
            AttentionVariant::Talk => {
                // Different things each time: a run of a shuffled list.
                let mut topics = TOPICS;
                for i in 0..SAID {
                    let j = rand::rand_range_u32(&mut ctx.rng, i as u32, topics.len() as u32 - 1);
                    topics.swap(i, j as usize);
                }
                self.said.copy_from_slice(&topics[..SAID]);
                TALK_S
            }
            AttentionVariant::Sing => SING_S,
            // Once or twice.
            AttentionVariant::SlowBlink if rand::rand_bool(&mut ctx.rng, 0.5) => LIDS_S,
            AttentionVariant::SlowBlink => 2.0 * LIDS_S,
            AttentionVariant::Psst | AttentionVariant::PointBird => 0.0,
        };
        // It never refuses point_bird.
        self.rejected = !matches!(self.variant, AttentionVariant::PointBird)
            && rand::rand_f32(&mut ctx.rng) < Self::rejection_chance(ctx)
            && !ctx.was_crying;
        self.phase_timer = 0.0;
        self.storm = false;
        if self.rejected {
            self.phase = Phase::Rejecting;
            (self.pose_id, self.storm) = common::refusal(ctx, REJECTION_POSES);
        } else if self.addressed() {
            self.phase = Phase::Listening;
            self.pose_id = if rand::rand_bool(&mut ctx.rng, FACE_PLAYER) {
                PoseId::SittingForwardOutStare
            } else {
                PoseId::SittingSideStare
            };
        } else {
            self.phase = Phase::Noticing;
            self.pose_id = PoseId::SittingSillySideNeutral;
        }
    }

    fn update(
        &mut self,
        ctx: &mut GameContext,
        character: &mut Character,
        dt: f32,
    ) -> BehaviorState {
        self.phase_timer += dt;
        self.elapsed += dt;
        match self.phase {
            Phase::Listening if self.phase_timer >= self.player_s => {
                self.phase_timer = 0.0;
                if self.variant == AttentionVariant::SlowBlink {
                    self.phase = Phase::BlinkingBack;
                } else {
                    self.phase = Phase::Happy;
                    self.pose_id = self.won_over();
                }
            }
            // Won over by the song.
            Phase::Listening
                if self.variant == AttentionVariant::Sing && self.phase_timer >= self.player_s / 2.0 =>
            {
                self.pose_id = self.won_over();
            }
            Phase::BlinkingBack if self.phase_timer >= CAT_BLINK[CAT_BLINK.len() - 1].0 => {
                self.phase = Phase::Happy;
                self.phase_timer = 0.0;
                self.pose_id = self.won_over();
            }
            Phase::Rejecting if self.phase_timer >= self.rejection_s() => {
                return BehaviorState::Completed;
            }
            Phase::Noticing if self.phase_timer >= PHASE1_DURATION => {
                self.phase = Phase::Realizing;
                self.phase_timer = 0.0;
                self.pose_id = PoseId::SittingSillySideAloof;
            }
            Phase::Realizing if self.phase_timer >= PHASE2_DURATION => {
                self.phase = Phase::Happy;
                self.phase_timer = 0.0;
                self.pose_id = PoseId::SittingSillySideHappy;
            }
            Phase::Happy if self.phase_timer >= PHASE3_DURATION => {
                character.play_bursts(&mut ctx.rng, 5);
                return BehaviorState::Completed;
            }
            _ => {}
        }
        BehaviorState::Running
    }

    fn next(&self, ctx: &GameContext) -> Option<NextBehavior> {
        if self.rejected {
            return Some(if self.storm { NextBehavior::StormingOff } else { NextBehavior::Meandering });
        }
        if matches!(self.variant, AttentionVariant::PointBird) {
            let chance = 0.25 * ((ctx.playfulness + ctx.curiosity) / 100.0);
            let mut rng = ctx.rng;
            if rand::rand_f32(&mut rng) < chance {
                return Some(NextBehavior::Chattering);
            }
        }
        None
    }

    fn apply_completion_bonus(&self, ctx: &mut GameContext, progress: f32) {
        let mut bonus: heapless::Vec<(StatId, f32), 10> = heapless::Vec::new();
        match self.variant {
            AttentionVariant::Psst => {
                common::bonus_add(&mut bonus, StatId::Curiosity, 3.0);
                common::bonus_add(&mut bonus, StatId::Playfulness, 1.5);
                common::bonus_add(&mut bonus, StatId::Focus, 3.0);
                common::bonus_add(&mut bonus, StatId::Courage, 0.05);
                common::bonus_add(&mut bonus, StatId::Intelligence, 0.5);
            }
            AttentionVariant::PointBird => {
                common::bonus_add(&mut bonus, StatId::Curiosity, 5.0);
                common::bonus_add(&mut bonus, StatId::Playfulness, 2.5);
                common::bonus_add(&mut bonus, StatId::Focus, 2.0);
                common::bonus_add(&mut bonus, StatId::Courage, 0.05);
                common::bonus_add(&mut bonus, StatId::Intelligence, 0.5);
            }
            // No comfort or playfulness in these: raising either counts as
            // a whole care toward its everyday level (`CARE_LEVELS`).
            AttentionVariant::Talk => {
                common::bonus_add(&mut bonus, StatId::Affection, 2.5);
                common::bonus_add(&mut bonus, StatId::Focus, 2.0);
                common::bonus_add(&mut bonus, StatId::Sociability, 1.5);
                common::bonus_add(&mut bonus, StatId::Curiosity, 1.5);
                common::bonus_add(&mut bonus, StatId::Loyalty, 0.5);
                common::bonus_add(&mut bonus, StatId::Intelligence, 0.3);
            }
            AttentionVariant::Sing => {
                common::bonus_add(&mut bonus, StatId::Affection, 2.5);
                common::bonus_add(&mut bonus, StatId::Serenity, 1.0);
                common::bonus_add(&mut bonus, StatId::Fulfillment, 1.0);
                common::bonus_add(&mut bonus, StatId::Focus, 1.0);
                common::bonus_add(&mut bonus, StatId::Loyalty, 0.5);
            }
            AttentionVariant::SlowBlink => {
                common::bonus_add(&mut bonus, StatId::Affection, 3.0);
                common::bonus_add(&mut bonus, StatId::Loyalty, 1.0);
                common::bonus_add(&mut bonus, StatId::Serenity, 0.75);
                common::bonus_add(&mut bonus, StatId::Sociability, 0.5);
                common::bonus_add(&mut bonus, StatId::Courage, 0.3);
            }
        }
        let mult = if self.rejected {
            REJECTION_STAT_MULTIPLIER
        } else {
            1.0
        };
        for e in bonus.iter_mut() {
            e.1 *= mult * progress;
        }
        ctx.apply_care(crate::care_memory::CareKind::Attention, &bonus);
    }

    fn player_view(&self) -> PlayerView {
        if self.elapsed >= self.player_s {
            return PlayerView::Nothing;
        }
        match self.variant {
            AttentionVariant::Talk => {
                let i = (self.elapsed / self.player_s * SAID as f32) as usize;
                PlayerView::Says { icon: self.said[i.min(SAID - 1)], elapsed: self.elapsed }
            }
            AttentionVariant::Sing => PlayerView::Says { icon: BubbleIcon::Note, elapsed: self.elapsed },
            AttentionVariant::SlowBlink => PlayerView::Blink(lids(self.elapsed % LIDS_S)),
            AttentionVariant::Psst | AttentionVariant::PointBird => PlayerView::Nothing,
        }
    }

    fn eye_frame_override(&self) -> Option<usize> {
        match self.phase {
            // It holds the player's gaze.
            Phase::Listening if self.variant == AttentionVariant::SlowBlink => Some(EYES_OPEN),
            Phase::BlinkingBack => CAT_BLINK.iter().find(|(until, _)| self.phase_timer < *until).map(|&(_, f)| f),
            _ => None,
        }
    }

    fn draw(&self, renderer: &mut Renderer, _ctx: &GameContext, char_screen: Point, mirror_h: bool) {
        match self.phase {
            Phase::Happy if self.addressed() => {
                bubble::draw_above_char(
                    renderer,
                    BubbleIcon::Heart,
                    char_screen.x,
                    char_screen.y,
                    self.progress(),
                    mirror_h,
                );
            }
            Phase::Noticing => {
                bubble::draw_above_char(
                    renderer,
                    BubbleIcon::Question,
                    char_screen.x,
                    char_screen.y,
                    self.progress(),
                    mirror_h,
                );
            }
            Phase::Realizing => {
                let rise_t = (self.phase_timer / EXCLAIM_RISE_DURATION).min(1.0);
                let rise_offset = (rise_t * EXCLAIM_RISE_AMOUNT as f32) as i32;
                let exclaim_y = char_screen.y - 40 - rise_offset;
                let exclaim_x = if mirror_h {
                    char_screen.x + 16
                } else {
                    char_screen.x - EXCLAIM_W as i32 - 16
                };
                renderer.draw_sprite_raw(
                    EXCLAIM,
                    EXCLAIM_W,
                    EXCLAIM_H,
                    Point::new(exclaim_x, exclaim_y),
                    SpriteOpts::default(),
                );
            }
            _ => {}
        }
    }
}

/// How far shut the player's eyelids are, `t` seconds into a blink.
fn lids(t: f32) -> f32 {
    let shut = if t < LIDS_CLOSE_S {
        t / LIDS_CLOSE_S
    } else if t < LIDS_CLOSE_S + LIDS_SHUT_S {
        1.0
    } else {
        (1.0 - (t - LIDS_CLOSE_S - LIDS_SHUT_S) / LIDS_OPEN_S).max(0.0)
    };
    crate::ui::eyelids::ease(shut)
}
