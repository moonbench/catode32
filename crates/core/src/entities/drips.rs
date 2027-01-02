//! Water dripping off a wet cat. Each drop gathers at one of its pose's
//! drip points (see [`crate::character::DripPoints`]), then falls to the
//! floor and splashes. Once falling it stays where it is, so a walking cat
//! leaves its drops behind.

use embedded_graphics::prelude::Point;
use heapless::Vec;

use crate::{
    character::{drip_point, drip_points, Pose},
    entities::splash::{self, DRIP_SECS},
    rand::{rand_range_f32, xorshift32},
    render::Renderer,
};

const MAX_DROPS: usize = 10;

/// Seconds between drops: barely damp, then soaked through.
const DAMP_EVERY: (f32, f32) = (1.0, 2.4);
const SOAKED_EVERY: (f32, f32) = (0.1, 0.28);
/// Seconds a drop gathers before it falls.
const GATHER_FOR: (f32, f32) = (0.2, 0.5);
/// Pixels per second per second, and the fastest it gets.
const GRAVITY: f32 = 130.0;
const MAX_SPEED: f32 = 80.0;

#[derive(Clone, Copy)]
enum Stage {
    /// Still on the cat, at this drip point.
    Gathering { point: u8, left: f32 },
    Falling { speed: f32 },
    Splash { age: f32 },
}

#[derive(Clone, Copy)]
struct Drop {
    x: i32,
    y: f32,
    /// The floor under the cat when it let go.
    floor: i32,
    stage: Stage,
}

pub struct Drips {
    drops: Vec<Drop, MAX_DROPS>,
    next_in: f32,
    /// The pose and facing the gathering drops are on.
    on: Option<(&'static Pose, bool)>,
    rng: u32,
}

impl Drips {
    pub const fn new() -> Self {
        // A seed of its own, so a seeded run (the balance sim) plays out the
        // same whether or not anyone is watching the drips.
        Self { drops: Vec::new(), next_in: 0.0, on: None, rng: 0x5EED_D81B }
    }

    /// Run the drops `dt` seconds on, for a cat this wet (0 is dry, 1 is
    /// soaked) standing with its feet at `feet`.
    pub fn update(&mut self, dt: f32, level: f32, pose: &'static Pose, feet: Point, mirror_h: bool) {
        // Another shape, or turned round: what was gathering falls.
        let same = self.on.is_some_and(|(p, m)| m == mirror_h && same_parts(p, pose));
        self.on = Some((pose, mirror_h));

        let mut i = 0;
        while i < self.drops.len() {
            let d = &mut self.drops[i];
            let mut gone = false;
            match &mut d.stage {
                Stage::Gathering { point, left } => {
                    let at = drip_point(pose, feet, mirror_h, *point as usize).filter(|_| same);
                    if let Some(at) = at {
                        (d.x, d.y, d.floor) = (at.x, at.y as f32, feet.y);
                    }
                    *left -= dt;
                    if at.is_none() || *left <= 0.0 {
                        d.stage = Stage::Falling { speed: 0.0 };
                    }
                }
                Stage::Falling { speed } => {
                    *speed = (*speed + GRAVITY * dt).min(MAX_SPEED);
                    d.y += *speed * dt;
                    if d.y as i32 >= d.floor - 1 {
                        d.stage = Stage::Splash { age: 0.0 };
                    }
                }
                Stage::Splash { age } => {
                    *age += dt;
                    gone = *age >= DRIP_SECS;
                }
            }
            if gone {
                self.drops.swap_remove(i);
            } else {
                i += 1;
            }
        }

        if level <= 0.0 {
            self.next_in = 0.0;
            return;
        }
        self.next_in -= dt;
        if self.next_in <= 0.0 {
            let between = |damp: f32, soaked: f32| damp + (soaked - damp) * level.min(1.0);
            self.next_in = rand_range_f32(
                &mut self.rng,
                between(DAMP_EVERY.0, SOAKED_EVERY.0),
                between(DAMP_EVERY.1, SOAKED_EVERY.1),
            );
            self.gather(pose, feet, mirror_h);
        }
    }

    /// Start a drop at one of the pose's points, if it's free.
    fn gather(&mut self, pose: &Pose, feet: Point, mirror_h: bool) {
        let count = drip_points(pose);
        if count == 0 {
            return;
        }
        let i = xorshift32(&mut self.rng) as usize % count;
        let taken = self.drops.iter().any(|d| matches!(d.stage, Stage::Gathering { point, .. } if point as usize == i));
        let Some(at) = drip_point(pose, feet, mirror_h, i).filter(|at| !taken && at.y < feet.y - 1) else {
            return;
        };
        let left = rand_range_f32(&mut self.rng, GATHER_FOR.0, GATHER_FOR.1);
        // With every drop in use, this one just doesn't happen.
        let _ = self.drops.push(Drop {
            x: at.x,
            y: at.y as f32,
            floor: feet.y,
            stage: Stage::Gathering { point: i as u8, left },
        });
    }

    /// Drawn `raise` pixels up from where the cat was said to stand.
    pub fn draw(&self, renderer: &mut Renderer, camera_x: i32, raise: i32) {
        for d in &self.drops {
            let (x, y) = (d.x - camera_x, d.y as i32 - raise);
            match d.stage {
                Stage::Gathering { .. } => renderer.draw_pixel(Point::new(x, y), true),
                Stage::Falling { .. } => {
                    renderer.draw_pixel(Point::new(x, y), true);
                    renderer.draw_pixel(Point::new(x, y - 1), true);
                }
                Stage::Splash { age } => splash::draw(renderer, x, d.floor - raise - 1, age / DRIP_SECS, false),
            }
        }
    }
}

impl Default for Drips {
    fn default() -> Self {
        Self::new()
    }
}

/// Whether two poses differ only in the eyes, so the drip points are the
/// same.
fn same_parts(a: &Pose, b: &Pose) -> bool {
    core::ptr::eq(a.head, b.head) && core::ptr::eq(a.body, b.body) && core::ptr::eq(a.tail, b.tail)
}
