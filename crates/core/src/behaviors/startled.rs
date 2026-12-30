use embedded_graphics::prelude::Point;

use crate::{
    assets::{
        character::PoseId,
        icons::{EXCLAIM, EXCLAIM_H, EXCLAIM_W},
    },
    behavior::{Behavior, BehaviorId, BehaviorState, NextBehavior, StartleCause},
    context::{GameContext, StatId},
    entities::character::Character,
    rand,
    render::{Renderer, SpriteOpts},
};

/// At or above this sickness a startle rattles the cat instead of making
/// it curious.
const SICK_STARTLE: f32 = 2.0;
const EXCLAIM_RISE_DURATION: f32 = 1.5;
const EXCLAIM_RISE_AMOUNT: i32 = 15;
const EXCLAIM_WOBBLE_INTERVAL: f32 = 0.2;
const EXCLAIM_ANGLES: [f32; 3] = [-5.0, 0.0, 5.0];
/// With the arch the "!" pops up in front of the face, which reaches this
/// far ahead of the cat's position.
const ARCH_FACE_REACH: i32 = 35;

// The arch: the cat rears up and puffs out (a frightened, defensive
// startle) instead of the shocked sit, which stays the usual reaction.
/// Chance of an arch with no alarm at all, and what real alarm
/// (`spirit::affect`) adds to it, capped so the shocked sit stays common.
const ARCH_BASE: f32 = 0.15;
const ARCH_PER_ALARM: f32 = 0.8;
const ARCH_MAX: f32 = 0.5;
/// The least chance of an arch in Halloween season.
const SPOOKY_ARCH: f32 = 0.6;
/// How long the arch stays wide-eyed (through the rise) before its
/// courage shows: still wide-eyed, annoyed, or angry.
const ARCH_RISE_S: f32 = 1.5;
const ARCH_ANNOYED_COURAGE: f32 = 35.0;
const ARCH_ANGRY_COURAGE: f32 = 65.0;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Phase {
    Startled,
    Recovering,
}

pub struct StartledBehavior {
    cause: StartleCause,
    /// Puffed up into the arch rather than the shocked sit.
    arched: bool,
    phase: Phase,
    phase_timer: f32,
    startled_duration: f32,
    recover_duration: f32,
    pose_id: PoseId,
    wobble_timer: f32,
    wobble_angle: f32,
}

// Thunder: each lightning flash alarms a timid cat a little (a close one
// with a bolt, more), and may startle it out of something calm, mostly into
// the shocked sit.
const THUNDER_ALARM_FLASH: f32 = 0.08;
const THUNDER_ALARM_BOLT: f32 = 0.25;
const THUNDER_STARTLE_FLASH: f32 = 0.25;
const THUNDER_STARTLE_BOLT: f32 = 0.6;
/// Real seconds after a thunder startle before thunder can startle again.
const THUNDER_REST_S: f32 = 600.0;

/// A lightning flash in the room the player is looking at (`bolt`: a close
/// one, drawn). Raises alarm, and says whether the cat, doing `current`,
/// jumps at it: only out of something calm and awake, and not again for a
/// while.
pub fn thunder(ctx: &mut GameContext, bolt: bool, current: BehaviorId) -> bool {
    let timid = (1.0 - ctx.courage / 100.0).clamp(0.0, 1.0);
    let (alarm, startle) = if bolt {
        (THUNDER_ALARM_BOLT, THUNDER_STARTLE_BOLT)
    } else {
        (THUNDER_ALARM_FLASH, THUNDER_STARTLE_FLASH)
    };
    ctx.spirit.affect.alarm(alarm * timid);
    let calm = matches!(
        current,
        BehaviorId::Idle
            | BehaviorId::Lounging
            | BehaviorId::Observing
            | BehaviorId::Meandering
            | BehaviorId::SelfGrooming
            | BehaviorId::Sniffing
            | BehaviorId::Stretching
            | BehaviorId::Kneading
            | BehaviorId::Investigating
            | BehaviorId::Pacing
            | BehaviorId::Chattering
            | BehaviorId::Vocalizing
            | BehaviorId::Hearing
            | BehaviorId::Yawning
            | BehaviorId::LookingUp
    );
    if !calm || ctx.spirit.affect.thunder_rest > 0.0 || ctx.sickness >= 8.0 {
        return false;
    }
    if !rand::rand_bool(&mut ctx.rng, startle * timid) {
        return false;
    }
    ctx.spirit.affect.thunder_rest = THUNDER_REST_S;
    true
}

