//! Seasonal events: the calendar they're read from (seasons on the
//! calendar months, each holiday once a year in its season, fireworks on
//! the right nights), the debug override, the host's holidays on a
//! playdate, and laying out holiday decorations around a room's plants.

#![cfg(feature = "desktop")]

mod common;

use catode32_core::{
    assets::{
        holiday::{
            GIFT_2_LOOK, PUMPKIN_LARGE, PUMPKIN_LARGE_LOOK, PUMPKIN_SMALL, PUMPKIN_SMALL_LOOK, WINTER_TREE_LOOK,
        },
        plants::{PlantStage, PotKind},
    },
    context::{GameContext, SeedKind, VisitRole, VisitState},
    gardening_ui::PlantSurface,
    holiday_decor::{
        place_room, Anim, Blocker, DecorSpec, HolidayDecorSet, Insert, Look, Near, Placed, RoomDecor, MAX_PLACED,
    },
    holidays::{self, Holiday, HolidayOverride, Holidays},
    plant_system::PlantLayer,
    save,
    scene::SceneId,
    social_msg::{decode_venv, encode_venv},
    time_system::{day_of_year, year, Season, Weather, FALL_END, FALL_START, SPRING_START, SUMMER_START},
    visit_world::{self, HostEnv, ShownPlant},
};
use common::fresh;

/// Ten years of days.
const DAYS: u32 = 365 * 10;

// --- Calendar ------------------------------------------------------------

#[test]
fn seasons_follow_the_calendar_months() {
    for d in 0..365 {
        let want = match d {
            0..=58 | 334..=364 => Season::Winter,
            59..=150 => Season::Spring,
            151..=242 => Season::Summer,
            _ => Season::Fall,
        };
        assert_eq!(Season::for_day(d, 0), want, "day of year {d}");
    }
    assert_eq!((SPRING_START, SUMMER_START, FALL_START, FALL_END), (59, 151, 243, 334));
}

#[test]
fn a_new_pet_starts_early_in_spring() {
    let ctx = fresh();
    assert_eq!(Season::for_day(ctx.day_number, ctx.season_offset), Season::Spring);
    assert_eq!(ctx.season, Season::Spring);
    let into_spring = day_of_year(ctx.day_number, ctx.season_offset) - SPRING_START;
    assert!(into_spring < 14, "{into_spring} days into spring");
}

#[test]
fn the_year_ticks_over_at_new_year() {
    for offset in [0u16, 66, 200, 364] {
        for day in 0..DAYS {
            let next_year = day_of_year(day + 1, offset) == 0;
            assert_eq!(year(day + 1, offset), year(day, offset) + next_year as u32, "offset {offset} day {day}");
        }
    }
}

/// The first day of each run of days `h` is on (at noon), and each run's
/// length, for a pet with `offset`.
fn runs(h: Holiday, offset: u16) -> Vec<(u32, u32)> {
    let mut out = Vec::new();
    let mut day = 0;
    while day < DAYS {
        if !holidays::at(day, offset, 12).has(h) {
            day += 1;
            continue;
        }
        let start = day;
        while day < DAYS && holidays::at(day, offset, 12).has(h) {
            day += 1;
        }
        out.push((start, day - start));
    }
    out
}

#[test]
fn each_date_holiday_comes_once_a_year_in_its_season() {
    let cases = [
        (Holiday::FallLeaves, Season::Fall, 46),
        (Holiday::SpringBloom, Season::Spring, 28),
        (Holiday::WinterFest, Season::Winter, 22),
    ];
    for offset in 0..365u16 {
        for (h, season, len) in cases {
            let runs = runs(h, offset);
            assert!(runs.len() >= 9, "{h:?} offset {offset}: {runs:?}");
            for (i, &(start, n)) in runs.iter().enumerate() {
                // Runs cut off by the ten years' ends are shorter.
                if start > 0 && start + n < DAYS {
                    assert_eq!(n, len, "{h:?} offset {offset} at {start}");
                }
                for d in start..start + n {
                    assert_eq!(Season::for_day(d, offset), season, "{h:?} offset {offset} day {d}");
                }
                // A year from the one before (unless that one was cut off).
                if i > 0 && runs[i - 1].0 > 0 && start + n < DAYS {
                    assert_eq!(start - runs[i - 1].0, 365, "{h:?} offset {offset}");
                }
            }
        }
    }
}

