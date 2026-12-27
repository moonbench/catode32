//! The star map: what the treehouse telescope shows.
//!
//! Faces (A or Menu 2 flips them; B goes back to the treehouse):
//!   orrery    the sun, the cat's world on its year-long orbit (a tick at
//!             the start of each season), and the moon round the world
//!             where it really is: new between the world and the sun, full
//!             on the far side. Rings on the orbit mark the holidays, each
//!             in the middle of its days (the witch moon's moves from year
//!             to year with the moon); the day's holiday, if any, is named
//!             at the bottom. The moon's phase shows at the top right.
//!             Left/Right step a day (hold to run through them) and
//!             Up/Down jump to the next or the last full moon, on the
//!             night it's fullest.
//!   moon      tonight's moon up close, lit as it is now, with its seas and
//!             craters (every cat's moon is its own), among the cat's
//!             stars.
//!   nights    the week's nights, as the weather station's forecast lays
//!             out the hours: how many days off each is, its moon, and a
//!             meteor shower on each one's expected while the stars are
//!             out and the sky is clear enough to see it (the same
//!             reckoning as the weather's). Left/Right pick a night: its
//!             moon is named at the top, and a shower at the bottom.

use core::f32::consts::PI;
use core::fmt::Write as _;

use embedded_graphics::prelude::{Point, Size};
use heapless::String;

#[cfg(not(feature = "desktop"))]
use micromath::F32Ext;

use crate::{
    assets::{icons::METEOR_SHOWER, nature::MOON_MINI},
    context::GameContext,
    holidays::{
        self, Holiday, FALL_LEAVES_DAYS, MIDSUMMER_DAYS, NEW_YEARS_EVE, SPRING_BLOOM_DAYS, WINTER_FEST_FROM,
        WINTER_FEST_UNTIL,
    },
    i18n::substitute,
    input::{Button, Buttons},
    rand::xorshift32,
    render::{Renderer, SpriteOpts},
    scene::{Scene, SceneId},
    scenes::treehouse_scene::telescope_camera_x,
    sky::{
        draw_screen_stars, generate_stars, meteor_weather_ok, star_on_screen, star_seed, star_window_left,
        twinkle_phase_at, TimeCategory, STAR_FIELD_WIDTH,
    },
    t,
    time_system::{
        day_of_year, eclipse_on, moon_age, moon_phase_for_day, witch_moon, Eclipse, Season, ECLIPSE_DAY_IN_PHASE,
        FALL_END, FALL_START, FULL_MOON, MOON_CYCLE_DAYS, MOON_PHASE_DAYS, SPRING_START, SUMMER_START,
    },
    weather_system::WeatherSystem,
    ui::{
        dither,
        wrap::SMALL_CHAR_W,
    },
};

/// Whether a telescope stands in the treehouse here: our own, and not
/// while visiting someone else's place (whether they have one isn't
/// known).
pub fn telescope_here(ctx: &GameContext) -> bool {
    ctx.telescope && !crate::visit_world::is_guest(ctx)
}

const YEAR_DAYS: f32 = 365.0;
/// Furthest the map looks ahead or back, in days.
const SCRUB_DAYS: i32 = 999;
/// Seconds a direction is held before days start running, and between
/// steps after that.
const HOLD_DELAY: f32 = 0.4;
const HOLD_STEP: f32 = 0.07;

// Orrery.
const SUN_X: f32 = 64.0;
const SUN_Y: f32 = 34.0;
const SUN_R: i32 = 4;
/// The orbit, seen at a slant.
const ORBIT_RX: f32 = 46.0;
const ORBIT_RY: f32 = 18.0;
const WORLD_R: f32 = 4.0;
/// The moon's orbit round the world, at much the same slant.
const MOON_ORBIT_RX: f32 = 15.0;
const MOON_ORBIT_RY: f32 = 8.0;
const SMALL_MOON_R: f32 = 2.0;

