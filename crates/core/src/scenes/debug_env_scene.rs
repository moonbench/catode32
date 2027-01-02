use crate::t;

use crate::{
    context::GameContext,
    holidays::{Holiday, HolidayOverride},
    input::Buttons,
    planets::{alignment, Lineup},
    render::Renderer,
    scene::{Scene, SceneId},
    time_system::{moon_phase_for_day, Season, Weather, MOON_PHASES},
    ui::settings::{SettingItem, SettingValue, Settings, SettingsResult},
};

const SEASONS: &[&str] = &[t!("Spring"), t!("Summer"), t!("Fall"), t!("Winter")];
const WEATHERS: &[&str] = &[
    t!("Clear"), t!("Cloudy"), t!("Overcast"), t!("Windy"),
    t!("Rain"), t!("Storm"), t!("Snow"),
];

const DAY_IDX: usize = 0;
const HOUR_IDX: usize = 1;
const MIN_IDX: usize = 2;
const SEASON_IDX: usize = 3;
const MOON_IDX: usize = 4;
const WEATHER_IDX: usize = 5;
const TEMP_IDX: usize = 6;
const STATION_IDX: usize = 7;
const HOLIDAY_IDX: usize = 8;
const SNOW_IDX: usize = 9;
const TELESCOPE_IDX: usize = 10;
const PLANETS_IDX: usize = 11;

/// The Planets row: jump ahead to the next time they line up.
const PLANETS: &[&str] = &["Stay", "Meeting", "Meet+moon", "Row", "Row+moon"];
/// How far ahead to look for one, in days.
const PLANETS_AHEAD: u32 = 365 * 30;

/// Jump to the next day the planets line up as row `index` says, at an
/// hour they show.
fn jump_to_alignment(ctx: &mut GameContext, index: usize) {
    let (lineup, moon) = match index {
        1 => (Lineup::Meeting, false),
        2 => (Lineup::Meeting, true),
        3 => (Lineup::Row, false),
        4 => (Lineup::Row, true),
        _ => return,
    };
    let found = (ctx.day_number + 1..ctx.day_number + PLANETS_AHEAD).find_map(|day| {
        let a = alignment(day + ctx.season_offset as u32, day)?;
        (a.lineup == lineup && (a.moon || !moon)).then_some((day, a))
    });
    if let Some((day, a)) = found {
        ctx.day_number = day;
        ctx.moon_phase = moon_phase_for_day(day);
        ctx.sync_season();
        ctx.time_hours = match a.lineup {
            Lineup::Meeting if a.evening => 19,
            Lineup::Meeting => 5,
            Lineup::Row => 23,
        };
        ctx.time_minutes = 0;
    }
}

/// The Snow row: how deep it looks outside, the real depth or a fixed one.
const SNOWS: &[&str] = &["Auto", "0%", "25%", "50%", "100%"];
const NO_YES: &[&str] = &["No", "Yes"];
const SNOW_DEPTHS: [f32; 4] = [0.0, 0.25, 0.5, 1.0];

fn snow_to_index(o: Option<f32>) -> usize {
    match o {
        None => 0,
        Some(d) => 1 + SNOW_DEPTHS.iter().position(|&x| x >= d).unwrap_or(SNOW_DEPTHS.len() - 1),
    }
}

/// The Holiday row: the calendar's, none, or one forced on.
const HOLIDAYS: &[&str] = &[
    "Auto", "None", "Witch moon", "Leaves", "Bloom", "Winter fest", "New Year", "Midsummer", "Eclipse",
];

fn holiday_to_index(o: HolidayOverride) -> usize {
    match o {
        HolidayOverride::Auto => 0,
        HolidayOverride::Off => 1,
        HolidayOverride::Force(h) => 2 + h as usize,
    }
}

fn holiday_from_index(i: usize) -> HolidayOverride {
    match i {
        0 => HolidayOverride::Auto,
        1 => HolidayOverride::Off,
        _ => Holiday::ALL
            .get(i - 2)
            .map_or(HolidayOverride::Auto, |&h| HolidayOverride::Force(h)),
    }
}

const STATION_STATES: &[&str] = &[t!("None"), t!("OK"), t!("Damaged")];

fn station_to_index(ctx: &GameContext) -> usize {
    let st = &ctx.weather_station;
    match (st.owned, st.damaged) {
        (false, _) => 0,
        (true, false) => 1,
        (true, true) => 2,
    }
}

fn season_to_index(s: Season) -> usize {
    match s {
        Season::Spring => 0,
        Season::Summer => 1,
        Season::Fall => 2,
        Season::Winter => 3,
    }
}

fn season_from_index(i: usize) -> Season {
    match i {
        0 => Season::Spring,
        1 => Season::Summer,
        2 => Season::Fall,
        _ => Season::Winter,
    }
}

fn weather_to_index(w: Weather) -> usize {
    match w {
        Weather::Clear => 0,
        Weather::Cloudy => 1,
        Weather::Overcast => 2,
        Weather::Windy => 3,
        Weather::Rain => 4,
        Weather::Storm => 5,
        Weather::Snow => 6,
    }
}

fn weather_from_index(i: usize) -> Weather {
    match i {
        0 => Weather::Clear,
        1 => Weather::Cloudy,
        2 => Weather::Overcast,
        3 => Weather::Windy,
        4 => Weather::Rain,
        5 => Weather::Storm,
        _ => Weather::Snow,
    }
}

