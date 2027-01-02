use embedded_graphics::prelude::Point;

use crate::{
    assets::{
        character::PoseId,
        items::{HAND, HAND_SCRATCH, HAND_SCRATCH_FPS},
    },
    behavior::{AffectionVariant, Behavior, BehaviorId, BehaviorState, NextBehavior},
    behaviors::{being_groomed::GROOM_CLEAN_SHARE, common::{self, Stroke}},
    care_memory::{CareKind, PETTING_CLEAN_SHARE},
    character::{chin_pos, head_center_x, head_top_y},
    context::{GameContext, StatId},
    entities::character::Character,
    rand,
    render::{Renderer, SpriteOpts},
    ui::bubble::{self, BubbleIcon},
};

const REJECTION_STAT_MULTIPLIER: f32 = 0.5;

const PET_STROKE: Stroke = Stroke { sweeps_per_sec: 1.2, span: 30.0, lift: 5.0, back_secs: 2.5 };

const SICK_POSES: &[PoseId] = &[PoseId::LayingSideSulking, PoseId::LayingSideSulking2];

/// It may refuse with any of these lower (`common::refusal_chance`).
const REFUSES_UNDER: &[(StatId, f32)] = &[
    (StatId::Affection, 25.0),
    (StatId::Comfort, 30.0),
    (StatId::Sociability, 25.0),
    (StatId::Courage, 20.0),
];

const REJECTION_POSES: &[PoseId] = &[
    PoseId::LayingSideNeutral2,
    PoseId::LayingSideBored,
    PoseId::LayingSideIrked,
    PoseId::LayingSideAnnoyed,
    PoseId::LayingSideContent,
];

struct VariantCfg {
    pose: PoseId,
    duration: f32,
    /// What it does for the cat.
    stats: &'static [(StatId, f32)],
}

impl AffectionVariant {
    fn cfg(self) -> VariantCfg {
        match self {
            AffectionVariant::Kiss => VariantCfg {
                pose: PoseId::SittingSideHappy,
                duration: 2.5,
                stats: &[
                    (StatId::Affection, 8.0),
                    (StatId::Fulfillment, 2.5),
                    (StatId::Comfort, 5.0),
                    (StatId::Focus, 3.0),
                    (StatId::Playfulness, 2.0),
                    (StatId::Curiosity, 2.0),
                    (StatId::Sociability, 2.0),
                    (StatId::Serenity, 0.25),
                    (StatId::Maturity, 0.2),
                    (StatId::Loyalty, 1.0),
                    (StatId::Manners, 0.1),
                    (StatId::Courage, 0.3),
                ],
            },
            AffectionVariant::Pets => VariantCfg {
                pose: PoseId::SittingSillySideHappy,
                duration: 5.0,
                stats: &[
                    (StatId::Affection, 4.0),
                    (StatId::Fulfillment, 1.5),
                    (StatId::Comfort, 5.0),
                    (StatId::Focus, 1.0),
                    (StatId::Playfulness, 3.5),
                    (StatId::Curiosity, 2.0),
                    (StatId::Sociability, 1.0),
                    (StatId::Serenity, 0.25),
                    (StatId::Maturity, 0.2),
                    (StatId::Loyalty, 1.0),
                    (StatId::Manners, 0.1),
                    (StatId::Courage, 0.3),
                ],
            },
            AffectionVariant::Scratching | AffectionVariant::ChinScratch => VariantCfg {
                pose: PoseId::SittingSillySideHappy,
                duration: 6.0,
                stats: &[
                    (StatId::Affection, 3.0),
                    (StatId::Fulfillment, 2.0),
                    (StatId::Comfort, 9.0),
                    (StatId::Focus, 0.5),
                    (StatId::Playfulness, 4.5),
                    (StatId::Curiosity, 1.5),
                    (StatId::Sociability, 1.0),
                    (StatId::Serenity, 0.5),
                    (StatId::Maturity, 0.1),
                    (StatId::Loyalty, 1.0),
                    (StatId::Manners, -0.1),
                    (StatId::Courage, 0.4),
                ],
            },
        }
    }
}

