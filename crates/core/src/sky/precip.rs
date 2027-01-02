//! Rain and snow falling in the sky. How much of each falls moves
//! steadily towards what the weather calls for, so a shower starts with a
//! few drops and ends with the last of them landing, and rain turning to
//! snow falls as both for a while. Rain slants with the wind, from straight
//! down to nearly 45 degrees, and each drop is drawn along its own path.

use embedded_graphics::prelude::Point;
use heapless::Vec;
#[cfg(not(feature = "desktop"))]
use micromath::F32Ext;

use crate::{
    board::{DISPLAY_H, DISPLAY_W},
    rand::{rand_range_f32, rand_range_u32},
    render::Renderer,
    time_system::Weather,
};

/// Drops in the air in rain and in a storm, and flakes in snow.
const RAIN_DROPS: f32 = 19.0;
const STORM_DROPS: f32 = 48.0;
const SNOW_FLAKES: f32 = 32.0;
const MAX_DROPS: usize = STORM_DROPS as usize;
const MAX_FLAKES: usize = SNOW_FLAKES as usize;
const SCREEN_W: f32 = DISPLAY_W as f32;
/// Drops and flakes more, or fewer, each second while the weather changes.
const RAIN_PER_SEC: f32 = 0.5;
const SNOW_PER_SEC: f32 = 0.6;
/// A storm has arrived, lightning and all, with this much of its rain
/// falling.
const STORM_ARRIVED: f32 = 0.75;

const RAIN_SPEED_Y: f32 = 100.0;
/// How far rain is blown sideways for each pixel it falls (1 would be 45
/// degrees), in the calmest wind and the strongest: rain, then a storm.
const RAIN_SLANT: (f32, f32) = (0.0, 0.5);
const STORM_SLANT: (f32, f32) = (0.35, 0.8);
/// How much a shift in the wind moves that each second.
const SLANT_PER_SEC: f32 = 0.03;
/// A storm's wind gusts, this much each way every so many seconds.
const GUST_SLANT: f32 = 0.1;
const GUST_SECS: f32 = 7.0;
/// How long a raindrop's streak is, from the lightest drizzle to rain.
const STREAK_LENGTH: (f32, f32) = (1.0, 3.0);
const SNOW_SPEED_Y: f32 = 15.0;
const SNOW_DRIFT_SPEED: f32 = 8.0;

/// How much is falling: raindrops and snowflakes in the air, and how far
/// the rain slants.
#[derive(Clone, Copy, PartialEq, Debug)]
pub(super) struct Falling {
    rain: f32,
    snow: f32,
    slant: f32,
}

impl Falling {
    /// What `weather` brings once it has settled in, in this much `wind`
    /// (see [`crate::wind::hourly`]).
    pub(super) fn of(weather: Weather, wind: f32) -> Self {
        let (rain, snow) = match weather {
            Weather::Rain => (RAIN_DROPS, 0.0),
            Weather::Storm => (STORM_DROPS, 0.0),
            Weather::Snow => (0.0, SNOW_FLAKES),
            _ => (0.0, 0.0),
        };
        let (calm, strong) = if weather == Weather::Storm { STORM_SLANT } else { RAIN_SLANT };
        Self { rain, snow, slant: calm + (strong - calm) * wind }
    }

    /// Move `dt` seconds towards what `weather` brings in this much `wind`.
    /// Without the clouds for it (`covered`), it can only ease off.
    pub(super) fn ease(&mut self, weather: Weather, wind: f32, covered: bool, dt: f32) {
        let goal = Self::of(weather, wind);
        if self.rain == 0.0 {
            self.slant = goal.slant;
        } else if goal.rain > 0.0 {
            let step = dt * SLANT_PER_SEC;
            self.slant += (goal.slant - self.slant).clamp(-step, step);
        }
        let toward = |now: f32, goal: f32, step: f32| {
            if goal < now {
                (now - step).max(goal)
            } else if covered {
                (now + step).min(goal)
            } else {
                now
            }
        };
        self.rain = toward(self.rain, goal.rain, dt * RAIN_PER_SEC);
        self.snow = toward(self.snow, goal.snow, dt * SNOW_PER_SEC);
    }

    /// How hard it's raining: 0 is dry, 1 is rain and 2 a storm.
    pub(super) fn rain_heaviness(self) -> f32 {
        if self.rain <= RAIN_DROPS {
            self.rain / RAIN_DROPS
        } else {
            1.0 + (self.rain - RAIN_DROPS) / (STORM_DROPS - RAIN_DROPS)
        }
    }

    pub(super) fn storm_arrived(self) -> bool {
        self.rain >= STORM_DROPS * STORM_ARRIVED
    }

    fn drops(self) -> usize {
        self.rain.ceil() as usize
    }

    fn flakes(self) -> usize {
        self.snow.ceil() as usize
    }
}

#[derive(Clone, Copy)]
struct Drop {
    x: f32,
    y: f32,
    speed_var: f32,
}

impl Drop {
    /// One just above the screen, or anywhere down it if `falling`.
    fn new(rng: &mut u32, falling: bool) -> Self {
        Self { x: start_x(rng), y: start_y(rng, falling), speed_var: rand_range_f32(rng, 0.7, 1.3) }
    }
}

#[derive(Clone, Copy)]
struct Flake {
    x: f32,
    y: f32,
    drift_offset: f32,
    drift_speed: f32,
    speed_var: f32,
}

