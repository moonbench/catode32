use embedded_graphics::prelude::Point;

use crate::{
    assets::{accessories::AccessoryId, character::{Look, PoseId}, effects::SWEAT},
    character::{draw_pose, pose_layout, PoseAnim},
    context::GameContext,
    rand,
    render::{Renderer, SpriteOpts},
    ui::burst::{BurstEffect, BurstStyle, DEFAULT_STYLE},
};

/// How long the eyes rest one way (`TurningEyes`).
const LOOK_MIN_SECS: f32 = 1.5;
const LOOK_MAX_SECS: f32 = 4.0;

/// How often a cat in `pose` looks ahead, back and at the player, for the
/// poses whose eyes turn by themselves. The rest of the time they're straight.
fn eye_odds(pose: PoseId) -> Option<(f32, f32, f32)> {
    use PoseId::*;
    match pose {
        // Mostly where it's going, now and then over its shoulder.
        WalkingSideNeutral => Some((0.65, 0.1, 0.0)),
        // At what it's pawing.
        PawingSideNeutral => Some((0.5, 0.0, 0.0)),
        // Sitting about in its witch costume: mostly straight.
        CostumeSittingSideWitch => Some((0.25, 0.2, 0.0)),
        // Anywhere but at whoever's there.
        SittingSideAloof | SittingSideAloofWrapped | SittingSillySideAloof | LayingSideAloof | StandingSideAloof => {
            Some((0.3, 0.35, 0.0))
        }
        SittingForwardAloof => Some((0.3, 0.3, 0.0)),
        // Looking for something better to do.
        LayingSideBored => Some((0.3, 0.3, 0.0)),
        LayingSideContent => Some((0.2, 0.2, 0.0)),
        // Mostly keeping its head down, with the odd look to see if anyone's noticed.
        LayingSideSulking => Some((0.2, 0.25, 0.0)),
        SittingSideIrked | SittingSillySideIrked | StandingSideIrked | LayingSideIrked => Some((0.25, 0.25, 0.0)),
        // These eyes only turn back.
        SittingSideAnnoyed | SittingSillySideAnnoyed | LayingSideAnnoyed | StandingSideAnnoyed
        | CostumeSittingSideWitchAnnoyed => Some((0.0, 0.3, 0.0)),
        // Mostly on whatever scared it, then checking it's really gone.
        ArchSideAnnoyed => Some((0.0, 0.15, 0.0)),
        ArchSideSettling => Some((0.0, 0.4, 0.0)),
        // Glaring at whoever's to blame. These eyes only turn to the player.
        SittingSideAngry | SittingSillySideAngry | StandingSideAngry | LayingSideAngry | KneadingSideAngry => {
            Some((0.0, 0.0, 0.4))
        }
        // It's asking them for something.
        BeggingSideDemanding => Some((0.0, 0.0, 0.6)),
        LayingSideSulking2 => Some((0.0, 0.0, 0.3)),
        ArchSideAngry => Some((0.0, 0.0, 0.15)),
        // Not `WalkingSideDetermined`, `RunningSideNeutral`, `RunningSideAngry`,
        // `PawingSideAngry` or `LeaningForwardSidePounce`: they're also for
        // stalking, chasing and leaping, with its eyes on the target. See
        // `common::over_shoulder` and `common::glare`.
        _ => None,
    }
}

/// Where a cat walking or pawing neutrally, being aloof or cross, lying
/// about, or dressed as a witch, is looking. It turns the eyes of the plain poses,
/// so behaviors needn't; one that wants the cat to look a certain way sets that pose
/// (`PoseId::looking`) and is left alone.
struct TurningEyes {
    /// The plain pose being shown.
    base: Option<PoseId>,
    look: Option<Look>,
    left: f32,
    rng: u32,
}

impl TurningEyes {
    fn turn(&mut self, pose: PoseId) -> PoseId {
        let Some((ahead, back, player)) = eye_odds(pose) else {
            self.base = None;
            return pose;
        };
        if self.base != Some(pose) || self.left <= 0.0 {
            self.base = Some(pose);
            self.left = rand::rand_range_f32(&mut self.rng, LOOK_MIN_SECS, LOOK_MAX_SECS);
            let roll = rand::rand_f32(&mut self.rng);
            self.look = if roll < ahead {
                Some(Look::Ahead)
            } else if roll < ahead + back {
                Some(Look::Back)
            } else if roll < ahead + back + player {
                Some(Look::Player)
            } else {
                None
            };
        }
        self.look.and_then(|l| pose.looking(l)).unwrap_or(pose)
    }
}

pub struct Character {
    pub pos: Point,
    pub mirror_h: bool,
    pub pose_id: PoseId,
    pub anim: PoseAnim,
    /// Override for the per-frame eye sprite index; behaviors (currently only
    /// Playing) use this to lock the cat's gaze onto a moving toy.
    pub eye_override: Option<usize>,
    /// Vertical render offset applied at draw time. Negative values lift the
    /// sprite up; used to sink the cat into the cat bed during sleep/nap.
    pub draw_y_offset: i32,
    /// Burst sparkle effects spawned by behaviors via `play_bursts()`. Each
    /// call adds a new group; up to 4 can run concurrently.
    bursts: BurstEffect,
    /// Free-running counter feeding the sick sweat-line frame index.
    sweat_timer: f32,
    turning_eyes: TurningEyes,
}