/// Share of the old purely random startle chance that stays.
const RANDOM_SHARE: f32 = 0.35;

impl StartledBehavior {
    pub fn new(cause: StartleCause) -> Self {
        Self {
            cause,
            arched: false,
            phase: Phase::Startled,
            phase_timer: 0.0,
            startled_duration: 10.0,
            recover_duration: 2.0,
            pose_id: PoseId::SittingForwardShocked,
            wobble_timer: 0.0,
            wobble_angle: 0.0,
        }
    }

    /// Mostly real alarm (`spirit::affect`): somewhere strange, woken at
    /// an hour nobody comes. A little chance stays, so a timid cat still
    /// jumps at nothing now and then.
    pub fn can_trigger(ctx: &GameContext) -> bool {
        let timid = 1.0 - ctx.courage / 100.0;
        let p = RANDOM_SHARE * 0.45 * timid + ctx.spirit.affect.alarm * (1.0 - ctx.courage / 150.0);
        let mut rng = ctx.rng;
        rand::rand_f32(&mut rng) < p
    }

    /// How likely this startle is to arch. Real alarm makes it likelier;
    /// thunder mostly gets the shocked sit; Halloween season leans toward
    /// the arch.
    fn arch_chance(&self, ctx: &GameContext) -> f32 {
        let p = match self.cause {
            StartleCause::Arch => return 1.0,
            StartleCause::Ordinary => (ARCH_BASE + ARCH_PER_ALARM * ctx.spirit.affect.alarm).min(ARCH_MAX),
            StartleCause::Thunder => ARCH_BASE,
        };
        if ctx.spooky_season() {
            p.max(SPOOKY_ARCH)
        } else {
            p
        }
    }

    /// The arch's look once the rise is done, by courage.
    fn bristle_pose(ctx: &GameContext) -> PoseId {
        if ctx.courage >= ARCH_ANGRY_COURAGE {
            PoseId::ArchSideAngry
        } else if ctx.courage >= ARCH_ANNOYED_COURAGE {
            PoseId::ArchSideAnnoyed
        } else {
            PoseId::ArchSideSurprised
        }
    }

    pub fn priority(ctx: &GameContext, rng: &mut u32) -> u32 {
        let mut base = rand::rand_range_f32(rng, 20.0, (ctx.courage * 1.2).max(20.0));
        if !ctx.in_familiar_location {
            base *= 0.75;
        }
        base.max(0.0) as u32
    }
}

impl Behavior for StartledBehavior {
    fn id(&self) -> BehaviorId {
        BehaviorId::Startled
    }
    fn progress(&self) -> f32 {
        match self.phase {
            Phase::Startled => (self.phase_timer / self.startled_duration).clamp(0.0, 1.0),
            Phase::Recovering => 1.0,
        }
    }
    fn pose(&self) -> PoseId {
        self.pose_id
    }

    fn enter(&mut self, ctx: &mut GameContext, character: &mut Character) {
        self.phase = Phase::Startled;
        self.phase_timer = 0.0;
        self.startled_duration = rand::rand_range_f32(&mut ctx.rng, 5.0, 15.0);
        self.recover_duration = rand::rand_range_f32(&mut ctx.rng, 1.0, 3.0);
        // Up on the furniture there's no room to rear up.
        let chance = self.arch_chance(ctx);
        self.arched = ctx.perch.is_none() && rand::rand_f32(&mut ctx.rng) < chance;
        self.pose_id = if self.arched {
            // The arched face reaches well ahead of the cat: by a wall,
            // turn to face into the room rather than off the screen.
            let x = character.pos.x;
            if !character.mirror_h && x - ARCH_FACE_REACH < ctx.scene_x_min {
                character.mirror_h = true;
            } else if character.mirror_h && x + ARCH_FACE_REACH > ctx.scene_x_max {
                character.mirror_h = false;
            }
            PoseId::ArchSideSurprised
        } else {
            PoseId::SittingForwardShocked
        };
        self.wobble_timer = 0.0;
        self.wobble_angle = 0.0;
    }

