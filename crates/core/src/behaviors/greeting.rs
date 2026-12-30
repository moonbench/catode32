use embedded_graphics::prelude::Point;

use crate::{
    assets::character::PoseId,
    behavior::{Behavior, BehaviorId, BehaviorState},
    behaviors::common,
    context::{GameContext, StatId},
    entities::character::Character,
    render::Renderer,
    ui::bubble::{self, BubbleIcon},
};

pub const WALK_SPEED: f32 = 20.0;

/// How far apart two cats stand to sniff, `pos.x` to `pos.x`: nose to
/// nose with a pixel to spare. Facing each other in the sniffing pose,
/// each nose reaches 23 px in front of `pos.x`.
pub const SNIFF_SPACING: i32 = 48;

/// The `nth` cheer after a friend's sniff: a sparkle, then a heart.
pub fn cheer_icon(nth: u32) -> BubbleIcon {
    if nth % 2 == 0 {
        BubbleIcon::Star
    } else {
        BubbleIcon::Heart
    }
}

/// Where a greeting cat stands, and which way it faces once there.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct GreetingSpot {
    pub stand_x: i32,
    /// Any x on the side to face: the other cat, or the point between.
    pub face_x: i32,
}

/// Where a cat at `local_x` stands to sniff one at `other_x`: its own side
/// of the point between them, [`SNIFF_SPACING`] from where the other will
/// stand, facing it. The other cat, working out the same from its side,
/// takes the matching spot. Should they be at the same x, the one with
/// `left_on_tie` (the inviter, which a visit starts on the left) takes
/// the left.
pub fn facing_spot(local_x: i32, other_x: i32, left_on_tie: bool) -> GreetingSpot {
    facing_spot_at(local_x, other_x, left_on_tie, SNIFF_SPACING)
}

/// [`facing_spot`] at another spacing (`pos.x` to `pos.x`), for poses that
/// reach further or less far than sniffing.
pub fn facing_spot_at(local_x: i32, other_x: i32, left_on_tie: bool, spacing: i32) -> GreetingSpot {
    let mid = (local_x + other_x).div_euclid(2);
    let half = spacing / 2;
    let left = local_x < other_x || (local_x == other_x && left_on_tie);
    let stand_x = if left { mid - half } else { mid + half };
    GreetingSpot { stand_x, face_x: mid }
}
pub const SNIFF_DURATION: f32 = 3.5;
pub const REACT_DURATION: f32 = 2.0;
/// Friends are glad to see each other: after the sniff, a sparkle then a
/// heart, this long each (so the reaction lasts a little longer).
pub const CHEER_S: f32 = 1.5;
pub const CHEERS: u32 = 2;
/// Friendship (0-1) at which a pet greets the other as a friend.
pub const FRIENDLY: f32 = 0.5;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Phase {
    Walking,
    Sniffing,
    Reacting,
}

pub struct GreetingBehavior {
    phase: Phase,
    phase_timer: f32,
    pose_id: PoseId,
    sniff_pose: PoseId,
    spot: Option<GreetingSpot>,
    walker_accum: f32,
    familiarity: f32,
    bubble_icon: BubbleIcon,
    bubble_progress: f32,
}

impl GreetingBehavior {
    pub fn new() -> Self {
        Self {
            phase: Phase::Sniffing,
            phase_timer: 0.0,
            pose_id: PoseId::StandingSideSniffing,
            sniff_pose: PoseId::StandingSideSniffing,
            spot: None,
            walker_accum: 0.0,
            familiarity: 0.0,
            bubble_icon: BubbleIcon::Question,
            bubble_progress: 0.0,
        }
    }

    /// How long the reaction after the sniff lasts: longer for a friend,
    /// with its cheers.
    fn react_duration(&self) -> f32 {
        if self.familiarity >= FRIENDLY {
            CHEER_S * CHEERS as f32
        } else {
            REACT_DURATION
        }
    }

    /// A friend's cheer over our pet while it reacts: a sparkle, then a
    /// heart.
    fn cheer(&self) -> Option<(BubbleIcon, f32)> {
        if self.familiarity < FRIENDLY {
            return None;
        }
        let nth = (self.phase_timer / CHEER_S) as u32;
        (nth < CHEERS).then(|| (cheer_icon(nth), (self.phase_timer % CHEER_S) / CHEER_S))
    }