pub struct AffectionBehavior {
    variant: AffectionVariant,
    phase_timer: f32,
    duration: f32,
    pose_id: PoseId,
    rejecting: bool,
    /// Refused while upset: storms off afterwards (`common::refusal`).
    storm: bool,
    sick: bool,
    show_bubble: bool,
}

impl AffectionBehavior {
    pub fn new(variant: AffectionVariant) -> Self {
        Self {
            variant,
            phase_timer: 0.0,
            duration: 5.0,
            pose_id: PoseId::SittingSideHappy,
            rejecting: false,
            storm: false,
            sick: false,
            show_bubble: false,
        }
    }
}

impl Behavior for AffectionBehavior {
    fn id(&self) -> BehaviorId {
        BehaviorId::Affection
    }
    fn progress(&self) -> f32 {
        (self.phase_timer / self.duration).clamp(0.0, 1.0)
    }
    fn pose(&self) -> PoseId {
        self.pose_id
    }

    fn enter(&mut self, ctx: &mut GameContext, character: &mut Character) {
        let cfg = self.variant.cfg();
        self.duration = cfg.duration;
        self.phase_timer = 0.0;

        let chance = common::refusal_chance(ctx, REFUSES_UNDER);
        self.rejecting = rand::rand_f32(&mut ctx.rng) < chance && !ctx.was_crying;
        self.sick = ctx.sickness >= 2.0;

        self.storm = false;
        if self.rejecting {
            self.show_bubble = false;
            (self.pose_id, self.storm) = common::refusal(ctx, REJECTION_POSES);
        } else if self.sick && character.pose_id.lies_down() {
            self.show_bubble = true;
            self.pose_id = character.pose_id;
        } else if self.sick {
            self.show_bubble = true;
            self.pose_id = common::pick_pose(&mut ctx.rng, SICK_POSES);
        } else {
            self.show_bubble = true;
            // Just as it is, if it can be.
            self.pose_id = common::cared_pose(ctx, character.pose_id).unwrap_or(cfg.pose);
        }
    }

    fn update(
        &mut self,
        ctx: &mut GameContext,
        character: &mut Character,
        dt: f32,
    ) -> BehaviorState {
        self.phase_timer += dt;
        if self.phase_timer >= self.duration {
            character.play_bursts(&mut ctx.rng, 5);
            BehaviorState::Completed
        } else {
            BehaviorState::Running
        }
    }

    fn next(&self, _ctx: &GameContext) -> Option<NextBehavior> {
        (self.rejecting && self.storm).then_some(NextBehavior::StormingOff)
    }

    fn refused(&self) -> bool {
        self.rejecting
    }

    fn exit(&mut self, ctx: &mut GameContext, completed: bool) {
        if completed && !self.rejecting && !self.sick {
            ctx.milestone_petted = true;
        }
    }

    fn apply_completion_bonus(&self, ctx: &mut GameContext, progress: f32) {
        let mut bonus = common::Bonus::new(self.variant.cfg().stats);

        // Loose hair and dander come away under the hand: a little of what
        // a groom would do.
        if self.variant != AffectionVariant::Kiss {
            let dirt = (100.0 - ctx.cleanliness).max(0.0);
            let fresh = ctx.care.freshness(CareKind::Affection);
            bonus.add(StatId::Cleanliness, PETTING_CLEAN_SHARE * GROOM_CLEAN_SHARE * dirt * fresh);
        }

        // Well-fed boost.
        bonus.add_at(common::fed_factor(ctx), &[
            (StatId::Affection, 2.0),
            (StatId::Loyalty, 0.2),
            (StatId::Fulfillment, 0.5),
        ]);

        // Familiar-location modifier.
        if ctx.in_familiar_location {
            bonus.scale(StatId::Affection, 1.2);
            bonus.add(StatId::Serenity, 0.5);
        } else {
            bonus.scale(StatId::Affection, 0.85);
        }

        // Scene plant health bonus / penalty.
        bonus.add_at(ctx.scene_plant_health as f32, &[
            (StatId::Affection, 0.1),
            (StatId::Comfort, 0.1),
            (StatId::Fulfillment, 0.05),
        ]);

        if self.rejecting {
            bonus.scale_all(REJECTION_STAT_MULTIPLIER);
        }
        bonus.scale_all(progress);
        ctx.apply_care(CareKind::Affection, &bonus);
    }

