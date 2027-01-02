//! Lightweight cat entity rendered as the **other** pet during a
//! playdate. Driven entirely by the peer's `vst ` frames (no behavior
//! manager, no AI ticks, no stat coupling). The visitor's pose and
//! position are network-state; the animation timers and y-coordinate
//! are local.
//!
//! Position extrapolation: every `vst ` frame includes a velocity
//! (`vx`, pixels/second). Between packets [`Self::update`] advances the
//! visitor by `vx * dt`, in sub-pixel steps so a slow walk still moves
//! every frame. The peer only sends again when that guess drifts (see
//! `LocationScene::broadcast_vst`), and a frame is a moment old by the
//! time it lands, so a small difference is eased out over a few frames
//! rather than snapped, which would jerk the walk backwards. A large one
//! (the peer's cat jumped, or a frame was lost) snaps.

use embedded_graphics::prelude::Point;
#[cfg(not(feature = "desktop"))]
use micromath::F32Ext;

use crate::{
    assets::{accessories::AccessoryId, character::PoseId},
    character::{draw_pose, PoseAnim},
    entities::drips::Drips,
    render::Renderer,
};

/// Send again when the peer's guess (the last `x` sent, carried on at the
/// last `vx`) is this far off, in pixels.
const DRIFT_PX: f32 = 3.0;
/// Send this often even when nothing changed, so a lost frame is made
/// good within about this long. It also keeps the visit alive (see the
/// silence timeout).
pub const HEARTBEAT_S: f32 = 1.0;
/// Not moving for this long means stopped.
const STILL_S: f32 = 0.25;
/// How long the measured speed takes to settle, in seconds. Positions are
/// whole pixels, so one frame's step says little about the speed.
const SPEED_SMOOTH_S: f32 = 0.3;
/// A one-frame move bigger than this is a jump (a behavior placing the
/// cat), not walking speed.
const JUMP_PX: i32 = 12;
/// Fastest speed sent; `vst ` carries up to about 63 px/s.
const VX_MAX: f32 = 60.0;

/// Furthest a correction is eased in rather than snapped, in pixels.
const EASE_MAX_PX: f32 = 16.0;
/// How long a correction takes to ease out, in seconds.
const EASE_S: f32 = 0.25;

pub struct VisitorCat {
    pub pos: Point,
    /// `pos.x` with its fraction.
    x: f32,
    /// Part of the last correction not yet eased in.
    correction: f32,
    pub mirror_h: bool,
    pub pose_id: PoseId,
    /// Most recent velocity from a `vst ` packet, in pixels/second.
    /// Reset to zero when a packet declares the visitor stopped.
    pub vx: f32,
    pub anim: PoseAnim,
    /// What the visiting cat is wearing, from the peer's `vst ` frames.
    pub accessory: Option<AccessoryId>,
    /// How wet it is (0 to 1), from the peer's `vst ` frames.
    pub wetness: f32,
    drips: Drips,
}

impl VisitorCat {
    /// Spawn the visitor at the deterministic anchor position. The
    /// caller (`LocationScene::enter` on visit-scene entry) sets
    /// `pos` and `mirror_h` to the side dictated by the visit role,
    /// matching the peer's own setup so the first `vst ` packet is a
    /// no-op rather than a position jump.
    pub fn new(initial_pos: Point) -> Self {
        let pose_id = PoseId::SittingSideNeutral;
        let mut anim = PoseAnim::new(1);
        anim.reseed_for(pose_id.data());
        Self {
            pos: initial_pos,
            x: initial_pos.x as f32,
            correction: 0.0,
            mirror_h: false,
            pose_id,
            vx: 0.0,
            anim,
            accessory: None,
            wetness: 0.0,
            drips: Drips::new(),
        }
    }

    /// Apply a freshly-received `vst ` packet: velocity, pose and facing
    /// at once, position eased in (or snapped when far off).
    pub fn apply_state(&mut self, x: i32, pose: PoseId, mirror: bool, vx: f32) {
        let error = x as f32 - self.x;
        if error.abs() > EASE_MAX_PX {
            self.x = x as f32;
            self.correction = 0.0;
            self.pos.x = x;
        } else {
            self.correction = error;
        }
        self.mirror_h = mirror;
        self.vx = vx;
        if self.pose_id != pose {
            let from = self.pose_id.data();
            self.pose_id = pose;
            self.anim.switch(from, pose.data());
        }
    }

