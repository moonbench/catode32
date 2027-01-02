use embedded_graphics::prelude::Point;

use crate::{
    assets::nature::{BUTTERFLY1, FIREFLY, MOTH},
    rand::{child_seed, rand_bool, rand_range_f32, rand_range_u32},
    render::{Renderer, Sprite, SpriteOpts},
};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum FlyerKind {
    Butterfly,
    Moth,
    Firefly,
}

fn sprite_for(kind: FlyerKind) -> &'static Sprite {
    match kind {
        FlyerKind::Butterfly => &BUTTERFLY1,
        FlyerKind::Moth => &MOTH,
        FlyerKind::Firefly => &FIREFLY,
    }
}

pub struct FlyerEntity {
    pub kind: FlyerKind,
    pub x: f32,
    pub y: f32,
    sprite: &'static Sprite,
    anim_counter: f32,
    anim_speed: f32,
    vx: f32,
    vy: f32,
    bounds_left: f32,
    bounds_right: f32,
    bounds_top: f32,
    bounds_bottom: f32,
    direction_timer: f32,
    direction_interval: f32,
    /// Seconds left darting away after a swipe; it doesn't wander meanwhile.
    flee: f32,
    /// On its way in or out: -1 left, +1 right, or 0 just wandering. It
    /// flutters up and down as usual, but keeps going that way, past the
    /// sides of its world if need be...
    course: i8,
    /// ...for this many more seconds.
    course_left: f32,
    /// Pinned under a paw: stays perfectly still.
    pub held: bool,
    rng: u32,
}

/// Darting away from a swipe: how fast (in the same units as the wandering
/// velocity), and for how long.
const FLEE_VX: f32 = 1.4;
const FLEE_VY: f32 = -1.2;
const FLEE_MIN_S: f32 = 2.0;
const FLEE_MAX_S: f32 = 3.0;
/// How fast it goes on its way in or out (fireflies drift along slower),
/// and for how long it keeps coming in.
const COURSE_VX: f32 = 0.7;
const FIREFLY_COURSE_VX: f32 = 0.4;
const COME_IN_MIN_S: f32 = 2.0;
const COME_IN_MAX_S: f32 = 7.0;

impl FlyerEntity {
    pub fn new(kind: FlyerKind, x: f32, y: f32, world_width: i32, parent_rng: &mut u32) -> Self {
        let sprite = sprite_for(kind);
        // Fireflies glow slowly, around 2 fps, each at a slightly different
        // pace so their glows drift apart; the others get a random 7-12 fps.
        let mut local_rng = child_seed(parent_rng);
        let anim_speed = if kind == FlyerKind::Firefly {
            rand_range_f32(&mut local_rng, 1.7, 2.3)
        } else {
            rand_range_u32(&mut local_rng, 7, 12) as f32
        };
        // Each flyer starts at its own point in its animation, heading its
        // own way, and turns on its own schedule.
        let anim_counter = rand_range_f32(&mut local_rng, 0.0, sprite.frames.len() as f32);
        let vx = rand_range_f32(&mut local_rng, -0.5, 0.5);
        let vy = rand_range_f32(&mut local_rng, -0.5, 0.5);
        let direction_interval = rand_range_f32(&mut local_rng, 1.0, 3.0);
        Self {
            kind,
            x,
            y,
            sprite,
            anim_counter,
            anim_speed,
            vx,
            vy,
            bounds_left: 10.0,
            bounds_right: (world_width - 10) as f32,
            bounds_top: 10.0,
            bounds_bottom: 45.0,
            direction_timer: 0.0,
            direction_interval,
            flee: 0.0,
            course: 0,
            course_left: 0.0,
            held: false,
            rng: local_rng,
        }
    }