    fn draw(
        &self,
        renderer: &mut Renderer,
        ctx: &GameContext,
        char_screen: Point,
        mirror_h: bool,
    ) {
        let char_screen = char_screen + Point::new(0, common::bed_lift(ctx));
        if self.show_bubble {
            bubble::draw_above_char(
                renderer,
                BubbleIcon::Heart,
                char_screen.x,
                char_screen.y,
                self.progress(),
                mirror_h,
            );
        }

        let head_top = head_top_y(self.pose_id.data(), char_screen, mirror_h);

        match self.variant {
            AffectionVariant::Pets => {
                let size = (HAND.width, HAND.height);
                let at = PET_STROKE.at(self.pose_id, char_screen, mirror_h, self.phase_timer, size);
                renderer.draw_sprite(&HAND, at, SpriteOpts { mirror_h, ..Default::default() });
            }
            AffectionVariant::Scratching => {
                let scratch_speed = 3.5_f32;
                let raw = (self.phase_timer * scratch_speed) % 2.0;
                let t = if raw <= 1.0 { raw } else { 2.0 - raw };

                let jitter_span = 8.0_f32;
                let vertical_range = 4.0_f32;
                // Fingertips dig a little into the fur at the bottom of each stroke.
                let dig_in = 3;
                let base_y = (head_top - HAND_SCRATCH.height as i32 + dig_in) as f32
                    - vertical_range;

                let offset = (jitter_span * (t - 0.5)) as i32;
                let head_x = head_center_x(self.pose_id.data(), char_screen, mirror_h);
                let hand_x = if mirror_h { head_x + offset } else { head_x - offset }
                    - (HAND_SCRATCH.width as i32) / 2;
                let hand_y = (base_y + vertical_range * t) as i32;

                let frame = (self.phase_timer * HAND_SCRATCH_FPS) as usize
                    % HAND_SCRATCH.frames.len();

                renderer.draw_sprite(
                    &HAND_SCRATCH,
                    Point::new(hand_x, hand_y),
                    SpriteOpts {
                        mirror_h,
                        frame,
                        ..Default::default()
                    },
                );
            }
            AffectionVariant::ChinScratch => {
                let raw = (self.phase_timer * 3.5) % 2.0;
                let t = if raw <= 1.0 { raw } else { 2.0 - raw };

                // Upside down, the fingertips working up into the fur.
                let dig_in = 3.0_f32;
                let vertical_range = 3.0_f32;
                let jitter_span = 4.0_f32;
                let mut chin = chin_pos(self.pose_id.data(), char_screen, mirror_h);
                // Its head on the floor: no room under it, so at the cheek.
                if chin.y > char_screen.y - 8 {
                    chin.x += if mirror_h { 7 } else { -7 };
                }
                let offset = (jitter_span * (t - 0.5)) as i32;
                let hand_x = if mirror_h { chin.x + offset } else { chin.x - offset }
                    - (HAND_SCRATCH.width as i32) / 2;
                let hand_y = chin.y - (dig_in - vertical_range * (1.0 - t)) as i32;
                // Lying down, the chin is close to the floor: not through it.
                let hand_y = hand_y.min(char_screen.y + 3 - HAND_SCRATCH.height as i32);

                let frame = (self.phase_timer * HAND_SCRATCH_FPS) as usize
                    % HAND_SCRATCH.frames.len();
                renderer.draw_sprite(
                    &HAND_SCRATCH,
                    Point::new(hand_x, hand_y),
                    SpriteOpts {
                        mirror_h,
                        mirror_v: true,
                        frame,
                        ..Default::default()
                    },
                );
            }
            AffectionVariant::Kiss => {}
        }
    }
}