// Moon close-up.
const MOON_X: i32 = 64;
const MOON_Y: i32 = 32;
const MOON_R: i32 = 26;
/// Fainter stars the lens finds between the cat's own: drawn from across the
/// whole field (about half fall in view), kept this far clear of a bright one.
const FAINT_STARS: u32 = 24;
const FAINT_GAP: i32 = 2;
const FAINT_SEED: u32 = 0x0fa1_257a;
/// Width of the soft edge between day and night, in moon radii.
const TERMINATOR: f32 = 0.1;
// Nights: how many, tonight first, in columns how wide; where their
// labels, moons and meteor showers go, and the box round the one picked.
const NIGHTS: usize = 7;
const NIGHT_W: i32 = 18;
const LABEL_Y: i32 = 13;
const MINI_Y: i32 = 26;
const SHOWER_Y: i32 = 37;
const SHOWER_ICON: u16 = 13;
const PICK_Y: i32 = 11;
const PICK_H: u32 = 41;
const FOOTER_Y: i32 = 54;
/// Width of the big font's letters.
const CHAR_W: i32 = 6;

/// The moon's phases by name, in `moon_phase_for_day`'s order.
const PHASE_NAMES: [&str; 8] = [
    t!("New moon"),
    t!("Waxing crescent"),
    t!("First quarter"),
    t!("Waxing gibbous"),
    t!("Full moon"),
    t!("Waning gibbous"),
    t!("Last quarter"),
    t!("Waning crescent"),
];
/// Days in each of the moon's phases.
const PHASE_DAYS: u32 = MOON_PHASE_DAYS;
/// The night a full moon is fullest, from its first.
const FULLEST: u32 = PHASE_DAYS / 2;
const CRATERS: usize = 9;
/// The first few are seas: wide and only a little darker.
const SEAS: usize = 3;
const SEA_SHADE: u8 = 12;
const CRATER_SHADE: u8 = 8;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Face {
    Orrery,
    Moon,
    Nights,
}

/// A crater or sea, in moon radii from the middle of the disc.
#[derive(Clone, Copy)]
struct Crater {
    u: f32,
    v: f32,
    r: f32,
    sea: bool,
}

pub struct StarMapScene {
    face: Face,
    /// Days from today shown on the orrery and the moon.
    offset: i32,
    /// Seconds Left or Right has been held.
    held: f32,
    /// The night picked, from tonight.
    night: usize,
    /// Seconds since the map opened, for twinkling.
    t: f32,
    craters: [Crater; CRATERS],
    /// Which of the coming nights, tonight first, a meteor shower is
    /// expected (worked out as the nights open).
    showers: [bool; NIGHTS],
}

impl StarMapScene {
    pub fn new() -> Self {
        Self {
            face: Face::Orrery,
            offset: 0,
            held: 0.0,
            night: 0,
            t: 0.0,
            craters: [Crater { u: 0.0, v: 0.0, r: 0.0, sea: false }; CRATERS],
            showers: [false; NIGHTS],
        }
    }
}

/// Every cat's moon has its own face, from its genome.
fn craters(seed: u64) -> [Crater; CRATERS] {
    let mut s = star_seed(seed) ^ 0x6D6F_6F6E;
    if s == 0 {
        s = 1;
    }
    core::array::from_fn(|i| {
        let mut f = || (xorshift32(&mut s) % 1000) as f32 / 1000.0;
        let sea = i < SEAS;
        let r = if sea { 0.18 + 0.12 * f() } else { 0.05 + 0.08 * f() };
        // Anywhere on the disc, clear of the rim.
        let (a, d) = (2.0 * PI * f(), (1.0 - r) * f().sqrt());
        Crater { u: d * a.cos(), v: d * a.sin(), r, sea }
    })
}

/// Whether a full moon begins on `day`.
fn full_starts(day: u32) -> bool {
    moon_phase_for_day(day) == FULL_MOON && (day == 0 || moon_phase_for_day(day - 1) != FULL_MOON)
}

/// The first day of the full moon showing on `day`, or of the next one.
fn full_moon_from(day: u32) -> u32 {
    let mut d = day;
    if moon_phase_for_day(d) == FULL_MOON {
        while !full_starts(d) {
            d -= 1;
        }
        return d;
    }
    while !full_starts(d) {
        d += 1;
    }
    d
}

