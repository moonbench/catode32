//! The Weather Station: a store purchase that unlocks the full forecast and
//! stands in the yard. The weather itself is simulated whether or not the
//! station is owned; the station only decides what the Forecast page shows.
//!
//! Once it is a couple of in-game years old, each new storm (and, less
//! often, each new windy spell) may damage it. A damaged station locks the
//! full forecast again until it is repaired at the store.

use crate::{context::GameContext, time_system::Weather};

/// No wear before this age.
pub const WEAR_START_DAYS: u32 = 2 * 365;
/// The storm chance stops rising at this age.
pub const WEAR_FULL_DAYS: u32 = 5 * 365;

/// Chances are out of this many.
pub const CHANCE_SCALE: u32 = 100_000;
/// Damage chance per new storm once fully worn: 1%. It rises linearly from
/// 0 at `WEAR_START_DAYS`. There are roughly 80 new storms and 500 new windy
/// spells a year, so this breaks a station at a median of ~3.5 years, with
/// ~94% broken by 5 years (simulated over 2,000 cats).
const STORM_CHANCE_FULL: u32 = 1_000;
/// A windy spell is this many times less likely to damage it than a storm.
const WINDY_DIVISOR: u32 = 5;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct WeatherStation {
    pub owned: bool,
    pub damaged: bool,
    /// `day_number` when it was bought or last repaired.
    pub installed_day: u32,
}

impl WeatherStation {
    /// Owned and not damaged: the full forecast is available.
    pub fn working(&self) -> bool {
        self.owned && !self.damaged
    }

    pub fn install(&mut self, day: u32) {
        self.owned = true;
        self.damaged = false;
        self.installed_day = day;
    }

    /// A repair is as good as new, so the wear clock restarts.
    pub fn repair(&mut self, day: u32) {
        self.install(day);
    }

    pub fn age_days(&self, day: u32) -> u32 {
        day.saturating_sub(self.installed_day)
    }
}

/// Chance, out of `CHANCE_SCALE`, that a new spell of `weather` damages a
/// station that is `age_days` old.
pub fn damage_chance(age_days: u32, weather: Weather) -> u32 {
    let span = WEAR_FULL_DAYS - WEAR_START_DAYS;
    let into = age_days.saturating_sub(WEAR_START_DAYS).min(span);
    let storm = STORM_CHANCE_FULL * into / span;
    match weather {
        Weather::Storm => storm,
        Weather::Windy => storm / WINDY_DIVISOR,
        _ => 0,
    }
}

/// Called by the weather system when a new spell of `weather` begins.
/// `roll` is a deterministic random number; its value mod `CHANCE_SCALE` is
/// compared against the chance.
pub fn on_weather_spell(ctx: &mut GameContext, weather: Weather, roll: u32) {
    let station = &mut ctx.weather_station;
    if !station.working() {
        return;
    }
    let chance = damage_chance(station.age_days(ctx.day_number), weather);
    if roll % CHANCE_SCALE < chance {
        station.damaged = true;
        log!(World, "the weather station broke in the {:?}", weather);
    }
}

/// Anemometer speed in frames per second (8 frames per turn).
pub fn spin_fps(weather: Weather) -> f32 {
    match weather {
        Weather::Clear => 2.0,
        Weather::Cloudy | Weather::Snow => 3.0,
        Weather::Overcast => 4.0,
        Weather::Rain => 6.0,
        Weather::Windy => 12.0,
        Weather::Storm => 20.0,
    }
}

/// Wind vane frames, from pointing with the clouds (0) to pointing against
/// them (5).
pub const VANE_FRAMES: usize = 6;

/// How the vane moves in one kind of weather.
struct VaneWind {
    /// Relative chance of each frame as the next heading.
    weights: [u8; VANE_FRAMES],
    /// Seconds a heading holds before the wind shifts.
    hold: (f32, f32),
    /// Frames per second while swinging to a new heading.
    swing_fps: f32,
}

fn vane_wind(weather: Weather) -> VaneWind {
    match weather {
        Weather::Clear => VaneWind { weights: [10, 4, 1, 0, 0, 0], hold: (1.0, 2.5), swing_fps: 4.0 },
        Weather::Cloudy | Weather::Overcast | Weather::Snow => {
            VaneWind { weights: [8, 4, 2, 0, 0, 0], hold: (0.8, 2.0), swing_fps: 5.0 }
        }
        Weather::Rain => VaneWind { weights: [7, 4, 2, 0, 0, 0], hold: (0.6, 1.6), swing_fps: 6.0 },
        Weather::Windy => VaneWind { weights: [10, 6, 4, 2, 1, 1], hold: (0.15, 0.6), swing_fps: 12.0 },
        Weather::Storm => VaneWind { weights: [8, 6, 4, 3, 2, 2], hold: (0.05, 0.35), swing_fps: 18.0 },
    }
}

/// The wind vane: it holds a heading for a while, then the wind shifts and
/// it swings one frame at a time to a new one. Headings are weighted toward
/// pointing with the clouds; calm weather only wiggles it a little, while
/// wind and storms send it all the way round, more often and faster.
#[derive(Clone, Copy, Debug, Default)]
pub struct WindVane {
    frame: u8,
    target: u8,
    /// Seconds left before the wind shifts, once at the target.
    hold: f32,
    /// Progress toward the next frame while swinging.
    step: f32,
}

impl WindVane {
    pub fn frame(&self) -> usize {
        self.frame as usize
    }

    pub fn update(&mut self, weather: Weather, dt: f32, rng: &mut u32) {
        use crate::rand::{rand_range_f32, rand_range_u32};
        let wind = vane_wind(weather);

        if self.frame == self.target {
            self.hold -= dt;
            if self.hold > 0.0 {
                return;
            }
            let total: u32 = wind.weights.iter().map(|&w| w as u32).sum();
            let mut pick = rand_range_u32(rng, 0, total - 1);
            for (i, &w) in wind.weights.iter().enumerate() {
                if pick < w as u32 {
                    self.target = i as u8;
                    break;
                }
                pick -= w as u32;
            }
            self.step = 0.0;
        }

        self.step += dt * wind.swing_fps;
        while self.step >= 1.0 && self.frame != self.target {
            self.step -= 1.0;
            if self.frame < self.target {
                self.frame += 1;
            } else {
                self.frame -= 1;
            }
        }
        if self.frame == self.target {
            self.hold = rand_range_f32(rng, wind.hold.0, wind.hold.1);
        }
    }
}