    pub fn update(&mut self, dt: f32) {
        if self.held {
            return;
        }
        let frame_count = self.sprite.frames.len() as f32;
        self.anim_counter = (self.anim_counter + dt * self.anim_speed) % frame_count;

        if self.flee > 0.0 {
            self.flee -= dt;
            if self.flee <= 0.0 {
                // Calmed down: back to wandering, from a fresh heading.
                self.flee = 0.0;
                self.vx = self.wander_vx();
                self.vy = rand_range_f32(&mut self.rng, -0.5, 0.5);
                self.direction_timer = 0.0;
            }
        } else {
            self.direction_timer += dt;
            if self.course != 0 {
                self.course_left -= dt;
                if self.course_left <= 0.0 && (self.bounds_left..=self.bounds_right).contains(&self.x) {
                    self.course = 0;
                }
            }
        }
        if self.direction_timer >= self.direction_interval {
            self.direction_timer = 0.0;
            self.pick_new_direction();
        }

        self.x += self.vx * dt * 20.0;
        self.y += self.vy * dt * 20.0;

        if self.course != 0 {
            // Free to cross the sides.
        } else if self.x < self.bounds_left {
            self.x = self.bounds_left;
            self.vx = self.vx.abs();
        } else if self.x > self.bounds_right {
            self.x = self.bounds_right;
            self.vx = -self.vx.abs();
        }
        if self.y < self.bounds_top {
            self.y = self.bounds_top;
            // Fleeing, it stays up out of reach rather than bouncing back.
            self.vy = if self.flee > 0.0 { 0.0 } else { self.vy.abs() };
        } else if self.y > self.bounds_bottom {
            self.y = self.bounds_bottom;
            self.vy = -self.vy.abs();
        }
    }

    /// Batted at: dart up and away, `dir` being the way away from the cat.
    pub fn startle(&mut self, dir: i8) {
        self.held = false;
        self.vx = FLEE_VX * dir as f32;
        self.vy = FLEE_VY;
        self.flee = rand_range_f32(&mut self.rng, FLEE_MIN_S, FLEE_MAX_S);
    }

    pub fn fleeing(&self) -> bool {
        self.flee > 0.0
    }

    /// Fly in from off screen, heading `dir`.
    pub fn come_in(&mut self, dir: i8) {
        let secs = rand_range_f32(&mut self.rng, COME_IN_MIN_S, COME_IN_MAX_S);
        self.set_course(dir, secs);
    }

    /// Fly off, heading `dir`, and keep going.
    pub fn leave(&mut self, dir: i8) {
        self.set_course(dir, f32::INFINITY);
    }

    fn set_course(&mut self, dir: i8, secs: f32) {
        self.course = dir;
        self.course_left = secs;
        if self.flee <= 0.0 {
            self.vx = self.wander_vx();
        }
    }

    /// A speed to go sideways at: any, unless it's on its way somewhere.
    fn wander_vx(&mut self) -> f32 {
        if self.course == 0 {
            return rand_range_f32(&mut self.rng, -0.5, 0.5);
        }
        let speed = if self.kind == FlyerKind::Firefly { FIREFLY_COURSE_VX } else { COURSE_VX };
        self.course as f32 * speed * rand_range_f32(&mut self.rng, 0.8, 1.2)
    }

    /// Middle of the sprite, in its layer's world.
    pub fn center(&self) -> (f32, f32) {
        (
            self.x + self.sprite.width as f32 / 2.0,
            self.y + self.sprite.height as f32 / 2.0,
        )
    }

    fn pick_new_direction(&mut self) {
        if rand_bool(&mut self.rng, 0.5) {
            self.vy = rand_range_f32(&mut self.rng, -0.5, 0.5);
        }
        if rand_bool(&mut self.rng, 0.3) {
            self.vx = self.wander_vx();
        }
        self.direction_interval = rand_range_f32(&mut self.rng, 1.0, 3.0);
    }

    pub fn draw(&self, renderer: &mut Renderer, camera_offset: i32) {
        let frame = (self.anim_counter as usize) % self.sprite.frames.len();
        renderer.draw_sprite(
            self.sprite,
            Point::new(self.x as i32 - camera_offset, self.y as i32),
            SpriteOpts {
                frame,
                ..Default::default()
            },
        );
    }
}