/// The first day of the next witch moon from `day` on, within a year.
fn witch_moon_from(day: u32, season_offset: u16) -> Option<u32> {
    let mut d = full_moon_from(day);
    while d < day + YEAR_DAYS as u32 {
        if witch_moon(d, season_offset) {
            return Some(d);
        }
        d += MOON_CYCLE_DAYS;
    }
    None
}

/// The days of the eclipses in the year from `day` on, first to last.
fn eclipses_from(day: u32, season_offset: u16) -> impl Iterator<Item = u32> {
    // Eclipses fall on one day of each new moon: find the next, then
    // step a moon cycle at a time.
    let first = (day..day + MOON_CYCLE_DAYS)
        .find(|&d| moon_phase_for_day(d) == 0 && d % MOON_PHASE_DAYS == ECLIPSE_DAY_IN_PHASE)
        .unwrap_or(day);
    (first..day + YEAR_DAYS as u32)
        .step_by(MOON_CYCLE_DAYS as usize)
        .filter(move |&d| eclipse_on(d, season_offset).is_some())
}

/// Tonight, in days from today: the night that's on if it's still dark
/// after midnight (it began yesterday evening, -1), else this evening's.
fn tonight(ctx: &GameContext) -> i32 {
    -((TimeCategory::from_hour(ctx.time_hours).show_stars() && ctx.time_hours < 12) as i32)
}

/// Which of the coming nights, tonight first, a meteor shower is expected
/// while the stars are out and the sky is clear enough to see it, as the
/// weather is set to go. A night is named by the day it falls in the
/// evening of, and tonight is the one that's on if it's still dark,
/// else the next.
fn shower_nights(ctx: &GameContext) -> [bool; NIGHTS] {
    const DAY_MIN: i32 = 24 * 60;
    let stars = |hour: i32| TimeCategory::from_hour(hour as u8).show_stars();
    let now = ctx.time_hours as i32 * 60 + ctx.time_minutes as i32;
    let night_of = |min: i32| min.div_euclid(DAY_MIN) - (min.rem_euclid(DAY_MIN) < DAY_MIN / 2) as i32;
    let tonight = tonight(ctx);
    let mut nights = [false; NIGHTS];
    let mut start = 0;
    WeatherSystem::new().walk_forecast(ctx, (NIGHTS as u32 + 1) * 24, |e| {
        let end = start + e.duration_minutes as i32;
        if e.meteor_shower && meteor_weather_ok(e.weather) {
            // Each hour of the clock it covers.
            let mut at = now + start - (now + start).rem_euclid(60);
            while at < now + end {
                if stars(at.rem_euclid(DAY_MIN) / 60) {
                    let n = night_of(at) - tonight;
                    if (0..NIGHTS as i32).contains(&n) {
                        nights[n as usize] = true;
                    }
                }
                at += 60;
            }
        }
        start = end;
        start < (NIGHTS as i32 + 1) * DAY_MIN
    });
    nights
}

/// Where the world is on its orbit `year` of the way through the year:
/// New Year at the front, spring to the right, summer at the back.
fn orbit_point(year: f32) -> (f32, f32) {
    let a = 2.0 * PI * year;
    (SUN_X + ORBIT_RX * a.sin(), SUN_Y + ORBIT_RY * a.cos())
}

fn pt(x: f32, y: f32) -> Point {
    Point::new((x + 0.5) as i32, (y + 0.5) as i32)
}

/// A small world or moon at (`cx`, `cy`): lit on the side facing the
/// sun, only its rim on the night side. Clears behind it.
fn body(r: &mut Renderer, cx: f32, cy: f32, radius: f32) {
    let (sx, sy) = (SUN_X - cx, SUN_Y - cy);
    let c = pt(cx, cy);
    let ri = radius as i32 + 1;
    let (outer, inner) = ((radius + 0.5) * (radius + 0.5), (radius - 0.5) * (radius - 0.5));
    for y in -ri..=ri {
        for x in -ri..=ri {
            let d2 = (x * x + y * y) as f32;
            if d2 > outer {
                continue;
            }
            let lit = x as f32 * sx + y as f32 * sy > 0.0;
            r.draw_pixel(Point::new(c.x + x, c.y + y), lit || d2 > inner);
        }
    }
}