#[test]
fn the_witch_moon_is_a_holiday_too() {
    for offset in [0u16, 66, 120] {
        for day in 0..DAYS {
            let on = holidays::at(day, offset, 12).has(Holiday::WitchMoon);
            assert_eq!(on, catode32_core::time_system::witch_moon(day, offset));
        }
    }
}

/// Once a year a total eclipse, with a small partial one the new moon
/// before and a bigger one the new moon after, each on the same day of its
/// new moon; and the eclipse holiday on exactly those days.
#[test]
fn a_total_eclipse_comes_once_a_year_between_two_partial_ones() {
    use catode32_core::time_system::{
        eclipse_on, moon_phase_for_day, Eclipse, ECLIPSE_DAY_IN_PHASE, MOON_CYCLE_DAYS, MOON_PHASE_DAYS,
    };
    for offset in [0u16, 66, 120, 300] {
        let mut totals_by_year = std::collections::BTreeMap::new();
        for day in 0..DAYS {
            let e = eclipse_on(day, offset);
            assert_eq!(holidays::at(day, offset, 12).has(Holiday::Eclipse), e.is_some(), "offset {offset} day {day}");
            let Some(e) = e else { continue };
            assert_eq!(moon_phase_for_day(day), 0, "offset {offset} day {day}");
            assert_eq!(day % MOON_PHASE_DAYS, ECLIPSE_DAY_IN_PHASE);
            if e == Eclipse::Total {
                *totals_by_year.entry(year(day, offset)).or_insert(0) += 1;
                if day >= MOON_CYCLE_DAYS {
                    assert_eq!(eclipse_on(day - MOON_CYCLE_DAYS, offset), Some(Eclipse::Partial { deep: false }));
                }
                assert_eq!(eclipse_on(day + MOON_CYCLE_DAYS, offset), Some(Eclipse::Partial { deep: true }));
            }
        }
        // Every whole year in the ten.
        for y in year(0, offset) + 1..year(DAYS - 1, offset) {
            assert_eq!(totals_by_year.get(&y), Some(&1), "offset {offset} year {y}");
        }
    }
}

#[test]
fn new_year_fireworks_see_the_year_out() {
    for offset in 0..365u16 {
        let eve = (0..365).find(|&d| day_of_year(d, offset) == 364).unwrap();
        let on = |day: u32, hour: u8| holidays::at(day, offset, hour).has(Holiday::NewYear);
        let hours_on: Vec<(u32, u8)> = (eve.saturating_sub(1)..eve + 3)
            .flat_map(|d| (0..24).map(move |h| (d, h)))
            .filter(|&(d, h)| on(d, h))
            .collect();
        assert_eq!(hours_on, vec![(eve, 23), (eve + 1, 0)], "offset {offset}");
        assert_eq!(year(eve + 1, offset), year(eve, offset) + 1);
        assert!(holidays::at(eve, offset, 23).fireworks());
    }
}

#[test]
fn midsummer_fireworks_are_three_summer_nights() {
    for offset in 0..365u16 {
        let mut nights = Vec::new();
        // One whole calendar year.
        let jan1 = (1..366).find(|&d| day_of_year(d, offset) == 0).unwrap();
        for day in jan1..jan1 + 365 {
            let hours: Vec<u8> = (0..24).filter(|&h| holidays::at(day, offset, h).has(Holiday::Midsummer)).collect();
            if !hours.is_empty() {
                assert_eq!(hours, vec![21, 22], "offset {offset} day {day}");
                assert_eq!(Season::for_day(day, offset), Season::Summer);
                nights.push(day);
            }
        }
        assert_eq!(nights.len(), 3, "offset {offset}");
        assert_eq!(nights[2] - nights[0], 2, "offset {offset}: not in a row");
    }
}