    /// At the spot (or sniffing in place): turn to face the other cat,
    /// then sniff.
    fn arrive(&mut self, ctx: &GameContext, character: &mut Character) {
        if let Some(spot) = self.spot {
            if spot.face_x != character.pos.x {
                // `mirror_h` faces the natively-left sprite right.
                character.mirror_h = spot.face_x > character.pos.x;
            }
        }
        self.start_sniff(ctx);
    }

    fn start_sniff(&mut self, ctx: &GameContext) {
        // How well we know the pet we're greeting: the one here (a park
        // cat, or a playdate's), else the playdate's; none without one.
        let other = ctx.together.partner.map(|p| p.id).or(ctx.visit.as_ref().map(|v| v.peer_id));
        self.familiarity = other.map_or(0.0, |id| ctx.friendship_level(&id));
        self.bubble_icon = if self.familiarity >= FRIENDLY {
            BubbleIcon::Heart
        } else {
            BubbleIcon::Question
        };
        self.phase = Phase::Sniffing;
        self.phase_timer = 0.0;
        self.bubble_progress = 0.0;
        self.pose_id = self.sniff_pose;
    }
}

impl Behavior for GreetingBehavior {
    fn id(&self) -> BehaviorId {
        BehaviorId::Greeting
    }
    fn progress(&self) -> f32 {
        match self.phase {
            Phase::Walking => 0.0,
            Phase::Sniffing => self.bubble_progress,
            Phase::Reacting => 1.0,
        }
    }
    fn pose(&self) -> PoseId {
        self.pose_id
    }

    fn enter(&mut self, ctx: &mut GameContext, character: &mut Character) {
        // Pull a one-shot spot from the context if one's been staged
        // (visit greeting / proximity sniff). Falls back to an in-place sniff
        // when none was.
        self.spot = ctx.pending_greeting.take();
        self.sniff_pose = common::vary_down(&mut ctx.rng, PoseId::StandingSideSniffing);
        self.walker_accum = 0.0;
        self.phase_timer = 0.0;
        self.bubble_progress = 0.0;

        match self.spot {
            Some(spot) if common::distance_to(character, spot.stand_x) > 1 => {
                character.mirror_h = spot.stand_x > character.pos.x;
                self.pose_id = PoseId::WalkingSideNeutral;
                self.phase = Phase::Walking;
            }
            _ => self.arrive(ctx, character),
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
            Phase::Walking => {
                if let Some(spot) = self.spot {
                    common::step_walker_to(
                        character,
                        ctx,
                        spot.stand_x,
                        WALK_SPEED,
                        dt,
                        &mut self.walker_accum,
                    );
                    if common::distance_to(character, spot.stand_x) <= 1 {
                        character.pos.x = spot.stand_x;
                        self.arrive(ctx, character);
                    }
                }
            }
            Phase::Sniffing => {
                self.bubble_progress = (self.phase_timer / SNIFF_DURATION).min(1.0);
                if self.phase_timer >= SNIFF_DURATION {
                    self.phase = Phase::Reacting;
                    self.phase_timer = 0.0;
                    self.pose_id = if self.familiarity >= FRIENDLY {
                        PoseId::SittingSideHappy
                    } else {
                        PoseId::SittingSideNeutral
                    };
                }
            }
            Phase::Reacting if self.phase_timer >= self.react_duration() => {
                return BehaviorState::Completed;
            }
            _ => {}
        }
        BehaviorState::Running
    }

    fn apply_completion_bonus(&self, ctx: &mut GameContext, progress: f32) {
        let bonus = [
            (StatId::Sociability, 0.25 * progress),
            (StatId::Affection, 0.3 * progress),
            (StatId::Serenity, 0.1 * progress),
        ];
        ctx.apply_stat_changes(&bonus);
    }

    fn draw(&self, renderer: &mut Renderer, _ctx: &GameContext, char_screen: Point, mirror_h: bool) {
        let bubble = match self.phase {
            Phase::Sniffing => Some((self.bubble_icon, self.bubble_progress)),
            Phase::Reacting => self.cheer(),
            Phase::Walking => None,
        };
        if let Some((icon, progress)) = bubble {
            bubble::draw_above_char(renderer, icon, char_screen.x, char_screen.y, progress, mirror_h);
        }
    }
}