/// How dark the moon's face is at (`u`, `v`), as a dither level.
fn surface(u: f32, v: f32, craters: &[Crater]) -> u8 {
    let mut level = 16;
    for c in craters {
        let (du, dv) = (u - c.u, v - c.v);
        if du * du + dv * dv < c.r * c.r {
            level = level.min(if c.sea { SEA_SHADE } else { CRATER_SHADE });
        }
    }
    level
}

/// The moon at `age` (0 new, 0.5 full), lit on the right while waxing as
/// in the sky, with its seas and craters if given. The night side shows
/// only a dotted rim.
fn draw_moon(r: &mut Renderer, cx: i32, cy: i32, radius: i32, age: f32, craters: &[Crater]) {
    let rf = radius as f32;
    let c = (2.0 * PI * age).cos();
    let waxing = age < 0.5;
    let rim = (1.0 - 1.2 / rf) * (1.0 - 1.2 / rf);
    let edge = (1.0 + 0.5 / rf) * (1.0 + 0.5 / rf);
    for y in -radius..=radius {
        for x in -radius..=radius {
            let (u, v) = (x as f32 / rf, y as f32 / rf);
            let d2 = u * u + v * v;
            if d2 > edge {
                continue;
            }
            let w = (1.0 - v * v).max(0.0).sqrt();
            // How far into the day side, from the terminator.
            let into = if waxing { u - c * w } else { -c * w - u };
            let (px, py) = (cx + x, cy + y);
            if into <= 0.0 {
                if d2 > rim && (x + y).rem_euclid(2) == 0 {
                    r.draw_pixel(Point::new(px, py), true);
                }
                continue;
            }
            let level = ((into / TERMINATOR * 16.0) as u8).min(surface(u, v, craters));
            if dither::lit(px, py, level) {
                r.draw_pixel(Point::new(px, py), true);
            }
        }
    }
}

/// A round dot of `radius`.
fn disc(r: &mut Renderer, c: Point, radius: i32) {
    let reach = (radius as f32 + 0.5) * (radius as f32 + 0.5);
    for y in -radius..=radius {
        for x in -radius..=radius {
            if ((x * x + y * y) as f32) < reach {
                r.draw_pixel(Point::new(c.x + x, c.y + y), true);
            }
        }
    }
}

/// A ring on the orbit, 5x5, clearing the orbit's dots under it.
fn ring(r: &mut Renderer, c: Point) {
    for y in -2..=2i32 {
        for x in -2..=2i32 {
            let on = x.abs().max(y.abs()) == 2 && x.abs() + y.abs() < 4;
            r.draw_pixel(Point::new(c.x + x, c.y + y), on);
        }
    }
}

/// When in the year `h` falls, in days from New Year: from the start of
/// its first day to the end of its last, running on past the year's end
/// when it crosses New Year. The witch moon's is this year's (or the next,
/// once it's gone by), counting from `day`. Eclipses come a few a year, so
/// they're ringed one by one ([`eclipses_from`]) instead.
fn holiday_span(h: Holiday, day: u32, season_offset: u16) -> Option<(u32, u32)> {
    let year = YEAR_DAYS as u32;
    Some(match h {
        Holiday::WitchMoon => {
            let start = day_of_year(witch_moon_from(day, season_offset)?, season_offset);
            (start, start + PHASE_DAYS)
        }
        Holiday::FallLeaves => (FALL_LEAVES_DAYS.start, FALL_LEAVES_DAYS.end),
        Holiday::SpringBloom => (SPRING_BLOOM_DAYS.start, SPRING_BLOOM_DAYS.end),
        Holiday::WinterFest => (WINTER_FEST_FROM, year + WINTER_FEST_UNTIL + 1),
        Holiday::NewYear => (NEW_YEARS_EVE, year + 1),
        Holiday::Midsummer => (MIDSUMMER_DAYS.start, MIDSUMMER_DAYS.end),
        Holiday::Eclipse => return None,
    })
}