// --- Override and saves ---------------------------------------------------

/// A day that's no holiday at all, for a fresh pet.
fn plain_day(ctx: &GameContext) -> u32 {
    (0..365)
        .find(|&d| holidays::at(d, ctx.season_offset, ctx.time_hours) == Holidays::NONE)
        .unwrap()
}

#[test]
fn the_debug_override_forces_or_clears_holidays() {
    let mut ctx = fresh();
    ctx.day_number = plain_day(&ctx);
    assert_eq!(ctx.holidays(), Holidays::NONE);

    for h in Holiday::ALL {
        ctx.holiday_override = HolidayOverride::Force(h);
        assert_eq!(ctx.holidays(), Holidays::only(h), "{h:?}");
    }

    // A real holiday, turned off.
    ctx.holiday_override = HolidayOverride::Auto;
    ctx.day_number = (0..365).find(|&d| holidays::at(d, ctx.season_offset, 12).has(Holiday::WinterFest)).unwrap();
    assert!(ctx.holidays().has(Holiday::WinterFest));
    ctx.holiday_override = HolidayOverride::Off;
    assert_eq!(ctx.holidays(), Holidays::NONE);
}

#[test]
fn the_override_isnt_saved_and_a_load_puts_the_season_right() {
    let _g = common::CwdGuard::enter();

    let mut ctx = fresh();
    ctx.holiday_override = HolidayOverride::Force(Holiday::WinterFest);
    // A cat saved in the middle of summer while showing the season the old
    // calendar had for that day.
    ctx.day_number = (0..365).find(|&d| day_of_year(d, ctx.season_offset) == 160).unwrap();
    ctx.season = Season::Spring;
    assert!(save::save(&mut ctx));

    let mut loaded = fresh();
    assert_eq!(save::load(&mut loaded), save::LoadOutcome::Loaded);
    assert_eq!(loaded.holiday_override, HolidayOverride::Auto);
    assert_eq!(loaded.day_number, ctx.day_number);
    assert_eq!(loaded.season_offset, ctx.season_offset);
    assert_eq!(loaded.season, Season::Summer);
}

// --- Playdates ------------------------------------------------------------

fn host_env(holidays: Option<Holidays>, year: u16) -> HostEnv {
    HostEnv {
        hour: 23,
        minute: 10,
        weather: Weather::Snow,
        season: Season::Winter,
        moon_phase: 1,
        moon_day: None,
        eclipse: None,
        temperature: -4,
        meteor_shower: false,
        station_owned: false,
        station_damaged: false,
        telescope_owned: false,
        crystal_ball_owned: false,
        litterbox_stage: 0,
        room: Some(SceneId::Inside),
        plants_hash: 7,
        holidays,
        year,
        day_of_year: Some(364),
    }
}

#[test]
fn the_hosts_holidays_travel_in_venv() {
    let set = Holidays::NONE.with(Holiday::WinterFest).with(Holiday::NewYear);
    for env in [host_env(Some(set), 3), host_env(Some(Holidays::NONE), 41), host_env(None, 0)] {
        let frame = encode_venv(&env);
        assert!(frame.len() <= catode32_core::social_msg::FRAME_MAX);
        assert_eq!(decode_venv(&frame), Some(env));
    }
}

#[test]
fn an_older_hosts_venv_means_no_holidays() {
    let frame = encode_venv(&host_env(Some(Holidays::only(Holiday::WitchMoon)), 9));
    // Older firmware sent only the first 14 bytes.
    let old = decode_venv(&frame[..14]).expect("still reads");
    assert_eq!((old.holidays, old.day_of_year), (None, None));
    assert_eq!(old.hour, 23);
    // Then the holidays and year, but not the day of the year.
    let old = decode_venv(&frame[..17]).expect("still reads");
    assert_eq!((old.holidays, old.year), (Some(Holidays::only(Holiday::WitchMoon)), 9));
    assert_eq!(old.day_of_year, None);
}