    /// Extrapolate position between packets, staying within
    /// `x_min..=x_max` (the scene), and tick the local animation. `dt` is
    /// real seconds.
    pub fn update(&mut self, dt: f32, x_min: i32, x_max: i32) {
        let eased = self.correction * (dt / EASE_S).min(1.0);
        self.correction -= eased;
        self.x = (self.x + self.vx * dt + eased).clamp(x_min as f32, x_max as f32);
        self.pos.x = self.x.round() as i32;
        self.anim.update(self.pose_id.data(), dt);
        self.drips.update(dt, self.wetness, self.pose_id.data(), self.pos, self.mirror_h);
    }

    /// Drawn `raise` pixels up from where it stands.
    pub fn draw(&self, renderer: &mut Renderer, camera_x: i32, raise: i32) {
        let screen_pos = Point::new(self.pos.x - camera_x, self.pos.y - raise);
        draw_pose(
            renderer,
            self.pose_id.data(),
            &self.anim,
            screen_pos,
            self.mirror_h,
            None,
            self.accessory,
        );
        self.drips.draw(renderer, camera_x, raise);
    }
}

/// The local cat's state as a `vst ` frame carries it.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Motion {
    pub x: i32,
    pub pose: PoseId,
    pub mirror: bool,
    /// Walking speed, pixels/second.
    pub vx: f32,
}

/// The other half of [`VisitorCat`]: decides when the peer needs a fresh
/// `vst ` about our cat. It sends the cat's smoothed walking speed and
/// then only what the peer can't guess: a new pose or facing, starting or
/// stopping, the position drifting from where that speed would have
/// carried it, and a heartbeat. That keeps the radio quiet while the
/// visitor still walks smoothly.
pub struct MotionSender {
    /// Last sent; `None` sends on the next tick.
    sent: Option<Motion>,
    since_sent: f32,
    prev_x: i32,
    vx: f32,
    still_for: f32,
}

impl MotionSender {
    /// Measuring from `x`, sending on the first tick.
    pub fn new(x: i32) -> Self {
        Self { sent: None, since_sent: 0.0, prev_x: x, vx: 0.0, still_for: STILL_S }
    }

    /// Send on the next tick: the peer has just arrived and needs to see
    /// our cat.
    pub fn resend(&mut self) {
        self.sent = None;
    }

    /// The cat's smoothed walking speed, px/s (0 when stopped).
    pub fn vx(&self) -> f32 {
        self.vx
    }

    /// The cat was put at `x` without walking there (a scene restored):
    /// measure speed from here.
    pub fn rebase(&mut self, x: i32) {
        self.prev_x = x;
    }

    /// Call every frame with the cat's state; returns a frame to send.
    pub fn tick(&mut self, x: i32, pose: PoseId, mirror: bool, dt: f32) -> Option<Motion> {
        let moved = self.measure(x, dt);
        if !moved && self.sent.is_some_and(|s| s.pose != pose) {
            // A new pose with no step: it has stopped to sit, sniff and
            // so on. Saying so now saves the visitor overshooting.
            self.vx = 0.0;
            self.still_for = STILL_S;
        }
        self.since_sent += dt;
        let due = match self.sent {
            None => true,
            Some(s) => {
                let guess = s.x as f32 + s.vx * self.since_sent;
                s.pose != pose
                    || s.mirror != mirror
                    || (s.vx == 0.0) != (self.vx == 0.0)
                    || (x as f32 - guess).abs() >= DRIFT_PX
                    || self.since_sent >= HEARTBEAT_S
            }
        };
        if !due {
            return None;
        }
        let m = Motion { x, pose, mirror, vx: self.vx };
        self.sent = Some(m);
        self.since_sent = 0.0;
        Some(m)
    }

    /// Update the smoothed speed; returns whether the cat moved.
    fn measure(&mut self, x: i32, dt: f32) -> bool {
        let step = x - self.prev_x;
        self.prev_x = x;
        if dt <= 0.0 || step.abs() > JUMP_PX {
            // A jump isn't walking; the drift it leaves gets it sent.
            return step != 0;
        }
        if step == 0 {
            self.still_for += dt;
            if self.still_for >= STILL_S {
                self.vx = 0.0;
                return false;
            }
        }
        let raw = (step as f32 / dt).clamp(-VX_MAX, VX_MAX);
        let setting_off = self.vx == 0.0 || self.still_for >= STILL_S;
        let turned = (step > 0) != (self.vx > 0.0);
        if step != 0 && (setting_off || turned) {
            // Setting off, or turning round: take this step's speed
            // rather than easing over from the old one.
            self.vx = raw;
        } else {
            self.vx += (raw - self.vx) * (dt / (SPEED_SMOOTH_S + dt));
        }
        if step != 0 {
            self.still_for = 0.0;
        }
        step != 0
    }
}