/// The holiday to name on `day`, the rarest first where two overlap.
fn holiday_on(day: u32, season_offset: u16) -> Option<Holiday> {
    let on = holidays::on_day(day, season_offset);
    [
        Holiday::Eclipse,
        Holiday::NewYear,
        Holiday::Midsummer,
        Holiday::WitchMoon,
        Holiday::WinterFest,
        Holiday::SpringBloom,
        Holiday::FallLeaves,
    ]
    .into_iter()
    .find(|&h| on.has(h))
}

impl StarMapScene {
    fn day(&self, ctx: &GameContext) -> u32 {
        (ctx.day_number as i64 + self.offset as i64).max(0) as u32
    }

    fn hours(ctx: &GameContext) -> f32 {
        ctx.time_hours as f32 + ctx.time_minutes as f32 / 60.0
    }

    /// Which day it is (Today, +3d, -2d), at the top left.
    fn draw_header(&self, r: &mut Renderer) {
        let mut when: String<12> = String::new();
        if self.offset == 0 {
            let _ = when.push_str(t!("Today"));
        } else {
            let mut n: String<6> = String::new();
            let _ = write!(n, "{:+}", self.offset);
            substitute(&mut when, t!("{n}d"), &[("n", n.as_str())]);
        }
        r.draw_text(when.as_str(), Point::new(0, 0));
    }

    fn draw_orrery(&self, ctx: &GameContext, r: &mut Renderer) {
        let day = self.day(ctx);
        let hours = Self::hours(ctx);
        let year = |d: u32| (day_of_year(d, ctx.season_offset) as f32 + hours / 24.0) / YEAR_DAYS;

        // The orbit, dotted, with a tick across it where each season starts.
        for i in 0..120 {
            if i % 2 == 0 {
                let (x, y) = orbit_point(i as f32 / 120.0);
                r.draw_pixel(pt(x, y), true);
            }
        }
        for d in [SPRING_START, SUMMER_START, FALL_START, FALL_END] {
            let a = 2.0 * PI * d as f32 / YEAR_DAYS;
            let (x, y) = orbit_point(d as f32 / YEAR_DAYS);
            let (nx, ny) = (ORBIT_RY * a.sin(), ORBIT_RX * a.cos());
            let len = (nx * nx + ny * ny).sqrt();
            let (nx, ny) = (2.0 * nx / len, 2.0 * ny / len);
            r.draw_line(pt(x - nx, y - ny), pt(x + nx, y + ny));
        }

        // A ring in the middle of each holiday...
        for h in Holiday::ALL {
            if let Some((from, until)) = holiday_span(h, day, ctx.season_offset) {
                let (x, y) = orbit_point((from + until) as f32 / 2.0 / YEAR_DAYS);
                ring(r, pt(x, y));
            }
        }
        // ...and on each eclipse in the year ahead.
        for d in eclipses_from(day, ctx.season_offset) {
            let (x, y) = orbit_point((day_of_year(d, ctx.season_offset) as f32 + 0.5) / YEAR_DAYS);
            ring(r, pt(x, y));
        }

        // The sun, its rays turning slowly.
        let sun = pt(SUN_X, SUN_Y);
        disc(r, sun, SUN_R);
        let spin = self.t * 0.4;
        for k in 0..8 {
            let a = spin + k as f32 * PI / 4.0;
            let (c, s) = (a.cos(), a.sin());
            let (r0, r1) = (SUN_R as f32 + 2.0, SUN_R as f32 + if k % 2 == 0 { 4.0 } else { 3.0 });
            r.draw_line(pt(SUN_X + c * r0, SUN_Y + s * r0), pt(SUN_X + c * r1, SUN_Y + s * r1));
        }

        // The world, and the moon round it in the same slanted plane: new
        // toward the sun, full away. Angles are taken in that plane, where
        // the world sits at (sin, cos) of its way round, front toward us.
        let yr = year(day);
        let (wx, wy) = orbit_point(yr);
        let th = 2.0 * PI * yr;
        let to_sun = (-th.cos()).atan2(-th.sin());
        // Turning the same way the world goes round the sun.
        let a = to_sun - 2.0 * PI * moon_age(day, hours);
        let (mx, my) = (wx + MOON_ORBIT_RX * a.cos(), wy + MOON_ORBIT_RY * a.sin());
        for i in 0..20 {
            let b = i as f32 * PI / 10.0;
            r.draw_pixel(pt(wx + MOON_ORBIT_RX * b.cos(), wy + MOON_ORBIT_RY * b.sin()), true);
        }
        // Whichever is nearer us goes in front.
        if a.sin() > 0.0 {
            body(r, wx, wy, WORLD_R);
            body(r, mx, my, SMALL_MOON_R);
        } else {
            body(r, mx, my, SMALL_MOON_R);
            body(r, wx, wy, WORLD_R);
        }

        self.draw_header(r);
        let mini = Point::new(128 - MOON_MINI.width as i32, 1);
        r.draw_sprite(&MOON_MINI, mini, SpriteOpts { frame: moon_phase_for_day(day) as usize, ..Default::default() });
        let season = Season::for_day(day, ctx.season_offset).label();
        r.draw_text_small(season, Point::new(0, 58));
        if let Some(h) = holiday_on(day, ctx.season_offset) {
            let name = match eclipse_on(day, ctx.season_offset) {
                Some(Eclipse::Total) if h == Holiday::Eclipse => t!("Total eclipse"),
                Some(Eclipse::Partial { .. }) if h == Holiday::Eclipse => t!("Partial eclipse"),
                _ => h.label(),
            };
            let w = name.chars().count() as i32 * SMALL_CHAR_W;
            r.draw_text_small(name, Point::new(128 - w, 58));
        }
    }