pub struct DebugEnvScene {
    settings: Settings,
}

impl DebugEnvScene {
    pub fn new() -> Self {
        Self {
            settings: Settings::new(),
        }
    }

    fn open_with(&mut self, ctx: &GameContext) {
        let items = [
            SettingItem::int(t!("Day"), ctx.day_number as i32, 0, 9_999_999, 1),
            SettingItem::int(t!("Hour"), ctx.time_hours as i32, 0, 23, 1),
            SettingItem::int(t!("Min"), ctx.time_minutes as i32, 0, 55, 5),
            SettingItem::choice(t!("Season"), season_to_index(ctx.season), SEASONS),
            SettingItem::choice(t!("Moon"), ctx.moon_phase as usize, &MOON_PHASES),
            SettingItem::choice(t!("Weather"), weather_to_index(ctx.weather), WEATHERS),
            SettingItem::int(t!("Temp"), ctx.temperature as i32, -20, 50, 1),
            SettingItem::choice(t!("Station"), station_to_index(ctx), STATION_STATES),
            SettingItem::choice("Holiday", holiday_to_index(ctx.holiday_override), HOLIDAYS),
            SettingItem::choice("Snow", snow_to_index(ctx.snow_override), SNOWS),
            SettingItem::choice("Telescope", ctx.telescope as usize, NO_YES),
            SettingItem::choice("Planets", 0, PLANETS),
        ];
        self.settings.open(&items);
    }

    fn apply_values(&self, ctx: &mut GameContext) {
        // What the screen opened with: a row left alone doesn't overwrite
        // what a new day brings.
        let (old_season, old_moon) = (ctx.season, ctx.moon_phase);
        if let Some(SettingValue::Int { value, .. }) = self.settings.value(DAY_IDX) {
            let day = (*value).max(0) as u32;
            if day != ctx.day_number {
                // The day's own moon and season, as the clock does at midnight.
                ctx.day_number = day;
                ctx.moon_phase = moon_phase_for_day(day);
                ctx.sync_season();
            }
        }
        if let Some(SettingValue::Int { value, .. }) = self.settings.value(HOUR_IDX) {
            ctx.time_hours = (*value).clamp(0, 23) as u8;
        }
        if let Some(SettingValue::Int { value, .. }) = self.settings.value(MIN_IDX) {
            ctx.time_minutes = (*value).clamp(0, 59) as u8;
        }
        if let Some(SettingValue::Choice { index, .. }) = self.settings.value(SEASON_IDX) {
            if season_from_index(*index) != old_season {
                ctx.season = season_from_index(*index);
            }
        }
        if let Some(SettingValue::Choice { index, .. }) = self.settings.value(MOON_IDX) {
            if *index != old_moon as usize {
                ctx.moon_phase = (*index).min(MOON_PHASES.len() - 1) as u8;
            }
        }
        if let Some(SettingValue::Choice { index, .. }) = self.settings.value(WEATHER_IDX) {
            ctx.weather = weather_from_index(*index);
        }
        if let Some(SettingValue::Int { value, .. }) = self.settings.value(TEMP_IDX) {
            ctx.temperature = *value as f32;
        }
        if let Some(SettingValue::Choice { index, .. }) = self.settings.value(HOLIDAY_IDX) {
            ctx.holiday_override = holiday_from_index(*index);
        }
        if let Some(SettingValue::Choice { index, .. }) = self.settings.value(SNOW_IDX) {
            ctx.snow_override = index.checked_sub(1).and_then(|i| SNOW_DEPTHS.get(i).copied());
        }
        if let Some(SettingValue::Choice { index, .. }) = self.settings.value(TELESCOPE_IDX) {
            ctx.telescope = *index == 1;
        }
        if let Some(SettingValue::Choice { index, .. }) = self.settings.value(STATION_IDX) {
            // Only touch the station when the row was changed, so its age
            // (and so its wear) survives a visit to this screen.
            if *index != station_to_index(ctx) {
                let day = ctx.day_number;
                let st = &mut ctx.weather_station;
                match *index {
                    0 => *st = Default::default(),
                    1 if st.owned => st.repair(day),
                    1 => st.install(day),
                    _ => {
                        if !st.owned {
                            st.install(day);
                        }
                        st.damaged = true;
                    }
                }
            }
        }
        if let Some(SettingValue::Choice { index, .. }) = self.settings.value(PLANETS_IDX) {
            jump_to_alignment(ctx, *index);
        }
        ctx.weather_timer = 60.0;
    }
}

impl Scene for DebugEnvScene {
    fn enter(&mut self, ctx: &mut GameContext) {
        self.open_with(ctx);
    }

    fn update(
        &mut self,
        ctx: &mut GameContext,
        buttons: &mut Buttons,
        _dt: f32,
    ) -> Option<SceneId> {
        match self.settings.handle_input(buttons) {
            SettingsResult::Continue | SettingsResult::Activated(_) => None,
            SettingsResult::Closed => {
                self.apply_values(ctx);
                Some(ctx.last_main_scene)
            }
        }
    }

    fn draw(&self, _ctx: &GameContext, renderer: &mut Renderer, _dt_ms: u64) {
        self.settings.draw(renderer);
    }
}
