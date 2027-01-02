use embedded_graphics::prelude::Point;

use crate::{
    assets::{character::PoseId, items::HAIR_BRUSH},
    behavior::{Behavior, BehaviorId, BehaviorState, NextBehavior},
    behaviors::common::{self, Stroke},
    context::{GameContext, StatId},
    entities::character::Character,
    rand,
    render::{Renderer, SpriteOpts},
    ui::bubble::{self, BubbleIcon},
};

/// Share of the dirt (100 - cleanliness) a full grooming takes off.
pub const GROOM_CLEAN_SHARE: f32 = 0.55;
const ACCEPT_DURATION: f32 = 1.5;
const SATISFY_DURATION: f32 = 1.5;
const BUBBLE_WINDOW: f32 = 5.0;

const BRUSH_STROKE: Stroke = Stroke { sweeps_per_sec: 0.7, span: 32.0, lift: 6.0, back_secs: 3.2 };

const REJECTION_STAT_MULTIPLIER: f32 = 0.5;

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

#[derive(Clone, Copy, PartialEq, Eq)]
enum Phase {
    Accepting,
    Enjoying,
    Satisfied,
}

pub struct BeingGroomedBehavior {
    phase: Phase,
    phase_timer: f32,
    enjoy_duration: f32,
    pose_id: PoseId,
    /// Groomed as it was, holding one pose throughout.
    in_place: bool,
    rejecting: bool,
    /// Refused while upset: storms off afterwards (`common::refusal`).
    storm: bool,
}

impl BeingGroomedBehavior {
    pub fn new() -> Self {
        Self {
            phase: Phase::Accepting,
            phase_timer: 0.0,
            enjoy_duration: 16.0,
            pose_id: PoseId::LeaningForwardSideNeutral,
            in_place: false,
            rejecting: false,
            storm: false,
        }
    }
}

impl Behavior for BeingGroomedBehavior {
    fn id(&self) -> BehaviorId {
        BehaviorId::BeingGroomed
    }
    fn progress(&self) -> f32 {
        match self.phase {
            Phase::Enjoying => (self.phase_timer / self.enjoy_duration).clamp(0.0, 1.0),
            Phase::Satisfied => 1.0,
            Phase::Accepting => 0.0,
        }
    }
    fn pose(&self) -> PoseId {
        self.pose_id
    }

    fn enter(&mut self, ctx: &mut GameContext, character: &mut Character) {
        self.phase_timer = 0.0;
        self.enjoy_duration = rand::rand_range_u32(&mut ctx.rng, 10, 30) as f32;
        let chance = common::refusal_chance(ctx, REFUSES_UNDER);
        self.rejecting = rand::rand_f32(&mut ctx.rng) < chance && !ctx.was_crying;

        if self.rejecting {
            // Skip straight to "enjoying" so the cat just lays there
            // for the full enjoy_duration without changing pose.
            self.phase = Phase::Enjoying;
            (self.pose_id, self.storm) = common::refusal(ctx, REJECTION_POSES);
        } else {
            self.phase = Phase::Accepting;
            let here = common::cared_pose(ctx, character.pose_id);
            self.in_place = here.is_some();
            self.pose_id = match here {
                Some(pose) => pose,
                None => common::vary_down(&mut ctx.rng, PoseId::LeaningForwardSideNeutral),
            };
        }
    }

    fn update(
        &mut self,
        ctx: &mut GameContext,
        character: &mut Character,
        dt: f32,
    ) -> BehaviorState {
        self.phase_timer += dt;
        match self.phase {
            Phase::Accepting => {
                if self.phase_timer >= ACCEPT_DURATION {
                    self.phase = Phase::Enjoying;
                    self.phase_timer = 0.0;
                    if !self.in_place {
                        self.pose_id = PoseId::LayingSideBliss;
                    }
                }
            }
            Phase::Enjoying => {
                if self.phase_timer >= self.enjoy_duration {
                    if self.rejecting {
                        return BehaviorState::Completed;
                    }
                    self.phase = Phase::Satisfied;
                    self.phase_timer = 0.0;
                    if !self.in_place {
                        self.pose_id = PoseId::SittingSideHappy;
                    }
                    character.play_bursts(&mut ctx.rng, 5);
                }
            }
            Phase::Satisfied => {
                if self.phase_timer >= SATISFY_DURATION {
                    character.play_bursts(&mut ctx.rng, 5);
                    return BehaviorState::Completed;
                }
            }
        }
        BehaviorState::Running
    }