    fn draw_moon_face(&self, ctx: &GameContext, r: &mut Renderer) {
        // The sky above the treehouse telescope as the cat sees it, star for
        // star and twinkle for twinkle, stretched down the eyepiece, with
        // fainter stars between that only the lens picks out. None cross the moon.
        let left = star_window_left(ctx.day_number, telescope_camera_x());
        let phase = twinkle_phase_at(self.t);
        let seed = star_seed(ctx.pet_seed);
        let stars = generate_stars(seed);
        let clear_of_moon = |x: i32, y: i32| {
            let reach = MOON_R + 3;
            (x - MOON_X) * (x - MOON_X) + (y - MOON_Y) * (y - MOON_Y) > reach * reach
        };
        draw_screen_stars(r, &stars, left, phase, &clear_of_moon);
        let mut state = (seed ^ FAINT_SEED).max(1);
        for _ in 0..FAINT_STARS {
            let x = ((xorshift32(&mut state) % STAR_FIELD_WIDTH as u32) as i32 - left).rem_euclid(STAR_FIELD_WIDTH);
            let y = (xorshift32(&mut state) % 64) as i32;
            let crowded = stars.iter().any(|s| {
                let (sx, sy) = star_on_screen(s, left);
                (sx - x).abs() <= FAINT_GAP && (sy - y).abs() <= FAINT_GAP
            });
            if x < 128 && !crowded && clear_of_moon(x, y) {
                r.draw_pixel(Point::new(x, y), true);
            }
        }
        draw_moon(r, MOON_X, MOON_Y, MOON_R, moon_age(ctx.day_number, Self::hours(ctx)), &self.craters);
    }

    fn draw_nights(&self, ctx: &GameContext, r: &mut Renderer) {
        let first = (ctx.day_number as i32 + tonight(ctx)).max(0) as u32;
        // The picked night's moon by name (the witch moon by its own).
        let picked = first + self.night as u32;
        let phase = moon_phase_for_day(picked);
        let name = if phase == FULL_MOON && witch_moon(picked, ctx.season_offset) {
            t!("Witch moon")
        } else {
            PHASE_NAMES[phase as usize % 8]
        };
        r.draw_text(name, Point::new(0, 0));
        r.draw_line(Point::new(0, 9), Point::new(127, 9));

        for (n, &shower) in self.showers.iter().enumerate() {
            let x = 1 + n as i32 * NIGHT_W;
            let day = first + n as u32;
            let mut num: String<4> = String::new();
            let _ = write!(num, "{n}");
            let mut label: String<8> = String::new();
            substitute(&mut label, t!("{n}d"), &[("n", num.as_str())]);
            let lx = x + (NIGHT_W - label.chars().count() as i32 * CHAR_W) / 2;
            r.draw_text(label.as_str(), Point::new(lx, LABEL_Y));
            let mini = Point::new(x + (NIGHT_W - MOON_MINI.width as i32) / 2, MINI_Y);
            r.draw_sprite(&MOON_MINI, mini, SpriteOpts { frame: moon_phase_for_day(day) as usize, ..Default::default() });
            if shower {
                let icon = Point::new(x + (NIGHT_W - SHOWER_ICON as i32) / 2, SHOWER_Y);
                r.draw_sprite_raw(METEOR_SHOWER, SHOWER_ICON, SHOWER_ICON, icon, SpriteOpts::default());
            }
        }
        let px = 1 + self.night as i32 * NIGHT_W;
        r.draw_rect(Point::new(px, PICK_Y), Size::new(NIGHT_W as u32, PICK_H), false);

        if self.showers[self.night] {
            let text = t!("Meteor shower");
            let w = text.chars().count() as i32 * CHAR_W;
            r.draw_text(text, Point::new((128 - w) / 2, FOOTER_Y));
        }
    }

