//! Venus and Jupiter: where they are round the sun, where that puts them
//! in the cat's sky, and when they line up.
//!
//! They go round in their real times, on orbits sized to fit the
//! telescope's orrery. The sky is worked out from those same orbits, so
//! the two always agree: what's next to what in the sky is in line with
//! the world on the orrery.
//!
//! Days here are calendar days: the pet's day count plus its
//! `season_offset`, so New Year is every 365th
//! ([`GameContext::calendar_day`]). Nothing is saved.
//!
//! Pure, so it's tested on the host.
//!
//! [`GameContext::calendar_day`]: crate::context::GameContext::calendar_day

use core::{cell::Cell, f32::consts::TAU};

#[cfg(not(feature = "desktop"))]
use micromath::F32Ext;

use crate::{
    sky::{moon_middle_x, planet_x},
    time_system::{moon_age, MOON_CYCLE_DAYS},
};

/// Days the world, Venus and Jupiter take to go round the sun.
const WORLD_YEAR: u32 = 365;
const VENUS_YEAR: u32 = 225;
const JUPITER_YEAR: u32 = 4333;
/// How big their orbits are next to the world's. Jupiter's is really 5.2,
/// which wouldn't fit on the orrery. Venus's decides how far from the sun
/// it gets in the sky, and both how often the two line up.
pub const VENUS_ORBIT: f32 = 0.59;
pub const JUPITER_ORBIT: f32 = 1.37;

/// Where a planet is, seen from the world.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Planet {
    /// Where it is round the sun: how far to the right and toward us, the
    /// world's orbit being 1 across from the sun.
    pub at: (f32, f32),
    /// How far behind the sun it goes over, as a share of a day, as the
    /// moon's age is (`time_system::moon_age`): 0 along with the sun, 0.5
    /// opposite it, so highest at midnight. Under a half it's out in the
    /// evening, and over it in the morning.
    pub age: f32,
    /// How far off it is, the sun being 1.
    pub distance: f32,
}

impl Planet {
    fn new(at: (f32, f32), world: (f32, f32)) -> Self {
        let (dx, dy) = (at.0 - world.0, at.1 - world.1);
        // Turning the way the planets go round, as the orrery's moon does.
        let to_sun = (-world.1).atan2(-world.0);
        let age = turn((to_sun - dy.atan2(dx)) / TAU);
        Self { at, age, distance: (dx * dx + dy * dy).sqrt() }
    }

    /// How far from the sun it is in the sky, as a share of a turn: up to
    /// 0.5, right opposite.
    pub fn from_sun(&self) -> f32 {
        apart(self.age, 0.0)
    }

    /// Out in the evening, after the sun has set, not before it's up.
    pub fn evening(&self) -> bool {
        self.age < 0.5
    }

    /// The cosine of the angle at the planet between the sun and the world.
    fn phase_cos(&self) -> f32 {
        let (px, py) = self.at;
        let sun = (px * px + py * py).sqrt();
        let cos = (sun * sun + self.distance * self.distance - 1.0) / (2.0 * sun * self.distance);
        cos.clamp(-1.0, 1.0)
    }

    /// How much of the face it shows the world is lit, 0 to 1.
    pub fn lit(&self) -> f32 {
        (1.0 + self.phase_cos()) / 2.0
    }

