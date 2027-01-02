//! Wind blowing the plants and grass about outdoors. Gusts travel left to
//! right, the way the clouds go, so each one passes from plant to plant.
//! Nothing is drawn specially for it: every row of a sprite is pushed
//! sideways a little, the top most and the root not at all
//! (see [`crate::render::Renderer::draw_sprite_swayed`]).

use core::f32::consts::TAU;
#[cfg(not(feature = "desktop"))]
use micromath::F32Ext;

use crate::{
    context::GameContext,
    rand::rand_f32,
    time_system::{Weather, MOON_PHASE_DAYS},
};

/// World px from one gust to the next, and how fast they travel (px/s).
const GUST_LENGTH: f32 = 110.0;
const GUST_SPEED: f32 = 45.0;
/// Seconds from one strong spell to the next, and how much of the wind is
/// left in the lull between.
const SWELL_SECS: f32 = 11.0;
const SWELL_LULL: f32 = 0.55;
/// The small quick shiver on top: its length (px) and turns per second.
const FLUTTER_LENGTH: f32 = 37.0;
const FLUTTER_RATE: f32 = 1.3;
/// What a bend is made of: a steady lean, the gust, and the shiver.
const LEAN: f32 = 0.1;
const GUST: f32 = 0.9;
const FLUTTER: f32 = 0.2;
/// The furthest plants bend back against the wind, and with it.
const BEND_MIN: f32 = -0.35;
const BEND_MAX: f32 = 1.0;
/// How much harder it blows while new weather is coming in.
const FRONT_GUST: f32 = 0.4;
/// How quickly the wind picks up and dies down when the weather changes.
const EASE: f32 = 0.5;
/// Any weaker than this is no wind at all.
const CALM: f32 = 0.02;
/// How far the top of a plant moves at full bend: this much, plus more for
/// each px of height, up to a limit (px). Neighbouring rows must stay
/// within 1 px of each other or stems come apart.
const TIP_BASE: f32 = 1.0;
const TIP_PER_PX: f32 = 0.09;
const TIP_MAX: f32 = 4.0;

/// How much harder rain and storms blow in their strongest `hourly` wind
/// than in their calmest.
const HOURLY_RANGE: f32 = 0.6;

/// How strong the wind is this hour, in weather whose wind varies: 0 is its
/// calmest and 1 its strongest. It comes from the clock and the moon where
/// we are, so it's the same in every room and for both pets on a playdate.
pub fn hourly(ctx: &GameContext) -> f32 {
    let day = ctx.moon_phase as u32 * MOON_PHASE_DAYS + ctx.moon_day();
    let hour = day * 24 + ctx.time_hours as u32;
    rand_f32(&mut hour.wrapping_mul(2_654_435_761).wrapping_add(1))
}

/// How hard the wind blows when it's this strong for the hour, and how
/// quickly its gusts go by.
fn blow(weather: Weather, hourly: f32) -> (f32, f32) {
    let varied = |middle: f32| middle + HOURLY_RANGE * (hourly - 0.5);
    match weather {
        Weather::Windy => (1.0, 1.0),
        Weather::Rain => (varied(0.6), 0.8),
        Weather::Storm => (varied(1.35), 1.6),
        _ => (0.0, 1.0),
    }
}

pub struct Wind {
    strength: f32,
    /// Radians, each wrapped to one turn.
    gust: f32,
    swell: f32,
    flutter: f32,
}

impl Wind {
    pub const fn new() -> Self {
        Self { strength: 0.0, gust: 0.0, swell: 0.0, flutter: 0.0 }
    }

    /// Already blowing as hard as `weather` does this hour (see [`hourly`]),
    /// on arriving somewhere. `None` is indoors.
    pub fn set(&mut self, weather: Option<Weather>, hourly: f32) {
        self.strength = weather.map_or(0.0, |w| blow(w, hourly).0);
    }

    /// Blow on for `dt` seconds. `front` is how hard new weather is coming
    /// in, 0 (not) to 1.
    pub fn update(&mut self, weather: Option<Weather>, hourly: f32, front: f32, dt: f32) {
        let (usual, speed) = weather.map_or((0.0, 1.0), |w| blow(w, hourly));
        let target = if weather.is_some() { usual + FRONT_GUST * front } else { 0.0 };
        self.strength += (target - self.strength) * (dt * EASE).min(1.0);
        let turn = |phase: f32, per_sec: f32| (phase + dt * speed * per_sec * TAU) % TAU;
        self.gust = turn(self.gust, GUST_SPEED / GUST_LENGTH);
        self.swell = turn(self.swell, 1.0 / SWELL_SECS);
        self.flutter = turn(self.flutter, FLUTTER_RATE);
    }

    /// How far something rooted at `world_x` is bent over: 1 is all the way
    /// with the wind (rightward), below 0 is springing back, and exactly 0
    /// is no wind.
    pub fn bend_at(&self, world_x: i32) -> f32 {
        if self.strength < CALM {
            return 0.0;
        }
        let x = world_x as f32 * TAU;
        // Squared, so gusts are short with a longer rest between.
        let gust = 0.5 + 0.5 * (x / GUST_LENGTH - self.gust).sin();
        let swell = SWELL_LULL + (1.0 - SWELL_LULL) * (0.5 + 0.5 * self.swell.sin());
        let flutter = (x / FLUTTER_LENGTH - self.flutter).sin();
        let bend = swell * (LEAN + GUST * gust * gust) + FLUTTER * flutter;
        (self.strength * bend).clamp(BEND_MIN, BEND_MAX)
    }
}

/// How far sideways (px) to push the row `up` px above the root of
/// something `height` rows tall, bent over by `bend`.
pub fn row_shift(bend: f32, up: i32, height: i32) -> i32 {
    if bend == 0.0 || up <= 0 || height < 2 {
        return 0;
    }
    let along = up as f32 / (height - 1) as f32;
    let tip = (TIP_BASE + TIP_PER_PX * height as f32).min(TIP_MAX);
    (tip * bend * along * along).round() as i32
}
