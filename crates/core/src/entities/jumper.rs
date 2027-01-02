use core::f32::consts::PI;

use embedded_graphics::prelude::Point;
#[cfg(not(feature = "desktop"))]
use micromath::F32Ext;

use crate::{
    assets::nature::{
        FROG_IDLE, FROG_LEAP, FROG_MID, GRASSHOPPER_IDLE, GRASSHOPPER_LEAP, GRASSHOPPER_MID,
    },
    rand::{rand_bool, rand_range_f32, rand_range_u32, child_seed},
    render::{Renderer, Sprite, SpriteOpts},
};

const HOP_DURATION: f32 = 0.45;
const HOP_DISTANCE: f32 = 22.0;
/// Hops away from a swipe: quicker and longer, a few in a row.
const FLEE_HOP_DURATION: f32 = 0.3;
const FLEE_HOP_DISTANCE: f32 = 30.0;
const FLEE_HOPS_MIN: u32 = 3;
const FLEE_HOPS_MAX: u32 = 4;
const HOPS_MIN: u32 = 1;
const HOPS_MAX: u32 = 3;
const IDLE_MIN: f32 = 2.0;
const IDLE_MAX: f32 = 7.0;
/// Rests on the way out are shorter.
const LEAVE_IDLE_MIN: f32 = 0.3;
const LEAVE_IDLE_MAX: f32 = 1.5;
/// How far past either world edge a jumper goes before it's gone. It
/// spawns closer in than this, just out of sight.
const EDGE_MARGIN: f32 = 30.0;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum JumperKind {
    Frog,
    Grasshopper,
}

fn sprites_for(kind: JumperKind) -> [&'static Sprite; 3] {
    match kind {
        JumperKind::Frog => [&FROG_IDLE, &FROG_MID, &FROG_LEAP],
        JumperKind::Grasshopper => [&GRASSHOPPER_IDLE, &GRASSHOPPER_MID, &GRASSHOPPER_LEAP],
    }
}

fn arc_height(kind: JumperKind) -> f32 {
    match kind {
        JumperKind::Frog => 7.0,
        JumperKind::Grasshopper => 4.0,
    }
}

pub struct JumperEntity {
    pub kind: JumperKind,
    pub x: f32,
    pub direction: i8,
    pub despawned: bool,
    /// Pinned under a paw: stays perfectly still.
    pub held: bool,
    /// Hopping away from a swipe.
    fleeing: bool,
    /// The ground row of its layer.
    floor_y: i32,
    world_right: f32,
    sprites: [&'static Sprite; 3],
    arc_height: f32,
    hopping: bool,
    hop_progress: f32,
    hops_remaining: u32,
    idle_timer: f32,
    arc_offset: f32,
    pose: u8,
    /// Which way to turn once the hop it was startled in lands (0: none).
    flee_dir: i8,
    /// Off for good this way (0: staying).
    leaving: i8,
    rng: u32,
}

impl JumperEntity {
    /// `world_width` is that of the layer it's on, and `floor_y` that
    /// layer's ground row.
    pub fn new(kind: JumperKind, x: f32, direction: i8, world_width: i32, floor_y: i32, parent_rng: &mut u32) -> Self {
        let mut local_rng = child_seed(parent_rng);
        Self {
            kind,
            x,
            direction,
            despawned: false,
            held: false,
            fleeing: false,
            floor_y,
            world_right: world_width as f32 + EDGE_MARGIN,
            sprites: sprites_for(kind),
            arc_height: arc_height(kind),
            hopping: false,
            hop_progress: 0.0,
            hops_remaining: 0,
            idle_timer: rand_range_f32(&mut local_rng, 0.2, 1.2),
            arc_offset: 0.0,
            pose: 0,
            flee_dir: 0,
            leaving: 0,
            rng: local_rng,
        }
    }

    fn hop_duration(&self) -> f32 {
        if self.fleeing { FLEE_HOP_DURATION } else { HOP_DURATION }
    }

    fn hop_distance(&self) -> f32 {
        if self.fleeing { FLEE_HOP_DISTANCE } else { HOP_DISTANCE }
    }