    fn update(&mut self, ctx: &mut GameContext, _: &mut Character, dt: f32) -> BehaviorState {
        self.phase_timer += dt;
        if self.phase == Phase::Startled {
            self.wobble_timer += dt;
            if self.wobble_timer >= EXCLAIM_WOBBLE_INTERVAL {
                self.wobble_timer -= EXCLAIM_WOBBLE_INTERVAL;
                let idx = rand::rand_range_u32(&mut ctx.rng, 0, 2) as usize;
                self.wobble_angle = EXCLAIM_ANGLES[idx];
            }
        }
        match self.phase {
            Phase::Startled if self.phase_timer >= self.startled_duration => {
                self.phase = Phase::Recovering;
                self.phase_timer = 0.0;
                self.pose_id = if self.arched {
                    PoseId::ArchSideSettling
                } else {
                    PoseId::SittingForwardNeutral
                };
            }
            Phase::Startled if self.arched && self.phase_timer >= ARCH_RISE_S => {
                self.pose_id = Self::bristle_pose(ctx);
            }
            Phase::Recovering if self.phase_timer >= self.recover_duration => {
                return BehaviorState::Completed;
            }
            _ => {}
        }
        BehaviorState::Running
    }

    fn next(&self, ctx: &GameContext) -> Option<NextBehavior> {
        let mut rng = ctx.rng;
        if ctx.sickness >= SICK_STARTLE {
            return None;
        }
        let p = (ctx.curiosity + ctx.courage) / 200.0;
        if rand::rand_f32(&mut rng) < p {
            Some(NextBehavior::Investigating)
        } else {
            None
        }
    }

    fn apply_completion_bonus(&self, ctx: &mut GameContext, progress: f32) {
        // A healthy cat that's startled gets curious about what it was. A
        // sick one just gets rattled and worn out.
        let bonus = if ctx.sickness >= SICK_STARTLE {
            [
                (StatId::Energy, -4.0 * progress),
                (StatId::Comfort, -7.0 * progress),
                (StatId::Serenity, -1.0 * progress),
                (StatId::Courage, -0.01 * progress),
            ]
        } else {
            [
                (StatId::Energy, -1.5 * progress),
                (StatId::Comfort, -5.0 * progress),
                (StatId::Curiosity, 1.0 * progress),
                (StatId::Courage, -0.01 * progress),
            ]
        };
        ctx.apply_stat_changes(&bonus);
    }

    fn draw(&self, renderer: &mut Renderer, _ctx: &GameContext, char_screen: Point, mirror_h: bool) {
        if self.phase != Phase::Startled {
            return;
        }
        if self.phase_timer > EXCLAIM_RISE_DURATION {
            return;
        }
        let rise_t = (self.phase_timer / EXCLAIM_RISE_DURATION).min(1.0);
        let rise_offset = (rise_t * EXCLAIM_RISE_AMOUNT as f32) as i32;
        let exclaim_y = char_screen.y - 40 - rise_offset;
        // Beside the forward face, or ahead of the arch's face.
        let reach = if self.arched { ARCH_FACE_REACH + 2 } else { 16 };
        let exclaim_x = if mirror_h {
            char_screen.x + reach
        } else {
            char_screen.x - EXCLAIM_W as i32 - reach
        };
        renderer.draw_sprite_raw_rotated(
            EXCLAIM,
            EXCLAIM_W,
            EXCLAIM_H,
            Point::new(exclaim_x, exclaim_y),
            self.wobble_angle,
            SpriteOpts::default(),
        );
    }
}
