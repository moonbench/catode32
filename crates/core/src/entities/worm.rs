//! A worm inching along the ground. Its frames wriggle in place, and each
//! time they loop round it has moved 1px in the way it's heading (the art
//! faces left; it's mirrored to go right). Now and then it stops for a
//! rest, or turns back. Batting at it does nothing: it just carries on.

use embedded_graphics::prelude::Point;

use crate::{
    assets::nature::WORM,
    rand::{child_seed, rand_bool, rand_range_f32},
    render::{Renderer, SpriteOpts},
};

/// Frames per second while it's wriggling.
const FPS_MIN: f32 = 4.0;
const FPS_MAX: f32 = 6.0;
/// Chance, at the end of each loop, that it stops for a rest, and how long.
const REST_CHANCE: f32 = 0.08;
const REST_MIN_S: f32 = 2.0;
const REST_MAX_S: f32 = 7.0;
/// Chance, at the end of each loop, that it turns back.
const TURN_CHANCE: f32 = 0.03;

pub struct WormEntity {
    /// Left edge of the sprite, in its layer's world.
    pub x: i32,
    /// -1 heading left, +1 right.
    pub dir: i8,
    /// The ground row it lies on.
    floor_y: i32,
    /// How far right its left edge may go.
    x_max: i32,
    frame: usize,
    frame_timer: f32,
    fps: f32,
    rest: f32,
    /// Off for good: no more resting or turning back, even at the edge.
    leaving: bool,
    /// Pinned under a paw: stays perfectly still.
    pub held: bool,
    rng: u32,
}

impl WormEntity {
    pub fn new(x: i32, dir: i8, world_width: i32, floor_y: i32, parent_rng: &mut u32) -> Self {
        let mut rng = child_seed(parent_rng);
        let fps = rand_range_f32(&mut rng, FPS_MIN, FPS_MAX);
        let frame = (rand_range_f32(&mut rng, 0.0, WORM.frames.len() as f32) as usize) % WORM.frames.len();
        Self {
            x,
            dir,
            floor_y,
            x_max: world_width - WORM.width as i32,
            frame,
            frame_timer: 0.0,
            fps,
            rest: 0.0,
            leaving: false,
            held: false,
            rng,
        }
    }

    pub fn update(&mut self, dt: f32) {
        if self.held {
            return;
        }
        if self.rest > 0.0 {
            self.rest -= dt;
            return;
        }
        self.frame_timer += dt * self.fps;
        while self.frame_timer >= 1.0 {
            self.frame_timer -= 1.0;
            self.frame += 1;
            if self.frame >= WORM.frames.len() {
                self.frame = 0;
                self.end_loop();
                if self.rest > 0.0 {
                    self.frame_timer = 0.0;
                    break;
                }
            }
        }
    }

    /// Inch off, heading `dir`, and keep going.
    pub fn leave(&mut self, dir: i8) {
        self.dir = dir;
        self.rest = 0.0;
        self.leaving = true;
    }

    /// One wriggle done: it's 1px along. Maybe rest or turn round.
    fn end_loop(&mut self) {
        self.x += self.dir as i32;
        if self.leaving {
            return;
        }
        if (self.x <= 0 && self.dir < 0) || (self.x >= self.x_max && self.dir > 0) {
            self.dir = -self.dir;
        } else if rand_bool(&mut self.rng, TURN_CHANCE) {
            self.dir = -self.dir;
        }
        if rand_bool(&mut self.rng, REST_CHANCE) {
            self.rest = rand_range_f32(&mut self.rng, REST_MIN_S, REST_MAX_S);
        }
    }

    /// Middle of the worm, in its layer's world.
    pub fn center(&self) -> (f32, f32) {
        (self.x as f32 + WORM.width as f32 / 2.0, (self.floor_y - 1) as f32)
    }

    pub fn draw(&self, renderer: &mut Renderer, camera_offset: i32) {
        renderer.draw_sprite(
            &WORM,
            Point::new(self.x - camera_offset, self.floor_y - WORM.height as i32 + 1),
            SpriteOpts {
                frame: self.frame,
                mirror_h: self.dir > 0,
                ..Default::default()
            },
        );
    }
}