#[test]
fn a_guest_shows_the_hosts_holidays() {
    let mut ctx = fresh();
    ctx.day_number = plain_day(&ctx);
    ctx.visit = Some(VisitState {
        peer_addr: [1; 6],
        peer_id: [2; 6],
        peer_name: heapless::String::new(),
        role: VisitRole::Invitee,
        play_time: 0.0,
        greeted: false,
        room: Default::default(),
        guest: None,
        peer_protocol: 0,
    });
    visit_world::begin_guest(&mut ctx);
    // Until the host says, none.
    assert_eq!(ctx.holidays(), Holidays::NONE);

    let set = Holidays::NONE.with(Holiday::WinterFest).with(Holiday::NewYear);
    host_env(Some(set), 5).show(&mut ctx);
    assert_eq!(ctx.holidays(), set);
    assert_eq!(ctx.holiday_year(), 5);
    // And the planets where the host has them.
    assert_eq!(ctx.calendar_day(), Some(5 * 365 + 364));

    // An older host: none.
    host_env(None, 0).show(&mut ctx);
    assert_eq!(ctx.holidays(), Holidays::NONE);
}

// --- Laying decorations out ----------------------------------------------

const FLOORS: &[PlantSurface] = &[
    PlantSurface { y_snap: 63, layer: PlantLayer::Foreground, x_min: 0, x_max: 0 },
    PlantSurface { y_snap: 61, layer: PlantLayer::Midground, x_min: 10, x_max: 150 },
    PlantSurface { y_snap: 56, layer: PlantLayer::Background, x_min: 20, x_max: 90 },
];

static ROOM: RoomDecor = RoomDecor {
    tag: 99,
    world_width: 256,
    floors: FLOORS,
    blockers: &[Blocker { layer: PlantLayer::Background, y_snap: 56, x0: 50, x1: 60 }],
    sets: &[
        HolidayDecorSet {
            holiday: Holiday::WitchMoon,
            specs: &[
                DecorSpec { looks: &[&PUMPKIN_SMALL_LOOK], floors: &[2], x: 55, jitter: 30, next_to: None, chance: 100, anim: Anim::LitAtNight },
                DecorSpec { looks: &[&PUMPKIN_LARGE_LOOK], floors: &[0, 1], x: 40, jitter: 20, next_to: None, chance: 100, anim: Anim::LitAtNight },
                DecorSpec { looks: &[&PUMPKIN_LARGE_LOOK], floors: &[1, 0], x: 60, jitter: 40, next_to: None, chance: 70, anim: Anim::LitAtNight },
                DecorSpec { looks: &[&PUMPKIN_SMALL_LOOK], floors: &[], x: 0, jitter: 2, next_to: Some(Near::Beside(1, 26)), chance: 100, anim: Anim::LitAtNight },
            ],
        },
        HolidayDecorSet {
            holiday: Holiday::WinterFest,
            specs: &[
                DecorSpec { looks: &[&WINTER_TREE_LOOK], floors: &[2, 1, 0], x: 40, jitter: 4, next_to: None, chance: 100, anim: Anim::Cycle { period_ms: 500 } },
                DecorSpec { looks: &[&GIFT_2_LOOK], floors: &[], x: 0, jitter: 1, next_to: Some(Near::Beside(0, 11)), chance: 100, anim: Anim::Still },
                DecorSpec { looks: &[&GIFT_2_LOOK], floors: &[], x: 0, jitter: 1, next_to: Some(Near::Beside(0, -11)), chance: 100, anim: Anim::Still },
            ],
        },
    ],
};

