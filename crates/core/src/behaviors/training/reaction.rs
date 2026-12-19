//! Fitness: an arrow sweeps back and forth over a bar. Press A while it's
//! over the filled zone. A hit shrinks the zone, moves it, and speeds the
//! arrow up.

use embedded_graphics::prelude::{Point, Size};

use super::{Keys, Outcome};
use crate::{rand, render::Renderer};

pub const ROUNDS: u8 = 6;
/// About how long a round takes by hand, for the sim.
#[cfg(feature = "desktop")]
pub const SIM_ROUND_SECS: f32 = 2.5;

const BAR_X: i32 = 24;
const BAR_Y: i32 = 9;
const BAR_W: i32 = 80;
const BAR_H: i32 = 7;
/// The arrow's tip and the zone stay inside the outline.
const INNER_LO: f32 = (BAR_X + 2) as f32;
const INNER_HI: f32 = (BAR_X + BAR_W - 3) as f32;

const ZONE_START: i32 = 32;
const ZONE_SHRINK: i32 = 5;
const ZONE_MIN: i32 = 10;

/// Arrow speed in px/s. The game runs at 12 FPS, so this is 2 px a frame
/// at the start and 3 at the most: slow enough to line up on a narrow zone.
const SPEED_START: f32 = 24.0;
const SPEED_STEP: f32 = 3.0;
const SPEED_MAX: f32 = 36.0;

/// Passes across the bar before an unanswered round is a miss.
const MAX_PASSES: u8 = 4;

/// The down-pointing arrow, 7 px wide.
const ARROW: [&[i32]; 4] = [&[0, 1, 2, 3, 4, 5, 6], &[1, 2, 3, 4, 5], &[2, 3, 4], &[3]];

pub struct Reaction {
    arrow_x: f32,
    dir: f32,
    speed: f32,
    zone_x: i32,
    zone_w: i32,
    passes: u8,
}

impl Reaction {
    pub fn new() -> Self {
        Self {
            arrow_x: INNER_LO,
            dir: 1.0,
            speed: SPEED_START,
            zone_x: BAR_X + 2,
            zone_w: ZONE_START,
            passes: 0,
        }
    }

    /// Put the zone somewhere new. The arrow carries on from where it is.
    pub fn start_round(&mut self, rng: &mut u32) {
        let lo = INNER_LO as u32;
        let hi = (INNER_HI as i32 + 1 - self.zone_w) as u32;
        self.zone_x = rand::rand_range_u32(rng, lo, hi) as i32;
        self.passes = 0;
    }

    pub fn update(&mut self, keys: Keys, dt: f32) -> Option<Outcome> {
        if keys.a_pressed {
            let x = self.arrow_x as i32;
            let hit = x >= self.zone_x && x < self.zone_x + self.zone_w;
            if hit {
                self.zone_w = (self.zone_w - ZONE_SHRINK).max(ZONE_MIN);
                self.speed = (self.speed + SPEED_STEP).min(SPEED_MAX);
                return Some(Outcome::Hit);
            }
            return Some(Outcome::Miss);
        }
        self.arrow_x += self.dir * self.speed * dt;
        if self.arrow_x >= INNER_HI {
            self.arrow_x = INNER_HI;
            self.dir = -1.0;
            self.passes += 1;
        } else if self.arrow_x <= INNER_LO {
            self.arrow_x = INNER_LO;
            self.dir = 1.0;
            self.passes += 1;
        }
        if self.passes >= MAX_PASSES {
            return Some(Outcome::Miss);
        }
        None
    }

    pub fn draw(&self, renderer: &mut Renderer) {
        renderer.fill_rect_off(Point::new(BAR_X - 1, 0), Size::new(BAR_W as u32 + 2, (BAR_Y + BAR_H + 1) as u32));
        renderer.draw_rect(Point::new(BAR_X, BAR_Y), Size::new(BAR_W as u32, BAR_H as u32), false);
        renderer.draw_rect(
            Point::new(self.zone_x, BAR_Y + 2),
            Size::new(self.zone_w as u32, (BAR_H - 4) as u32),
            true,
        );
        let ax = self.arrow_x as i32 - 3;
        for (row, cols) in ARROW.iter().enumerate() {
            for &c in cols.iter() {
                renderer.draw_pixel(Point::new(ax + c, 3 + row as i32), true);
            }
        }
    }
}