    /// Left/Right: a step for each press, then steps while held.
    fn steps(&mut self, buttons: &mut Buttons, dt: f32) -> i32 {
        let tap = buttons.was_just_pressed(Button::Right) as i32 - buttons.was_just_pressed(Button::Left) as i32;
        let dir = buttons.is_pressed(Button::Right) as i32 - buttons.is_pressed(Button::Left) as i32;
        if tap != 0 || dir == 0 {
            self.held = 0.0;
            return tap;
        }
        self.held += dt;
        if self.held >= HOLD_DELAY {
            self.held -= HOLD_STEP;
            return dir;
        }
        0
    }
}

impl Scene for StarMapScene {
    fn enter(&mut self, ctx: &mut GameContext) {
        self.face = Face::Orrery;
        self.offset = 0;
        self.held = 0.0;
        self.night = 0;
        self.craters = craters(ctx.pet_seed);
        self.showers = shower_nights(ctx);
    }

    fn update(&mut self, ctx: &mut GameContext, buttons: &mut Buttons, dt: f32) -> Option<SceneId> {
        self.t = (self.t + dt) % 3600.0;
        if buttons.was_just_pressed(Button::B) {
            return Some(ctx.last_main_scene);
        }
        if buttons.was_just_pressed(Button::A) || buttons.was_just_pressed(Button::Menu2) {
            self.face = match self.face {
                Face::Orrery => Face::Moon,
                Face::Moon => Face::Nights,
                Face::Nights => Face::Orrery,
            };
            if self.face == Face::Nights {
                self.showers = shower_nights(ctx);
                self.night = 0;
            }
        }
        match self.face {
            Face::Orrery => {
                let step = self.steps(buttons, dt);
                let today = ctx.day_number as i32;
                let mut day = self.day(ctx);
                if buttons.was_just_pressed(Button::Up) {
                    // The first full moon whose fullest night is still to come.
                    let mut d = day.saturating_sub(FULLEST);
                    while !full_starts(d) || d + FULLEST <= day {
                        d += 1;
                    }
                    day = d + FULLEST;
                } else if buttons.was_just_pressed(Button::Down) {
                    let mut d = day;
                    while d > 0 {
                        d -= 1;
                        if full_starts(d) && d + FULLEST < day {
                            day = d + FULLEST;
                            break;
                        }
                    }
                }
                let offset = day as i32 - today + step;
                self.offset = offset.clamp((-today).max(-SCRUB_DAYS), SCRUB_DAYS);
            }
            Face::Moon => {}
            Face::Nights => {
                let step =
                    buttons.was_just_pressed(Button::Right) as i32 - buttons.was_just_pressed(Button::Left) as i32;
                self.night = (self.night as i32 + step).clamp(0, NIGHTS as i32 - 1) as usize;
            }
        }
        None
    }

    fn draw(&self, ctx: &GameContext, renderer: &mut Renderer, _dt_ms: u64) {
        match self.face {
            Face::Orrery => self.draw_orrery(ctx, renderer),
            Face::Moon => self.draw_moon_face(ctx, renderer),
            Face::Nights => self.draw_nights(ctx, renderer),
        }
    }
}