    /// Batted at: hop away, `dir` being the way away from the cat. One
    /// already in the air lands first, then turns and goes.
    pub fn startle(&mut self, dir: i8) {
        self.held = false;
        self.fleeing = true;
        self.hops_remaining = rand_range_u32(&mut self.rng, FLEE_HOPS_MIN, FLEE_HOPS_MAX);
        if !self.hopping || self.hop_progress < 0.2 {
            // Still on the ground: off at once.
            self.direction = dir;
            self.hopping = true;
            self.hop_progress = 0.0;
        } else {
            // Mid-hop: count this one, the rest go the right way.
            self.hops_remaining += 1;
            self.flee_dir = dir;
        }
    }

    pub fn fleeing(&self) -> bool {
        self.fleeing
    }

    /// Hop off, heading `dir`, and keep going. It lands first if it's in
    /// the air.
    pub fn leave(&mut self, dir: i8) {
        self.leaving = dir;
        if !self.hopping {
            self.direction = dir;
            self.idle_timer = self.idle_timer.min(rand_range_f32(&mut self.rng, LEAVE_IDLE_MIN, LEAVE_IDLE_MAX));
        }
    }

    /// Middle of the sprite, in its layer's world.
    pub fn center(&self) -> (f32, f32) {
        let sprite = self.sprites[self.pose as usize];
        let bottom = (self.floor_y - 2) as f32 - self.arc_offset;
        (self.x, bottom - sprite.height as f32 / 2.0)
    }

    pub fn update(&mut self, dt: f32) {
        if self.held {
            return;
        }
        if self.hopping {
            self.hop_progress += dt / self.hop_duration();
            if self.hop_progress >= 1.0 {
                self.hop_progress = 0.0;
                self.arc_offset = 0.0;
                self.pose = 0;
                self.hops_remaining = self.hops_remaining.saturating_sub(1);
                if self.fleeing && self.flee_dir != 0 {
                    self.direction = self.flee_dir;
                    self.flee_dir = 0;
                }
                if self.hops_remaining == 0 {
                    self.hopping = false;
                    self.fleeing = false;
                    if self.leaving != 0 {
                        self.direction = self.leaving;
                        self.idle_timer = rand_range_f32(&mut self.rng, LEAVE_IDLE_MIN, LEAVE_IDLE_MAX);
                    } else {
                        self.idle_timer = rand_range_f32(&mut self.rng, IDLE_MIN, IDLE_MAX);
                        if rand_bool(&mut self.rng, 0.25) {
                            self.direction = -self.direction;
                        }
                    }
                }
            } else {
                let p = self.hop_progress;
                self.pose = if p < 0.2 {
                    0
                } else if p < 0.45 {
                    1
                } else if p < 0.75 {
                    2
                } else if p < 0.9 {
                    1
                } else {
                    0
                };
                self.arc_offset = if (0.2..=0.9).contains(&p) {
                    let arc_p = (p - 0.2) / 0.7;
                    (arc_p * PI).sin() * self.arc_height
                } else {
                    0.0
                };
                self.x += (self.direction as f32) * (self.hop_distance() / self.hop_duration()) * dt;
            }
        } else {
            self.idle_timer -= dt;
            if self.idle_timer <= 0.0 {
                self.hopping = true;
                self.hop_progress = 0.0;
                self.hops_remaining = rand_range_u32(&mut self.rng, HOPS_MIN, HOPS_MAX);
            }
        }

        if self.x < -EDGE_MARGIN || self.x > self.world_right {
            self.despawned = true;
        }
    }

    pub fn draw(&self, renderer: &mut Renderer, camera_offset: i32) {
        if self.despawned {
            return;
        }
        let sprite = self.sprites[self.pose as usize];
        let draw_x = self.x as i32 - sprite.width as i32 / 2 - camera_offset;
        let draw_y = self.floor_y - sprite.height as i32 - self.arc_offset as i32 - 1;
        renderer.draw_sprite(
            sprite,
            Point::new(draw_x, draw_y),
            SpriteOpts {
                mirror_h: self.direction > 0,
                ..Default::default()
            },
        );
    }
}
