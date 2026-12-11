use crate::{
    context::GameContext, t, temperature_system::get_temperature, weather_system::WeatherSystem,
};

// game_minutes_per_second = 1/15.
// That gives ~15 real minutes per in-game hour and ~6 real hours per in-game day.
const GAME_MINUTES_PER_SECOND: f32 = 1.0 / 15.0;

pub const MOON_PHASES: [&str; 8] = [
    "New", "Wax Cres", "1st Qtr", "Wax Gib", "Full", "Wan Gib", "3rd Qtr", "Wan Cres",
];

/// Index into [`MOON_PHASES`] for an in-game day. Each phase lasts 6 days,
/// so a whole cycle is 48 days.
pub fn moon_phase_for_day(day: u32) -> u8 {
    ((day / 6 + 2) % 8) as u8
}

/// Days from one full moon to the next.
pub const MOON_CYCLE_DAYS: u32 = 48;

/// The `MOON_PHASES` index of the full moon.
pub const FULL_MOON: u8 = 4;

/// Whether `day_number` falls in the last full moon of fall: the pretend
/// Halloween when the cat sometimes turns into a witch. That's the full moon
/// that starts in fall while the next one (48 days later) doesn't, so there
/// is exactly one per year and it's always late in fall. One that starts in
/// fall's last few days runs on a little into winter.
pub fn witch_moon(day_number: u32, season_offset: u16) -> bool {
    if moon_phase_for_day(day_number) != FULL_MOON {
        return false;
    }
    let start = day_number - day_number % 6;
    let d = (start + season_offset as u32) % 365;
    (FALL_END - MOON_CYCLE_DAYS..FALL_END).contains(&d)
}

/// Fall covers these days of the year (offset by `season_offset`).
const FALL_START: u32 = 265;
const FALL_END: u32 = 356;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Season {
    Winter,
    Spring,
    Summer,
    Fall,
}

crate::enum_str_method! {
    /// Stable English identifier used as the save-file serialization key.
    /// Do not translate — saves would break across language changes.
    Season::name;
    Winter => "Winter",
    Spring => "Spring",
    Summer => "Summer",
    Fall   => "Fall",
}

crate::enum_str_method! {
    /// Translated display label for UI rendering.
    Season::label;
    Winter => t!("Winter"),
    Spring => t!("Spring"),
    Summer => t!("Summer"),
    Fall   => t!("Fall"),
}

impl Season {
    pub fn for_day(day: u32, offset: u16) -> Self {
        let d = (day + offset as u32) % 365;
        if d < 60 {
            Season::Winter
        } else if d < 152 {
            Season::Spring
        } else if d < FALL_START {
            Season::Summer
        } else if d < FALL_END {
            Season::Fall
        } else {
            Season::Winter
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Weather {
    Clear,
    Cloudy,
    Overcast,
    Windy,
    Rain,
    Storm,
    Snow,
}

crate::enum_str_method! {
    /// Stable English identifier used as the save-file serialization key.
    /// Do not translate — saves would break across language changes.
    Weather::name;
    Clear    => "Clear",
    Cloudy   => "Cloudy",
    Overcast => "Overcast",
    Windy    => "Windy",
    Rain     => "Rain",
    Storm    => "Storm",
    Snow     => "Snow",
}

crate::enum_str_method! {
    /// Translated display label for UI rendering.
    Weather::label;
    Clear    => t!("Clear"),
    Cloudy   => t!("Cloudy"),
    Overcast => t!("Overcast"),
    Windy    => t!("Windy"),
    Rain     => t!("Rain"),
    Storm    => t!("Storm"),
    Snow     => t!("Snow"),
}

impl Weather {
    pub fn next(self) -> Self {
        match self {
            Weather::Clear => Weather::Cloudy,
            Weather::Cloudy => Weather::Overcast,
            Weather::Overcast => Weather::Windy,
            Weather::Windy => Weather::Rain,
            Weather::Rain => Weather::Storm,
            Weather::Storm => Weather::Snow,
            Weather::Snow => Weather::Clear,
        }
    }
}

pub struct TimeSystem {
    accumulator: f32,
    last_temp_hour: i8,
    weather_system: WeatherSystem,
}

impl TimeSystem {
    pub fn new() -> Self {
        Self {
            accumulator: 0.0,
            last_temp_hour: -1,
            weather_system: WeatherSystem::new(),
        }
    }

    pub fn advance(&mut self, ctx: &mut GameContext, dt: f32) {
        self.accumulator += dt * GAME_MINUTES_PER_SECOND;
        if self.accumulator < 1.0 {
            return;
        }
        let mins_to_add = self.accumulator as u32;
        self.accumulator -= mins_to_add as f32;

        let total_minutes = ctx.time_minutes as u32 + mins_to_add;
        let old_hours = ctx.time_hours as u32;
        let new_hours_raw = old_hours + total_minutes / 60;
        ctx.time_hours = (new_hours_raw % 24) as u8;
        ctx.time_minutes = (total_minutes % 60) as u8;

        if new_hours_raw >= 24 {
            ctx.day_number += new_hours_raw / 24;
            ctx.moon_phase = moon_phase_for_day(ctx.day_number);
            ctx.season = Season::for_day(ctx.day_number, ctx.season_offset);
        }

        let current_hour = ctx.time_hours as i8;
        if current_hour != self.last_temp_hour {
            self.last_temp_hour = current_hour;
            ctx.temperature = get_temperature(
                ctx.day_number,
                ctx.season_offset,
                ctx.time_hours,
                ctx.weather,
                ctx.pet_seed as u32,
            );
        }

        self.weather_system.update(mins_to_add, ctx);
    }
}