    fn next(&self, ctx: &GameContext) -> Option<NextBehavior> {
        if self.rejecting {
            return self.storm.then_some(NextBehavior::StormingOff);
        }
        let mut rng = ctx.rng;
        if ctx.cleanliness < 70.0
            && ctx.energy > 30.0
            && rand::rand_f32(&mut rng) < 0.4
        {
            Some(NextBehavior::SelfGrooming(false))
        } else {
            None
        }
    }

    fn refused(&self) -> bool {
        self.rejecting
    }

    fn exit(&mut self, ctx: &mut GameContext, completed: bool) {
        if completed && !self.rejecting {
            ctx.milestone_groomed = true;
        }
    }

    fn apply_completion_bonus(&self, ctx: &mut GameContext, progress: f32) {
        // Proportional to how dirty the cat is: a filthy cat gets a big
        // clean-up, an already clean one a touch-up, and grooming again
        // right away adds next to nothing.
        let dirt = (100.0 - ctx.cleanliness).max(0.0);
        let fresh = ctx.care.freshness(crate::care_memory::CareKind::Groom);
        let mut bonus = common::Bonus::new(&[
            (StatId::Focus, -1.0),
            (StatId::Playfulness, 2.5),
            (StatId::Comfort, 2.0),
            (StatId::Cleanliness, GROOM_CLEAN_SHARE * dirt * fresh),
            (StatId::Affection, 2.0),
            (StatId::Sociability, 2.5),
            (StatId::Fulfillment, 2.5),
            (StatId::Maturity, 0.25),
            (StatId::Serenity, 1.0),
            (StatId::Manners, 0.1),
            (StatId::Courage, 0.15),
        ]);

        // Location bonus.
        if ctx.in_familiar_location {
            bonus.scale(StatId::Affection, 1.2);
            bonus.add(StatId::Serenity, 0.5);
        } else {
            bonus.scale(StatId::Serenity, 0.7);
        }

        if self.rejecting {
            bonus.scale_all(REJECTION_STAT_MULTIPLIER);
        }
        bonus.scale_all(progress);
        ctx.apply_care(crate::care_memory::CareKind::Groom, &bonus);
    }

    fn draw(
        &self,
        renderer: &mut Renderer,
        ctx: &GameContext,
        char_screen: Point,
        mirror_h: bool,
    ) {
        let char_screen = char_screen + Point::new(0, common::bed_lift(ctx));
        if !matches!(self.phase, Phase::Enjoying) {
            return;
        }

        // Heart bubble appears for a 5s window centred around the midpoint.
        if !self.rejecting {
            let bubble_start = self.enjoy_duration / 2.0;
            let bubble_end = bubble_start + BUBBLE_WINDOW;
            if self.phase_timer >= bubble_start && self.phase_timer < bubble_end {
                let bubble_progress = (self.phase_timer - bubble_start) / BUBBLE_WINDOW;
                bubble::draw_above_char(
                    renderer,
                    BubbleIcon::Heart,
                    char_screen.x,
                    char_screen.y,
                    bubble_progress.clamp(0.0, 1.0),
                    mirror_h,
                );
            }
        }

        let size = (HAIR_BRUSH.width, HAIR_BRUSH.height);
        let at = BRUSH_STROKE.at(self.pose_id, char_screen, mirror_h, self.phase_timer, size);
        renderer.draw_sprite(
            &HAIR_BRUSH,
            at,
            SpriteOpts {
                mirror_h,
                ..Default::default()
            },
        );
    }
}