fn layout(holidays: Holidays, seed: u64, year: u32, plants: &[Blocker]) -> heapless::Vec<Placed, MAX_PLACED> {
    let mut out = heapless::Vec::new();
    place_room(&ROOM, holidays, seed, year, plants, &mut out);
    out
}

/// Deterministic stand-ins for a room's plants.
fn some_plants(seed: u64, n: usize) -> Vec<Blocker> {
    let mut s = seed | 1;
    (0..n)
        .map(|_| {
            s ^= s << 13;
            s ^= s >> 7;
            s ^= s << 17;
            let layer = [PlantLayer::Background, PlantLayer::Midground, PlantLayer::Foreground][(s % 3) as usize];
            let x0 = (s >> 8) as i32 % 200;
            Blocker { layer, y_snap: floor_of(layer).y_snap, x0, x1: x0 + 9 + (s >> 20) as i32 % 20 }
        })
        .collect()
}

fn floor_of(layer: PlantLayer) -> &'static PlantSurface {
    FLOORS.iter().find(|f| f.layer == layer).unwrap()
}

/// Nothing overlaps a plant, the room's furniture, or another decoration,
/// and everything stands on a floor of its layer, within its span.
fn check(placed: &[Placed], plants: &[Blocker]) {
    let span = |p: &Placed| (p.x, p.x + p.width());
    for (i, p) in placed.iter().enumerate() {
        let (a0, a1) = span(p);
        let floor = floor_of(p.layer);
        let x_max = if floor.x_max == 0 { 256 } else { floor.x_max };
        assert!(a0 >= floor.x_min && a0 <= x_max, "{p:?} off its floor");
        assert_eq!(p.y_snap, floor.y_snap, "{p:?}");
        for b in plants.iter().chain(ROOM.blockers) {
            assert!(!(b.layer == p.layer && b.y_snap == p.y_snap && a0 < b.x1 && b.x0 < a1), "{p:?} on {b:?}");
        }
        for q in &placed[i + 1..] {
            let (b0, b1) = span(q);
            assert!(!(q.layer == p.layer && q.y_snap == p.y_snap && a0 < b1 && b0 < a1), "{p:?} on {q:?}");
        }
    }
}

#[test]
fn decorations_never_stand_on_plants_or_each_other() {
    let all = Holidays::NONE.with(Holiday::WitchMoon).with(Holiday::WinterFest);
    for seed in 0..300u64 {
        for n in [0, 4, 12, 24] {
            let plants = some_plants(seed * 31 + n as u64, n);
            let placed = layout(all, seed, seed as u32 % 7, &plants);
            check(&placed, &plants);
        }
    }
}

#[test]
fn a_crowded_room_leaves_decorations_out_rather_than_overlap() {
    // Every floor wall to wall with plants.
    let plants: Vec<Blocker> = [PlantLayer::Background, PlantLayer::Midground, PlantLayer::Foreground]
        .into_iter()
        .map(|layer| Blocker { layer, y_snap: floor_of(layer).y_snap, x0: -50, x1: 400 })
        .collect();
    let all = Holidays::NONE.with(Holiday::WitchMoon).with(Holiday::WinterFest);
    for seed in 0..50 {
        assert!(layout(all, seed, 0, &plants).is_empty());
    }
}

#[test]
fn presents_stay_by_the_tree() {
    for seed in 0..200 {
        let plants = some_plants(seed, 8);
        let placed = layout(Holidays::only(Holiday::WinterFest), seed, 1, &plants);
        check(&placed, &plants);
        let Some(tree) = placed.iter().find(|p| core::ptr::eq(p.look, &WINTER_TREE_LOOK)) else {
            assert!(placed.is_empty(), "presents without a tree");
            continue;
        };
        for p in placed.iter().filter(|p| core::ptr::eq(p.look, &GIFT_2_LOOK)) {
            assert_eq!(p.layer, tree.layer);
        }
    }
}

