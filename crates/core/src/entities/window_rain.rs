//! Raindrops on a window's glass. On a rainy day they land and sit, and now
//! and then one gathers enough to run down the glass in stops and starts.
//! It leaves a short trail, picks up the drops it passes, and sometimes
//! jogs a pixel sideways. When the rain stops, the drops left sitting dry up.

use embedded_graphics::prelude::Point;
use heapless::Vec;

use crate::{
    rand::{rand_bool, rand_range_f32, xorshift32},
    render::Renderer,
};

const MAX_DROPS: usize = 14;

/// Seconds between new drops: rain, then a storm. Longer in a drizzle, up
/// to as if it were this hard.
const RAIN_EVERY: (f32, f32) = (0.25, 0.7);
const STORM_EVERY: (f32, f32) = (0.08, 0.3);
const LIGHTEST_DRIZZLE: f32 = 0.15;
/// Chance that a new drop runs down: rain, then a storm.
const RAIN_RUNNERS: f32 = 0.30;
const STORM_RUNNERS: f32 = 0.55;
/// Seconds a runner sits before it goes.
const SIT_BEFORE_RUN: (f32, f32) = (0.4, 3.0);
/// Seconds a drop that won't run sits before it dries (half that once the
/// rain stops).
const SIT_RAINING: (f32, f32) = (4.0, 9.0);
/// How fast a runner goes, px/s, between its stalls.
const RUN_SPEED: (f32, f32) = (10.0, 26.0);
/// Seconds between a runner's stalls, and how long each lasts.
const RUN_FOR: (f32, f32) = (0.15, 0.6);
const STALL_FOR: (f32, f32) = (0.05, 0.35);
/// Percent chance, each pixel it runs, a runner jogs a pixel sideways.
const JOG_CHANCE: u32 = 7;
/// Longest trail, px.
const MAX_TRAIL: u8 = 6;
/// Seconds per pixel a trail takes to drain away once its drop reaches the
/// bottom.
const DRAIN_STEP: f32 = 0.12;
/// `jog_y` for a drop that hasn't jogged.
const NO_JOG: i16 = i16::MIN;

/// The glass a window shows, inside its frame.
#[derive(Clone, Copy)]
pub struct Glass {
    pub w: i16,
    pub h: i16,
    /// Rows of it above the top of the screen, where no drops land.
    pub hidden: i16,
}

impl Glass {
    /// The glass of a window whose opening is `win_w` by `win_h` with its
    /// top at `win_y`, inside its frame: a pixel in from it on each side.
    pub const fn of_window(win_y: i32, win_w: i32, win_h: i32) -> Glass {
        Glass { w: (win_w - 2) as i16, h: (win_h - 2) as i16, hidden: -(win_y + 1) as i16 }
    }
}

#[derive(Clone, Copy)]
struct Drop {
    /// Column and head row on the glass.
    x: i16,
    y: f32,
    /// Two pixels tall, else one.
    big: bool,
    running: bool,
    /// Reached the bottom: gone, but its trail is still draining away.
    draining: bool,
    /// Sitting: seconds until it runs (a runner) or dries. Running:
    /// seconds left in this burst (positive) or stall (negative).
    timer: f32,
    /// A runner, once its sitting time is up.
    runner: bool,
    speed: f32,
    /// Pixels of trail behind it.
    trail: u8,
    /// The column it ran down before its last jog sideways, for the trail
    /// above row `jog_y`.
    jog_x: i16,
    jog_y: i16,
}

pub struct WindowRain {
    glass: Option<Glass>,
    drops: Vec<Drop, MAX_DROPS>,
    next_in: f32,
    rng: u32,
}

impl WindowRain {
    pub const fn new() -> Self {
        Self { glass: None, drops: Vec::new(), next_in: 0.0, rng: 0x5EED_D209 }
    }

    /// This room has a window with `glass`. Starts it dry.
    pub fn set_glass(&mut self, glass: Glass) {
        self.glass = Some(glass);
        self.drops.clear();
    }