impl Character {
    pub fn new(pos: Point) -> Self {
        Self {
            pos,
            mirror_h: false,
            pose_id: PoseId::SittingSideNeutral,
            anim: PoseAnim::new(1),
            eye_override: None,
            draw_y_offset: 0,
            bursts: BurstEffect::new(),
            sweat_timer: 0.0,
            turning_eyes: TurningEyes { base: None, look: None, left: 0.0, rng: 1 },
        }
    }

    /// Spawn a sparkle burst group around the character (matches Python
    /// `Character.play_bursts`). Uses the default BURST1 sparkle.
    pub fn play_bursts(&mut self, rng: &mut u32, count: usize) {
        self.bursts.trigger_character(rng, count, DEFAULT_STYLE);
    }

    /// Spawn a styled burst (e.g. HEAL for medicine).
    pub fn play_bursts_styled(&mut self, rng: &mut u32, count: usize, style: BurstStyle) {
        self.bursts.trigger_character(rng, count, style);
    }

    pub fn draw_bursts(&self, renderer: &mut Renderer, screen: Point) {
        self.bursts.draw(renderer, screen);
    }

    /// Fresh animation offsets, drawn from the game's RNG so a seeded run
    /// (the balance sim) plays out the same every time: pawing reads the
    /// animation frame to time its swipes.
    pub fn reseed_anim(&mut self, rng: &mut u32) {
        let mut seed = rand::child_seed(rng);
        self.anim = PoseAnim::new(seed);
        self.turning_eyes.rng = rand::child_seed(&mut seed);
        self.anim.reseed_for(self.pose_id.data());
    }

    pub fn randomize_facing(&mut self, rng: &mut u32) {
        self.mirror_h = crate::rand::rand_bool(rng, 0.5);
    }

    /// Switch to a new pose if it differs from the current one. The new
    /// pose's frames start at a randomized offset, except where it carries
    /// on the old one's rise or settle ([`PoseAnim::switch`]). Some poses'
    /// eyes look about by themselves (`eye_odds`), so `pose_id` may be `pose`
    /// with its eyes turned.
    pub fn set_pose(&mut self, pose: PoseId) {
        let pose = self.turning_eyes.turn(pose);
        if self.pose_id != pose {
            let from = self.pose_id.data();
            self.pose_id = pose;
            self.anim.switch(from, pose.data());
        }
    }

    pub fn animate(&mut self, dt: f32) {
        self.anim.update(self.pose_id.data(), dt);
        self.bursts.update(dt);
        self.sweat_timer += dt;
        self.turning_eyes.left -= dt;
        // Where nothing sets the pose every frame, it still looks about.
        if let Some(pose) = self.turning_eyes.base.filter(|_| self.turning_eyes.left <= 0.0) {
            self.set_pose(pose);
        }
    }

    /// Draw the cat wearing `accessory` (normally `ctx.accessory_worn`).
    pub fn draw(&self, renderer: &mut Renderer, camera_x: i32, accessory: Option<AccessoryId>) {
        let screen_pos = Point::new(self.pos.x - camera_x, self.pos.y + self.draw_y_offset);
        draw_pose(
            renderer,
            self.pose_id.data(),
            &self.anim,
            screen_pos,
            self.mirror_h,
            self.eye_override,
            accessory,
        );
    }

    /// Draw the sick-sweat wavy lines above the cat's head when sickness has
    /// crossed the visibility threshold (lower while resting, so the player can
    /// still spot it). Anchored to the eye attach point when the pose has eyes,
    /// otherwise to the head attach point
    pub fn draw_sick_overlay(&self, renderer: &mut Renderer, camera_x: i32, ctx: &GameContext) {
        let threshold = match ctx.current_behavior_name {
            Some("sleeping") | Some("napping") => 2.0,
            _ => 6.0,
        };
        if ctx.sickness < threshold {
            return;
        }
        let pose = self.pose_id.data();
        let screen_pos = Point::new(self.pos.x - camera_x, self.pos.y + self.draw_y_offset);
        let layout = pose_layout(pose, screen_pos, self.mirror_h);
        let (anchor_x, anchor_y) = layout.eye_attach.unwrap_or(layout.head_attach);
        let frame = (self.sweat_timer * 2.0) as usize % SWEAT.frames.len();
        let sx = anchor_x as i32 - SWEAT.width as i32 / 2;
        let sy = anchor_y as i32 - 24;
        renderer.draw_sprite(
            &SWEAT,
            Point::new(sx, sy),
            SpriteOpts {
                frame,
                ..SpriteOpts::default()
            },
        );
    }
}
