use crate::{
    context::GameContext, t, temperature_system::get_temperature, weather_system::WeatherSystem,
};

// game_minutes_per_second = 1/15.
// That gives ~15 real minutes per in-game hour and ~6 real hours per in-game day.
const GAME_MINUTES_PER_SECOND: f32 = 1.0 / 15.0;

pub const MOON_PHASES: [&str; 8] = [
    "New", "Wax Cres", "1st Qtr", "Wax Gib", "Full", "Wan Gib", "3rd Qtr", "Wan Cres",
];

/// Days each of the eight phases lasts.
pub const MOON_PHASE_DAYS: u32 = 6;

/// Index into [`MOON_PHASES`] for an in-game day. Each phase lasts 6 days,
/// so a whole cycle is 48 days.
pub fn moon_phase_for_day(day: u32) -> u8 {
    ((day / MOON_PHASE_DAYS + 2) % 8) as u8
}

/// The first day `moon_phase_for_day` gives `phase`.
pub fn first_day_of_phase(phase: u8) -> u32 {
    (phase as u32 + 6) % 8 * MOON_PHASE_DAYS
}

/// Days from one full moon to the next.
pub const MOON_CYCLE_DAYS: u32 = 48;

/// The moon's age at `hours` into `day`, as a share of its cycle: 0 new,
/// 0.5 full. Each of the eight phases `moon_phase_for_day` names is
/// centred on its eighth.
pub fn moon_age(day: u32, hours: f32) -> f32 {
    moon_age_at(moon_phase_for_day(day), day % MOON_PHASE_DAYS, hours)
}

/// The moon's age (0 new, 0.5 full) `day_in_phase` days and `hours` into
/// `phase`: the phase's eighth of the cycle, run through evenly over its
/// days.
pub fn moon_age_at(phase: u8, day_in_phase: u32, hours: f32) -> f32 {
    let into = (day_in_phase as f32 + hours / 24.0) / MOON_PHASE_DAYS as f32;
    let age = ((phase % 8) as f32 + into - 0.5) / 8.0;
    if age < 0.0 {
        age + 1.0
    } else {
        age
    }
}

/// The `MOON_PHASES` index of the full moon.
pub const FULL_MOON: u8 = 4;

/// Day of the year (0 is New Year's Day) for an in-game day. A pet's
/// `season_offset` sets where in the year its day 0 fell.
pub fn day_of_year(day_number: u32, season_offset: u16) -> u32 {
    (day_number + season_offset as u32) % 365
}

/// Which in-game year an in-game day falls in, counting from the pet's
/// first year (0). It ticks over at New Year.
pub fn year(day_number: u32, season_offset: u16) -> u32 {
    (day_number + season_offset as u32) / 365
}

/// Whether `day_number` falls in the last full moon of fall: the pretend
/// Halloween when the cat sometimes turns into a witch. That's the full moon
/// that starts in fall while the next one (48 days later) doesn't, so there
/// is exactly one per year and it's always late in fall. One that starts in
/// fall's last few days runs on a little into winter.
pub fn witch_moon(day_number: u32, season_offset: u16) -> bool {
    if moon_phase_for_day(day_number) != FULL_MOON {
        return false;
    }
    let start = day_number - day_number % MOON_PHASE_DAYS;
    let d = day_of_year(start, season_offset);
    (FALL_END - MOON_CYCLE_DAYS..FALL_END).contains(&d)
}

/// The moon crossing the sun: a bite out of it, or all of it covered.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Eclipse {
    /// Part of the sun covered: a small bite, or (`deep`) a big one.
    Partial { deep: bool },
    Total,
}

/// Which day of a new moon an eclipse falls on (0 is its first). The new
/// moon overtakes the sun once each of its days, a few hours later every
/// day; on this one it's in the early afternoon.
pub const ECLIPSE_DAY_IN_PHASE: u32 = 3;

/// The days of the year (0 is New Year's Day) a total eclipse falls in:
/// as long as a moon cycle, so there's exactly one a year. Late spring,
/// clear of the other holidays.
pub const ECLIPSE_SEASON: core::ops::Range<u32> = SUMMER_START - MOON_CYCLE_DAYS..SUMMER_START;

/// The eclipse on in-game day `day_number`, if any. Once a year the new
/// moon's path runs right through the sun (see [`ECLIPSE_SEASON`]); the
/// new moon before it grazes the sun, and the one after takes a bigger
/// bite. Every other new moon passes below the sun.
pub fn eclipse_on(day_number: u32, season_offset: u16) -> Option<Eclipse> {
    let total = |d: u32| {
        moon_phase_for_day(d) == 0
            && d % MOON_PHASE_DAYS == ECLIPSE_DAY_IN_PHASE
            && ECLIPSE_SEASON.contains(&day_of_year(d, season_offset))
    };
    if total(day_number) {
        Some(Eclipse::Total)
    } else if total(day_number + MOON_CYCLE_DAYS) {
        Some(Eclipse::Partial { deep: false })
    } else if day_number.checked_sub(MOON_CYCLE_DAYS).is_some_and(total) {
        Some(Eclipse::Partial { deep: true })
    } else {
        None
    }
}

// The seasons follow the calendar months, with day 0 as January 1st:
// winter is December to February, spring March to May, summer June to
// August and fall September to November. Each is the first day of the
// next season (offset by `season_offset`).
/// First day of spring (March 1st).
pub const SPRING_START: u32 = 59;
/// First day of summer (June 1st).
pub const SUMMER_START: u32 = 151;
/// First day of fall (September 1st).
pub const FALL_START: u32 = 243;
/// First day of winter (December 1st), the day after fall's last.
pub const FALL_END: u32 = 334;
/// October (days 273 to 303), when startles lean toward the arched,
/// puffed-up Halloween cat.
pub const OCTOBER_DAYS: core::ops::Range<u32> = 273..304;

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
        let d = day_of_year(day, offset);
        if d < SPRING_START {
            Season::Winter
        } else if d < SUMMER_START {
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

    /// Rain, a storm or snow: no weather to be out in.
    pub fn is_bad(self) -> bool {
        matches!(self, Weather::Rain | Weather::Storm | Weather::Snow)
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
        // The cat's sense of real time runs at real speed, whatever the
        // debug time speed.
        if ctx.time_speed > 0.0 {
            crate::spirit::advance(ctx, dt / ctx.time_speed);
        }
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

        let new_day = new_hours_raw >= 24;
        if new_day {
            ctx.day_number += new_hours_raw / 24;
            ctx.moon_phase = moon_phase_for_day(ctx.day_number);
            ctx.season = Season::for_day(ctx.day_number, ctx.season_offset);
        }

        crate::log::set_clock(ctx.day_number, ctx.time_hours, ctx.time_minutes);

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
            ctx.temp_history.record(ctx.day_number, ctx.temperature);
        }

        if new_day {
            log!(
                World, "a new day: {:?}, {:?}, {:.0} C, moon {}",
                ctx.season, ctx.weather, ctx.temperature, MOON_PHASES[ctx.moon_phase as usize % MOON_PHASES.len()]
            );
        }

        self.weather_system.update(mins_to_add, ctx);
    }
}