impl Flake {
    fn new(rng: &mut u32, falling: bool) -> Self {
        Self {
            x: start_x(rng),
            y: start_y(rng, falling),
            drift_offset: rand_range_f32(rng, 0.0, core::f32::consts::TAU),
            drift_speed: rand_range_f32(rng, 1.5, 3.5),
            speed_var: rand_range_f32(rng, 0.6, 1.4),
        }
    }
}

/// Anywhere across the screen. That's as wide as the rain and snow need to
/// be: what blows off one side comes back in on the other, and so it does as
/// the camera pans.
fn start_x(rng: &mut u32) -> f32 {
    rand_range_f32(rng, 0.0, SCREEN_W)
}

fn start_y(rng: &mut u32, falling: bool) -> f32 {
    if falling {
        rand_range_u32(rng, 0, DISPLAY_H as u32 - 1) as f32
    } else {
        -(rand_range_u32(rng, 0, 15) as f32)
    }
}

pub(super) struct Precip {
    falling: Falling,
    drops: Vec<Drop, MAX_DROPS>,
    flakes: Vec<Flake, MAX_FLAKES>,
    /// How far the rain slants this moment, storm gusts and all.
    slant: f32,
}

impl Precip {
    pub(super) const fn new() -> Self {
        Self { falling: Falling { rain: 0.0, snow: 0.0, slant: 0.0 }, drops: Vec::new(), flakes: Vec::new(), slant: 0.0 }
    }

    pub(super) fn falling(&self) -> Falling {
        self.falling
    }

    /// Have `falling` coming down already, all the way down the screen.
    pub(super) fn fill(&mut self, falling: Falling, rng: &mut u32) {
        self.falling = falling;
        self.slant = falling.slant;
        self.drops.clear();
        self.flakes.clear();
        for _ in 0..falling.drops() {
            let _ = self.drops.push(Drop::new(rng, true));
        }
        for _ in 0..falling.flakes() {
            let _ = self.flakes.push(Flake::new(rng, true));
        }
    }

    /// Run it `dt` seconds on, towards `weather` in this much `wind` (see
    /// [`Falling::ease`], for `covered` too), `elapsed` seconds into watching
    /// this sky. New drops start above the screen, and ones no longer wanted
    /// go as they land.
    pub(super) fn update(&mut self, weather: Weather, wind: f32, covered: bool, dt: f32, elapsed: f32, rng: &mut u32) {
        self.falling.ease(weather, wind, covered, dt);
        let stormy = (self.falling.rain_heaviness() - 1.0).max(0.0);
        let gust = (elapsed * core::f32::consts::TAU / GUST_SECS).sin() * GUST_SLANT * stormy;
        self.slant = self.falling.slant + gust;
        let bottom = (DISPLAY_H + 5) as f32;

        let wanted = self.falling.drops();
        let mut i = 0;
        while i < self.drops.len() {
            let excess = self.drops.len() > wanted;
            let p = &mut self.drops[i];
            let fall = RAIN_SPEED_Y * p.speed_var * dt;
            p.y += fall;
            p.x = wrap(p.x + fall * self.slant);
            if p.y > bottom {
                if excess {
                    self.drops.swap_remove(i);
                    continue;
                }
                *p = Drop::new(rng, false);
            }
            i += 1;
        }
        while self.drops.len() < wanted {
            let _ = self.drops.push(Drop::new(rng, false));
        }

        let wanted = self.falling.flakes();
        let mut i = 0;
        while i < self.flakes.len() {
            let excess = self.flakes.len() > wanted;
            let p = &mut self.flakes[i];
            p.y += SNOW_SPEED_Y * p.speed_var * dt;
            let drift = (elapsed * p.drift_speed + p.drift_offset).sin() * SNOW_DRIFT_SPEED;
            p.x = wrap(p.x + drift * dt);
            if p.y > bottom {
                if excess {
                    self.flakes.swap_remove(i);
                    continue;
                }
                *p = Flake::new(rng, false);
            }
            i += 1;
        }
        while self.flakes.len() < wanted {
            let _ = self.flakes.push(Flake::new(rng, false));
        }
    }

    pub(super) fn draw(&self, renderer: &mut Renderer, camera_offset: i32) {
        let (light, full) = STREAK_LENGTH;
        let heaviness = self.falling.rain_heaviness().min(1.0);
        let streak = (light + (full - light) * heaviness + 0.5) as i32;
        for p in &self.drops {
            // Back up the way it came.
            for up in 0..=streak {
                let x = (p.x - up as f32 * self.slant).floor() as i32;
                let at = Point::new((x - camera_offset).rem_euclid(DISPLAY_W), p.y as i32 - up);
                renderer.draw_pixel(at, true);
            }
        }
        for p in &self.flakes {
            let (x, y) = ((p.x as i32 - camera_offset).rem_euclid(DISPLAY_W), p.y as i32);
            if (0..DISPLAY_H).contains(&y) {
                renderer.draw_pixel(Point::new(x, y), true);
            }
        }
    }
}

/// `x` brought back round onto the screen.
fn wrap(x: f32) -> f32 {
    if x < 0.0 {
        x + SCREEN_W
    } else if x >= SCREEN_W {
        x - SCREEN_W
    } else {
        x
    }
}

#[cfg(test)]
impl Precip {
    /// Drops and flakes in the air.
    pub(super) fn counts(&self) -> [usize; 2] {
        [self.drops.len(), self.flakes.len()]
    }
}
