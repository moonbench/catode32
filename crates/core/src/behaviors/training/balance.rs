//! Sociability: an arrow rides an arch with a section marked on it. Left
//! and right nudge the arrow along; the arch is slippery, so let go and it
//! slides downhill, push too long and it overshoots. Keep it over the marked
//! section long enough and the round is won; the mark fills in as you do.
//! A hit narrows the mark, moves it, and makes the arch steeper.

use embedded_graphics::prelude::{Point, Size};
#[cfg(not(feature = "desktop"))]
use micromath::F32Ext;

use super::{Keys, Outcome};
use crate::{rand, render::Renderer};

pub const ROUNDS: u8 = 5;
/// About how long a round takes by hand, for the sim.
#[cfg(feature = "desktop")]
pub const SIM_ROUND_SECS: f32 = 4.5;

/// The arch: a band between two circles around (CX, CY), from -END to +END
/// radians either side of the top.
const CX: i32 = 64;
const CY: i32 = 34;
const R_OUT: i32 = 26;
const R_IN: i32 = 19;
const END: f32 = 1.13;
/// The black dome behind the game, so it reads over any room: past the
/// arrow's outer corners, and down to just below the arch's feet.
const DOME_R: i32 = 34;
const DOME_BOTTOM: i32 = 27;

/// Time over the mark that wins the round, and the time allowed for it.
const HOLD_SECS: f32 = 2.0;
const ROUND_SECS: f32 = 8.0;

/// Pull towards the nearer end, rad/s² at the steepest. Grows with hits.
const GRAVITY_START: f32 = 2.2;
const GRAVITY_STEP: f32 = 0.3;
/// Acceleration while left or right is held, rad/s².
const PUSH: f32 = 3.6;
/// Share of the speed kept each second.
const GRIP: f32 = 0.25;

/// The mark's width in radians.
const MARK_START: f32 = 0.5;
const MARK_STEP: f32 = 0.06;
const MARK_MIN: f32 = 0.28;
/// Where the mark's centre may go, either side of the top.
const MARK_LO: f32 = 0.3;
/// Kept short of the ends, so a cat left to slide never wins.
const MARK_HI: f32 = END - MARK_START / 2.0 - 0.1;

pub struct Balance {
    /// The arrow, radians from the top (positive is right).
    pos: f32,
    vel: f32,
    gravity: f32,
    mark: f32,
    mark_w: f32,
    held: f32,
    timer: f32,
}

impl Balance {
    pub fn new() -> Self {
        Self { pos: 0.0, vel: 0.0, gravity: GRAVITY_START, mark: MARK_LO, mark_w: MARK_START, held: 0.0, timer: 0.0 }
    }

    /// Mark a new section; the arrow stays where it is. The first round
    /// starts it near the top, about to slide away from the mark.
    pub fn start_round(&mut self, round: u8, rng: &mut u32) {
        let side = if rand::rand_bool(rng, 0.5) { 1.0 } else { -1.0 };
        if round == 0 {
            *self = Self::new();
            self.pos = -side * rand::rand_range_f32(rng, 0.03, 0.08);
        }
        self.mark = side * rand::rand_range_f32(rng, MARK_LO, MARK_HI);
        self.held = 0.0;
        self.timer = 0.0;
    }

    fn on_mark(&self) -> bool {
        (self.pos - self.mark).abs() <= self.mark_w / 2.0
    }

    pub fn update(&mut self, keys: Keys, dt: f32) -> Option<Outcome> {
        let push = match (keys.left, keys.right) {
            (true, false) => -PUSH,
            (false, true) => PUSH,
            _ => 0.0,
        };
        self.vel += (self.gravity * self.pos.sin() + push) * dt;
        self.vel *= GRIP.powf(dt);
        self.pos += self.vel * dt;
        if self.pos.abs() >= END {
            self.pos = END.copysign(self.pos);
            self.vel = 0.0;
        }

        self.timer += dt;
        if self.on_mark() {
            self.held += dt;
            if self.held >= HOLD_SECS {
                self.held = HOLD_SECS;
                self.mark_w = (self.mark_w - MARK_STEP).max(MARK_MIN);
                self.gravity += GRAVITY_STEP;
                return Some(Outcome::Hit);
            }
        }
        if self.timer >= ROUND_SECS {
            return Some(Outcome::Miss);
        }
        None
    }