    /// Its phase as the moon's goes, 0 new and 0.5 full: how much of its
    /// sunny side faces the world, and which side of it that's on.
    pub fn phase(&self) -> f32 {
        let lit = (-self.phase_cos()).acos() / TAU;
        if self.evening() {
            lit
        } else {
            1.0 - lit
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Planets {
    pub venus: Planet,
    pub jupiter: Planet,
}

/// `x` turns, less the whole ones.
fn turn(x: f32) -> f32 {
    let x = x % 1.0;
    if x < 0.0 {
        x + 1.0
    } else {
        x
    }
}

/// How far apart two ways round a circle are, up to half a turn.
fn apart(a: f32, b: f32) -> f32 {
    let d = turn(a - b);
    d.min(1.0 - d)
}

/// How far round its orbit something with a `year` this long is at `hours`
/// into `day`.
fn way_round(day: u32, hours: f32, year: u32) -> f32 {
    ((day % year) as f32 + hours / 24.0) / year as f32
}

/// The point `way` round an orbit of `size`: New Year at the front, spring
/// to the right, summer at the back.
pub fn orbit_at(way: f32, size: f32) -> (f32, f32) {
    let a = TAU * way;
    (size * a.sin(), size * a.cos())
}

/// Where the planets are at `hours` into calendar day `day`.
pub fn at(day: u32, hours: f32) -> Planets {
    let world = orbit_at(way_round(day, hours, WORLD_YEAR), 1.0);
    let planet = |year, size| Planet::new(orbit_at(way_round(day, hours, year), size), world);
    Planets { venus: planet(VENUS_YEAR, VENUS_ORBIT), jupiter: planet(JUPITER_YEAR, JUPITER_ORBIT) }
}

// -- Alignments --------------------------------------------------------------

/// How near each other in the sky counts as together (share of a turn: 8
/// px), and how far from the sun they have to be for anyone to see it.
const MEETING_WITHIN: f32 = 8.4 / 360.0;
const MEETING_FROM_SUN: f32 = 12.0 / 360.0;
/// How far off a straight line through the sun and the world, as the sun
/// sees it, counts as in a row.
const ROW_WITHIN: f32 = 15.0 / 360.0;
/// How near the moon has to come to join them, in the sky's px. It moves
/// about 8 px a night.
const MOON_WITHIN_PX: f32 = 6.0;
/// When to look: at dusk for a meeting in the evening, at dawn for one in
/// the morning, and at the day's last midnight for a row.
const DUSK: f32 = 18.5;
const DAWN: f32 = 5.5;
const MIDNIGHT: f32 = 24.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Lineup {
    /// Venus and Jupiter side by side in the sky: the world, Venus and
    /// Jupiter in a line.
    Meeting,
    /// The sun, Venus, the world and Jupiter in a line, with Venus on
    /// either side of the sun and Jupiter opposite it, high at midnight.
    Row,
}

/// The planets lined up for the day.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Alignment {
    pub lineup: Lineup,
    /// It's seen before midnight, not after it.
    pub evening: bool,
    /// The moon is in it too: only on the one night it comes nearest.
    pub moon: bool,
}

/// How the planets line up on calendar day `day`, if they do, with the
/// moon `moon_day` days into its cycle (as `moon_phase_for_day` counts).
pub fn alignment(day: u32, moon_day: u32) -> Option<Alignment> {
    if in_a_row(day) {
        let jupiter = |d| planet_x(MIDNIGHT, at(d, MIDNIGHT).jupiter.age);
        let moon = moon_joins(day, moon_day, MIDNIGHT, jupiter);
        return Some(Alignment { lineup: Lineup::Row, evening: true, moon });
    }
    let evening = at(day, DUSK).venus.evening();
    let hours = if evening { DUSK } else { DAWN };
    let Planets { venus, jupiter } = at(day, hours);
    let met = apart(venus.age, jupiter.age) <= MEETING_WITHIN
        && venus.evening() == evening
        && venus.from_sun().min(jupiter.from_sun()) >= MEETING_FROM_SUN;
    if !met {
        return None;
    }
    let between = |d| {
        let p = at(d, hours);
        (planet_x(hours, p.venus.age) + planet_x(hours, p.jupiter.age)) / 2.0
    };
    let moon = moon_joins(day, moon_day, hours, between);
    Some(Alignment { lineup: Lineup::Meeting, evening, moon })
}

/// The last [`alignment`] worked out, kept since it's asked for every frame
/// and only changes with the day.
#[derive(Default)]
pub struct AlignmentMemo(Cell<Option<(u32, u32, Option<Alignment>)>>);

impl AlignmentMemo {
    /// [`alignment`], worked out only when the day or the moon has changed.
    pub fn get(&self, day: u32, moon_day: u32) -> Option<Alignment> {
        match self.0.get() {
            Some((d, m, known)) if (d, m) == (day, moon_day) => known,
            _ => {
                let found = alignment(day, moon_day);
                self.0.set(Some((day, moon_day, found)));
                found
            }
        }
    }
}

fn in_a_row(day: u32) -> bool {
    let round = |year| way_round(day, 12.0, year);
    let world = round(WORLD_YEAR);
    let venus = apart(round(VENUS_YEAR), world);
    apart(round(JUPITER_YEAR), world) <= ROW_WITHIN && venus.min(0.5 - venus) <= ROW_WITHIN
}

/// Whether the moon is near x `to` of a day in the sky at `hours`, and
/// nearer than on the days before and after.
fn moon_joins(day: u32, moon_day: u32, hours: f32, to: impl Fn(u32) -> f32) -> bool {
    let off = |day, moon_day| (moon_middle_x(hours, moon_age(moon_day % MOON_CYCLE_DAYS, hours)) - to(day)).abs();
    let tonight = off(day, moon_day);
    tonight <= MOON_WITHIN_PX
        && tonight < off(day.saturating_sub(1), moon_day + MOON_CYCLE_DAYS - 1)
        && tonight <= off(day + 1, moon_day + 1)
}

#[cfg(test)]
mod tests {
    use super::*;

    const YEARS: u32 = 40;

    fn moon_day(day: u32, offset: u32) -> u32 {
        (day - offset) % MOON_CYCLE_DAYS
    }

    /// Venus keeps within two and a half hours of the sun and shows on both
    /// sides of it; Jupiter gets all the way round.
    #[test]
    fn venus_stays_by_the_sun_and_jupiter_goes_round() {
        let (mut furthest, mut sides) = (0.0f32, [false; 2]);
        let mut jupiter = [false; 12];
        for day in 0..365 * 4 {
            let p = at(day, 12.0);
            furthest = furthest.max(p.venus.from_sun());
            sides[p.venus.evening() as usize] = true;
            jupiter[(p.jupiter.age * 12.0) as usize % 12] = true;
        }
        assert!((2.3..2.5).contains(&(furthest * 24.0)), "{furthest}");
        assert_eq!(sides, [true; 2]);
        assert_eq!(jupiter, [true; 12]);
    }

    /// Venus is a big thin crescent when it's near, and small and full when
    /// it's far, lit on the side the sun is.
    #[test]
    fn venus_has_phases() {
        for day in 0..365 * 4 {
            let venus = at(day, 0.0).venus;
            let lit = venus.lit();
            assert!(if venus.distance < 0.5 { lit < 0.3 } else { venus.distance < 1.5 || lit > 0.9 }, "day {day}");
            assert_eq!(venus.phase() < 0.5, venus.evening(), "day {day}");
        }
    }

    /// Nothing in the sky moves at midnight.
    #[test]
    fn midnight_makes_no_difference() {
        for day in (0..365 * 60).step_by(7) {
            let (before, after) = (at(day, 24.0), at(day + 1, 0.0));
            assert!(apart(before.venus.age, after.venus.age) < 1e-3, "day {day}");
            assert!(apart(before.jupiter.age, after.jupiter.age) < 1e-3, "day {day}");
        }
    }

    /// Both kinds come round, the planets really are together when they
    /// meet, Jupiter is up at midnight when they're in a row, and the moon
    /// joins for a night at a time.
    #[test]
    fn alignments_come_round_and_the_moon_joins_for_a_night() {
        for offset in [0, 66, 200] {
            let (mut met, mut rows, mut moons) = (0, 0, 0);
            let mut last = None;
            for day in offset..offset + 365 * YEARS {
                let now = alignment(day, moon_day(day, offset));
                if let Some(a) = now {
                    match a.lineup {
                        Lineup::Meeting => {
                            let hours = if a.evening { DUSK } else { DAWN };
                            let p = at(day, hours);
                            let gap = planet_x(hours, p.venus.age) - planet_x(hours, p.jupiter.age);
                            assert!(gap.abs() <= 8.1, "day {day}: {gap}");
                        }
                        Lineup::Row => assert!(at(day, MIDNIGHT).jupiter.from_sun() > 0.3, "day {day}"),
                    }
                    let fresh = last.map(|l: Alignment| l.lineup) != Some(a.lineup);
                    met += (fresh && a.lineup == Lineup::Meeting) as u32;
                    rows += (fresh && a.lineup == Lineup::Row) as u32;
                    moons += a.moon as u32;
                    assert!(!(a.moon && last.is_some_and(|l| l.moon)), "day {day}: two nights running");
                }
                last = now;
            }
            assert!(met > YEARS / 2 && rows > 0 && moons > 0, "offset {offset}: {met} {rows} {moons}");
            assert!(moons < met + rows, "offset {offset}: the moon should be the rare one");
        }
    }
}