    /// Run the drops `dt` seconds on. The more `heaviness` (0 is dry, 1 is
    /// rain and 2 a storm), the more drops, and the more of them running.
    pub fn update(&mut self, dt: f32, heaviness: f32) {
        let Some(glass) = self.glass else {
            return;
        };
        let raining = heaviness > 0.0;
        if raining {
            self.next_in -= dt;
            if self.next_in <= 0.0 {
                let storm = (heaviness - 1.0).clamp(0.0, 1.0);
                let between = |rain: f32, stormy: f32| rain + (stormy - rain) * storm;
                let every = rand_range_f32(
                    &mut self.rng,
                    between(RAIN_EVERY.0, STORM_EVERY.0),
                    between(RAIN_EVERY.1, STORM_EVERY.1),
                );
                self.next_in = every / heaviness.clamp(LIGHTEST_DRIZZLE, 1.0);
                self.spawn(glass, between(RAIN_RUNNERS, STORM_RUNNERS));
            }
        }
        let rng = &mut self.rng;
        let mut i = 0;
        while i < self.drops.len() {
            let mut d = self.drops[i];
            let mut gone = false;
            if !d.running {
                // Drying out faster once the rain stops.
                d.timer -= if raining || d.runner { dt } else { dt * 2.0 };
                if d.timer <= 0.0 {
                    if d.runner {
                        d.running = true;
                        d.timer = rand_range_f32(rng, RUN_FOR.0, RUN_FOR.1);
                        d.speed = rand_range_f32(rng, RUN_SPEED.0, RUN_SPEED.1);
                    } else {
                        gone = true;
                    }
                }
            } else if d.draining {
                // Its trail drains away from the top down.
                d.timer -= dt;
                if d.timer <= 0.0 {
                    d.timer += DRAIN_STEP;
                    match d.trail {
                        0 => gone = true,
                        _ => d.trail -= 1,
                    }
                }
            } else {
                d.timer -= dt;
                if d.timer > 0.0 {
                    let before = d.y as i16;
                    d.y += d.speed * dt;
                    for row in before..d.y as i16 {
                        d.trail = (d.trail + 1).min(MAX_TRAIL);
                        if xorshift32(rng) % 100 < JOG_CHANCE {
                            let step = if xorshift32(rng) & 1 == 0 { -1 } else { 1 };
                            // The trail above stays on the old line.
                            d.jog_x = d.x;
                            d.jog_y = row + 1;
                            d.x = (d.x + step).clamp(0, glass.w - 1);
                        }
                    }
                    if d.y >= (glass.h - 1) as f32 {
                        d.y = (glass.h - 1) as f32;
                        d.draining = true;
                        d.timer = DRAIN_STEP;
                    }
                } else if d.timer < -rand_range_f32(rng, STALL_FOR.0, STALL_FOR.1) {
                    d.timer = rand_range_f32(rng, RUN_FOR.0, RUN_FOR.1);
                }
            }
            if gone {
                self.drops.swap_remove(i);
                continue;
            }
            self.drops[i] = d;
            i += 1;
        }
        // Runners pick up the sitting drops they run into, and grow.
        let mut j = 0;
        while j < self.drops.len() {
            let o = self.drops[j];
            let hit = if o.running {
                None
            } else {
                self.drops
                    .iter()
                    .position(|d| d.running && !d.draining && (o.x - d.x).abs() <= 1 && (o.y as i16 - d.y as i16).abs() <= 1)
            };
            if let Some(k) = hit {
                let d = &mut self.drops[k];
                d.big = true;
                d.speed = (d.speed + 4.0).min(RUN_SPEED.1);
                self.drops.swap_remove(j);
                continue;
            }
            j += 1;
        }
    }

    fn spawn(&mut self, glass: Glass, runners: f32) {
        let top = glass.hidden.max(0) + 1;
        let bottom = glass.h - 6;
        if self.drops.is_full() || glass.w < 4 || bottom <= top {
            return;
        }
        let rng = &mut self.rng;
        let x = (xorshift32(rng) % glass.w as u32) as i16;
        let y = (top + (xorshift32(rng) % (bottom - top) as u32) as i16) as f32;
        let runner = rand_bool(rng, runners);
        let timer = if runner {
            rand_range_f32(rng, SIT_BEFORE_RUN.0, SIT_BEFORE_RUN.1)
        } else {
            rand_range_f32(rng, SIT_RAINING.0, SIT_RAINING.1)
        };
        let big = runner || xorshift32(rng) % 3 == 0;
        let _ = self.drops.push(Drop {
            x,
            y,
            big,
            running: false,
            draining: false,
            timer,
            runner,
            speed: 0.0,
            trail: 0,
            jog_x: x,
            jog_y: NO_JOG,
        });
    }

    /// Draw the drops on glass whose top-left is at screen `(gx, gy)`.
    pub fn draw(&self, renderer: &mut Renderer, gx: i32, gy: i32) {
        for d in &self.drops {
            let y = d.y as i16;
            if !d.draining {
                renderer.draw_pixel(Point::new(gx + d.x as i32, gy + y as i32), true);
                if d.big {
                    renderer.draw_pixel(Point::new(gx + d.x as i32, gy + y as i32 - 1), true);
                }
            }
            // A dotted trail, on the line it ran down.
            let mut k = 3;
            while k <= d.trail as i16 + 1 {
                let row = y - k;
                let x = if row < d.jog_y { d.jog_x } else { d.x };
                renderer.draw_pixel(Point::new(gx + x as i32, gy + row as i32), true);
                k += 2;
            }
        }
    }
}

impl Default for WindowRain {
    fn default() -> Self {
        Self::new()
    }
}