#[test]
fn the_layout_holds_all_year_and_changes_from_year_to_year() {
    let plants = some_plants(5, 6);
    for seed in 0..100u64 {
        let a = layout(Holidays::only(Holiday::WitchMoon), seed, 3, &plants);
        assert_eq!(a, layout(Holidays::only(Holiday::WitchMoon), seed, 3, &plants));
        let years: Vec<_> = (0..10).map(|y| layout(Holidays::only(Holiday::WitchMoon), seed, y, &plants)).collect();
        assert!(years.iter().any(|y| *y != years[0]), "seed {seed}: the same every year");
    }
}

#[test]
fn no_holiday_no_decorations() {
    assert!(layout(Holidays::NONE, 1, 1, &[]).is_empty());
    // Fireworks and leaves aren't things on the floor.
    let other = Holidays::NONE.with(Holiday::NewYear).with(Holiday::FallLeaves);
    assert!(layout(other, 1, 1, &[]).is_empty());
}

#[test]
fn only_plants_on_a_decoration_floor_are_in_the_way() {
    let shown = |layer: PlantLayer, y: u8| ShownPlant {
        seed: Some(SeedKind::Sunflower),
        stage: PlantStage::Mature,
        layer,
        pot: PotKind::Medium,
        mirror: false,
        x: 30,
        y,
    };
    // On the back floor: in the way, around the pot.
    let b = ROOM.plant_blocker(&shown(PlantLayer::Background, 56)).expect("on the floor");
    assert_eq!(b.layer, PlantLayer::Background);
    assert!(b.x0 <= 30 && b.x1 >= 30 + 17);
    // Up on a shelf or sill of the same layer: not.
    assert_eq!(ROOM.plant_blocker(&shown(PlantLayer::Background, 29)), None);
}

/// Stand-in carvings: the real ones live in `assets::holiday`.
static CARVINGS: [Insert; 3] = [
    Insert { sprite: &DOT, at: (4, 6) },
    Insert { sprite: &DOT, at: (12, 6) },
    Insert { sprite: &DOT, at: (8, 14) },
];
static DOT: catode32_core::render::Sprite = catode32_core::render::Sprite {
    width: 1,
    height: 1,
    frames: &[b"\x80"],
    fill_frames: None,
};
static CARVED: Look = Look { body: &PUMPKIN_LARGE, inserts: &CARVINGS, flips: true };
static BARE: Look = Look::plain(&PUMPKIN_SMALL);

static CARVED_ROOM: RoomDecor = RoomDecor {
    tag: 98,
    world_width: 256,
    floors: FLOORS,
    blockers: &[],
    sets: &[HolidayDecorSet {
        holiday: Holiday::WitchMoon,
        specs: &[
            DecorSpec { looks: &[&CARVED], floors: &[0], x: 40, jitter: 0, next_to: None, chance: 100, anim: Anim::LitAtNight },
            DecorSpec { looks: &[&BARE], floors: &[0], x: 120, jitter: 0, next_to: None, chance: 100, anim: Anim::LitAtNight },
        ],
    }],
};

#[test]
fn each_pumpkin_wears_a_carving_that_fits_it() {
    let mut worn = [false; 3];
    for year in 0..60 {
        let mut out = heapless::Vec::new();
        place_room(&CARVED_ROOM, Holidays::only(Holiday::WitchMoon), 7, year, &[], &mut out);
        assert_eq!(out.len(), 2);
        let carved = out.iter().find(|p| core::ptr::eq(p.look, &CARVED)).unwrap();
        let insert = carved.insert.expect("a carved pumpkin wears one of its inserts");
        let i = CARVINGS.iter().position(|c| core::ptr::eq(c, insert)).expect("one that fits it");
        worn[i] = true;
        // A pumpkin with no inserts wears none.
        let plain = out.iter().find(|p| core::ptr::eq(p.look, &BARE)).unwrap();
        assert!(plain.insert.is_none());
    }
    assert_eq!(worn, [true; 3], "every carving turns up some year");
}
