//! Seasonal events: the days (and for fireworks, hours) of the year when
//! the world dresses up. Each has its own window on the calendar (see
//! [`crate::time_system`]: day 0 of the year is January 1st, and seasons
//! follow the calendar months):
//!
//! - **Witch moon**: the last full moon of fall ([`witch_moon`]). The cat
//!   sometimes turns into a witch, and jack-o'-lanterns sit outside.
//! - **Fall leaves**: the first half of fall. Windy days blow leaves across
//!   the backyard.
//! - **Spring bloom**: the first four weeks of spring. Some of the grass in
//!   the backyard flowers.
//! - **Winter fest**: from mid-December through New Year's Day. A decorated
//!   tree, presents and lights.
//! - **New Year**: fireworks from 11pm on the last night of the year until
//!   1am.
//! - **Midsummer**: fireworks from 9 to 11pm on the three nights at the
//!   height of summer.
//! - **Eclipse**: the day the new moon crosses the sun ([`eclipse_on`]):
//!   one total eclipse a year in late spring, with a partial one on the new
//!   moon either side. The crystal ball sparkles all day.
//!
//! Pure, so it's tested on the host. [`GameContext::holidays`] adds the
//! debug override and, on a playdate, shows the host's instead.
//!
//! [`GameContext::holidays`]: crate::context::GameContext::holidays

use crate::time_system::{day_of_year, eclipse_on, witch_moon, FALL_START, SPRING_START, SUMMER_START};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[repr(u8)]
pub enum Holiday {
    WitchMoon = 0,
    FallLeaves = 1,
    SpringBloom = 2,
    WinterFest = 3,
    NewYear = 4,
    Midsummer = 5,
    Eclipse = 6,
}

impl Holiday {
    pub const ALL: [Holiday; 7] = [
        Holiday::WitchMoon,
        Holiday::FallLeaves,
        Holiday::SpringBloom,
        Holiday::WinterFest,
        Holiday::NewYear,
        Holiday::Midsummer,
        Holiday::Eclipse,
    ];

    fn bit(self) -> u8 {
        1 << self as u8
    }
}

/// The set of holidays on right now. Also its own wire form (the bits are
/// [`Holiday`]'s discriminants), so never renumber them.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct Holidays(pub u8);

impl Holidays {
    pub const NONE: Holidays = Holidays(0);

    pub fn has(self, h: Holiday) -> bool {
        self.0 & h.bit() != 0
    }

    pub fn with(self, h: Holiday) -> Holidays {
        Holidays(self.0 | h.bit())
    }

    pub fn only(h: Holiday) -> Holidays {
        Holidays(h.bit())
    }

    /// Fireworks are going off.
    pub fn fireworks(self) -> bool {
        self.has(Holiday::NewYear) || self.has(Holiday::Midsummer)
    }
}

/// Fall leaves blow during the first half of fall.
pub const FALL_LEAVES_DAYS: core::ops::Range<u32> = FALL_START..FALL_START + 46;
/// Flowers bloom over the first four weeks of spring.
pub const SPRING_BLOOM_DAYS: core::ops::Range<u32> = SPRING_START..SPRING_START + 28;
/// Winter fest starts on December 11th and runs through New Year's Day
/// (it wraps around the end of the year).
pub const WINTER_FEST_FROM: u32 = 344;
pub const WINTER_FEST_UNTIL: u32 = 0;
/// The last day of the year: New Year's Eve.
pub const NEW_YEARS_EVE: u32 = 364;
/// New Year's fireworks start at this hour on New Year's Eve and stop at
/// [`NEW_YEAR_END_HOUR`] on New Year's Day.
pub const NEW_YEAR_START_HOUR: u8 = 23;
pub const NEW_YEAR_END_HOUR: u8 = 1;
/// Midsummer fireworks: three nights around the middle of summer
/// (July 15th to 17th), from 9 to 11pm.
pub const MIDSUMMER_DAYS: core::ops::Range<u32> = SUMMER_START + 44..SUMMER_START + 47;
pub const MIDSUMMER_HOURS: core::ops::Range<u8> = 21..23;

/// The holidays on at `hour` on in-game day `day_number`.
pub fn at(day_number: u32, season_offset: u16, hour: u8) -> Holidays {
    let d = day_of_year(day_number, season_offset);
    let mut set = Holidays::NONE;
    if witch_moon(day_number, season_offset) {
        set = set.with(Holiday::WitchMoon);
    }
    if FALL_LEAVES_DAYS.contains(&d) {
        set = set.with(Holiday::FallLeaves);
    }
    if SPRING_BLOOM_DAYS.contains(&d) {
        set = set.with(Holiday::SpringBloom);
    }
    if d >= WINTER_FEST_FROM || d <= WINTER_FEST_UNTIL {
        set = set.with(Holiday::WinterFest);
    }
    if (d == NEW_YEARS_EVE && hour >= NEW_YEAR_START_HOUR) || (d == 0 && hour < NEW_YEAR_END_HOUR) {
        set = set.with(Holiday::NewYear);
    }
    if MIDSUMMER_DAYS.contains(&d) && MIDSUMMER_HOURS.contains(&hour) {
        set = set.with(Holiday::Midsummer);
    }
    if eclipse_on(day_number, season_offset).is_some() {
        set = set.with(Holiday::Eclipse);
    }
    set
}

/// The holidays falling on in-game day `day_number` at any hour: New Year
/// on both New Year's Eve and New Year's Day, Midsummer on all three of
/// its days. For calendars, where a day is the smallest step.
pub fn on_day(day_number: u32, season_offset: u16) -> Holidays {
    let d = day_of_year(day_number, season_offset);
    let set = at(day_number, season_offset, MIDSUMMER_HOURS.start);
    if d == NEW_YEARS_EVE || d == 0 {
        return set.with(Holiday::NewYear);
    }
    set
}

crate::enum_str_method! {
    /// Translated display label for UI rendering.
    Holiday::label;
    WitchMoon   => crate::t!("Witch moon"),
    FallLeaves  => crate::t!("Fall leaves"),
    SpringBloom => crate::t!("Spring bloom"),
    WinterFest  => crate::t!("Winter fest"),
    NewYear     => crate::t!("New Year"),
    Midsummer   => crate::t!("Midsummer"),
    Eclipse     => crate::t!("Eclipse"),
}

/// The debug Environment screen's holiday setting (runtime only, never
/// saved).
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum HolidayOverride {
    /// Whatever the calendar says.
    #[default]
    Auto,
    /// No holidays at all.
    Off,
    /// Just this one, whatever the date and hour.
    Force(Holiday),
}

impl HolidayOverride {
    pub fn apply(self, calendar: Holidays) -> Holidays {
        match self {
            HolidayOverride::Auto => calendar,
            HolidayOverride::Off => Holidays::NONE,
            HolidayOverride::Force(h) => Holidays::only(h),
        }
    }
}

/// Seed for something laid out fresh each year (where the pumpkins go,
/// which tufts flower): the same all year for a pet and different every
/// year. `tag` keeps one holiday's layout from matching another's.
pub fn year_seed(world_seed: u64, year: u32, tag: u32) -> u64 {
    let mut state = world_seed ^ ((year as u64) << 32 | tag as u64);
    crate::pet_seed::next_expanded(&mut state)
}

/// Which day of `window` (0 is its first) in-game day `day_number` is, if
/// it's in it.
pub fn day_in(window: core::ops::Range<u32>, day_number: u32, season_offset: u16) -> Option<u32> {
    let d = day_of_year(day_number, season_offset);
    window.contains(&d).then(|| d - window.start)
}