    pub fn draw(&self, renderer: &mut Renderer) {
        for y in 0..=DOME_BOTTOM {
            let dy = CY - y;
            let half = ((DOME_R * DOME_R - dy * dy) as f32).sqrt() as i32;
            renderer.fill_rect_off(Point::new(CX - half, y), Size::new(half as u32 * 2 + 1, 1));
        }
        let (r_in2, r_out2) = (R_IN * R_IN, R_OUT * R_OUT);
        let mark_lo = self.mark - self.mark_w / 2.0;
        // The mark fills in, from its lower end, as the arrow is held there.
        let filled = self.held / HOLD_SECS;
        for dy in -R_OUT..=0 {
            for dx in -R_OUT..=R_OUT {
                let d2 = dx * dx + dy * dy;
                if d2 < r_in2 || d2 > r_out2 {
                    continue;
                }
                let a = (dx as f32).atan2(-dy as f32);
                if a.abs() > END {
                    continue;
                }
                let d = (d2 as f32).sqrt();
                // One pixel of outline all round, end caps included.
                let edge = d > (R_OUT - 1) as f32
                    || d < (R_IN + 1) as f32
                    || a.abs() > END - 1.2 / d;
                let on = if edge {
                    true
                } else if (a - self.mark).abs() <= self.mark_w / 2.0 {
                    // Fill runs from the end nearer the arch's foot.
                    let t = (a - mark_lo) / self.mark_w;
                    let t = if self.mark > 0.0 { 1.0 - t } else { t };
                    t < filled || (dx + dy) & 1 == 0
                } else {
                    false
                };
                renderer.draw_pixel(Point::new(CX + dx, CY + dy), on);
            }
        }
        self.draw_arrow(renderer);
    }

    /// A small triangle outside the arch, pointing in at the arrow's spot.
    fn draw_arrow(&self, renderer: &mut Renderer) {
        let (s, c) = (self.pos.sin(), self.pos.cos());
        // Points along the arch's radius (out) and across it (side).
        let at = |out: f32, side: f32| {
            (CX as f32 + out * s + side * c, CY as f32 - out * c + side * s)
        };
        let tip = at(R_OUT as f32 + 1.5, 0.0);
        let left = at(R_OUT as f32 + 6.5, -3.5);
        let right = at(R_OUT as f32 + 6.5, 3.5);
        let cross = |a: (f32, f32), b: (f32, f32), p: (f32, f32)| {
            (b.0 - a.0) * (p.1 - a.1) - (b.1 - a.1) * (p.0 - a.0)
        };
        let x0 = tip.0.min(left.0).min(right.0).floor() as i32;
        let x1 = tip.0.max(left.0).max(right.0).ceil() as i32;
        let y0 = tip.1.min(left.1).min(right.1).floor() as i32;
        let y1 = tip.1.max(left.1).max(right.1).ceil() as i32;
        for y in y0..=y1 {
            for x in x0..=x1 {
                let p = (x as f32 + 0.5, y as f32 + 0.5);
                let (e0, e1, e2) = (cross(tip, left, p), cross(left, right, p), cross(right, tip, p));
                let inside = (e0 >= 0.0 && e1 >= 0.0 && e2 >= 0.0) || (e0 <= 0.0 && e1 <= 0.0 && e2 <= 0.0);
                if inside {
                    renderer.draw_pixel(Point::new(x, y), true);
                }
            }
        }
    }
}
