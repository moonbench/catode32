//! The cat's inner life (`spirit`): its sense of real time across boots.

#![cfg(feature = "desktop")]

use catode32_core::spirit::clock::{gap_from_rtc, BootGap, RealClock, DAY_SECS, MARK_SLACK_SECS};

const S: u64 = 1_000_000;

#[test]
fn clock_counts_real_time_in_small_steps() {
    let mut c = RealClock::new();
    // A day of 50 ms frames: no fraction of a second is lost.
    for _ in 0..(DAY_SECS * 20) {
        c.advance(0.05);
    }
    assert!((c.secs() as i64 - DAY_SECS as i64).abs() <= 1, "{}", c.secs());
    assert_eq!(c.day(), 0u32.max(c.secs() / DAY_SECS));
    // Bad steps are ignored.
    let before = c.secs();
    c.advance(-5.0);
    c.advance(f32::NAN);
    assert_eq!(c.secs(), before);
}

#[test]
fn time_off_is_measured_from_the_rtc_mark() {
    // Saved at 1000 s; the mark caught the clock at 1003 s with the RTC at
    // 50 s; it boots with the RTC at 2 h 50 s: the device was off ~2 h.
    let gap = gap_from_rtc(1000, 1003, 50 * S, (7200 + 50) * S);
    assert_eq!(gap, Some(7203));

    let mut c = RealClock::from_saved(1000, 0);
    c.resume(BootGap::Known(7203));
    assert_eq!(c.secs(), 8203);
    assert_eq!(c.continuous_secs(), 8203, "a measured gap keeps continuity");

    // A mark a little older than the save (a save between marks) is fine.
    assert_eq!(gap_from_rtc(1000, 1000 - MARK_SLACK_SECS, 0, 100 * S), Some(40));
}

#[test]
fn power_loss_means_the_cat_loses_track_of_time() {
    // RTC restarted under the mark (power-on, brownout).
    assert_eq!(gap_from_rtc(1000, 1003, 900 * S, 2 * S), None);
    // A mark from long before the save can't speak for it.
    assert_eq!(gap_from_rtc(100_000, 1000, 0, 10 * S), None);

    let mut c = RealClock::from_saved(50_000, 10_000);
    c.resume(BootGap::Unknown);
    assert_eq!(c.secs(), 50_000, "the clock stays where it was saved");
    assert_eq!(c.continuous_secs(), 0, "and its hours of the day start over");
}

use catode32_core::spirit::expect::Expectation;
use catode32_core::spirit::rhythm::Rhythm;

#[test]
fn a_daily_habit_becomes_expected_and_fades_when_dropped() {
    let mut r = Rhythm::new();
    let mut day = 0;
    // Visits at 8 every day: expected within four days, not after one.
    r.credit(day, 8);
    assert!(!r.expects(8), "one visit isn't a habit");
    while !r.expects(8) {
        day += 1;
        r.credit(day, 8);
        assert!(day < 4, "a daily visit should be expected within four days");
    }
    // Keep it up for a couple of weeks.
    for _ in 0..14 {
        day += 1;
        r.credit(day, 8);
    }
    assert!(r.expects(8));
    assert!(!r.expects(14), "hours nobody comes aren't expected");
    // Neighbouring hours share a little, but aren't a habit of their own.
    assert!(r.likelihood(7) > 0.0 && !r.expects(7));

    // Stop coming: one odd day doesn't end it, about a week does.
    r.roll_to(day + 2);
    assert!(r.expects(8), "two days missed is still a habit");
    let mut gone = 2;
    while r.expects(8) {
        gone += 1;
        r.roll_to(day + gone);
        assert!(gone <= 8, "a dropped habit should fade within about a week");
    }
    assert!(gone >= 4, "but not after a few days ({gone})");
}

#[test]
fn a_visit_counts_once_per_hour_per_day() {
    let mut once = Rhythm::new();
    let mut many = Rhythm::new();
    for day in 0..3 {
        once.credit(day, 20);
        for _ in 0..10 {
            many.credit(day, 20);
        }
    }
    assert_eq!(once, many);
}

#[test]
fn fading_over_days_at_once_matches_day_by_day() {
    let mut r = Rhythm::new();
    for day in 0..6 {
        r.credit(day, 9);
    }
    let mut stepped = r;
    for day in 6..=12 {
        stepped.roll_to(day);
    }
    let mut jumped = r;
    jumped.roll_to(12);
    // Rounding to whole bin steps each day can differ by a step or so.
    for (a, b) in stepped.bins().iter().zip(jumped.bins()) {
        assert!((*a as i32 - *b as i32).abs() <= 2, "{a} vs {b}");
    }
    assert_eq!(stepped.expected_mask(), jumped.expected_mask());
}

#[test]
fn surprise_shrinks_as_the_cat_learns() {
    let mut e = Expectation::new(8.0, 1.0, 0.5);
    let first = e.observe(11.0, 0.2);
    assert!(first > 2.0, "{first}");
    assert!(e.surprise(5.0) < 0.0, "less than usual is negative surprise");
    let mut last = first;
    for _ in 0..20 {
        last = e.observe(11.0, 0.2);
    }
    assert!(last < 0.5, "the same thing again and again stops surprising ({last})");
}

use catode32_core::{context::GameContext, led::Led, spirit};

fn cat_with(level: f32) -> GameContext {
    let mut ctx = GameContext::new(Led::new());
    for s in [
        &mut ctx.fullness,
        &mut ctx.comfort,
        &mut ctx.affection,
        &mut ctx.cleanliness,
        &mut ctx.fulfillment,
        &mut ctx.energy,
        &mut ctx.serenity,
    ] {
        *s = level;
    }
    ctx
}

fn live(ctx: &mut GameContext, hours: f32) {
    for _ in 0..(hours * 3600.0 / 5.0) as u32 {
        spirit::advance(ctx, 5.0);
    }
}

#[test]
fn a_good_life_leaves_a_good_mood_and_a_hard_one_lingers() {
    let mut loved = cat_with(85.0);
    let mut neglected = cat_with(15.0);
    live(&mut loved, 12.0);
    live(&mut neglected, 12.0);
    assert!(loved.spirit.mood.mood > 0.2, "{}", loved.spirit.mood.mood);
    assert!(neglected.spirit.mood.mood < -0.2, "{}", neglected.spirit.mood.mood);

    // Things get better, but a bad mood takes hours to lift.
    for s in [&mut neglected.fullness, &mut neglected.affection, &mut neglected.comfort] {
        *s = 85.0;
    }
    let before = neglected.spirit.mood.mood;
    live(&mut neglected, 1.0);
    assert!(neglected.spirit.mood.mood > before, "it starts to lift");
    assert!(neglected.spirit.mood.mood < 0.0, "but not within the hour");
}

#[test]
fn the_weather_of_the_mind_wanders_but_stays_near_home() {
    let mut ctx = cat_with(50.0);
    ctx.rng = 12345;
    let (mut lo, mut hi) = (0.0f32, 0.0f32);
    for _ in 0..(14 * 24) {
        live(&mut ctx, 1.0);
        lo = lo.min(ctx.spirit.mood.drift);
        hi = hi.max(ctx.spirit.mood.drift);
    }
    assert!(hi - lo > 0.15, "it moves: {lo}..{hi}");
    assert!(lo > -0.5 && hi < 0.5, "within reason: {lo}..{hi}");
}

use catode32_core::places::Strangeness;
use catode32_core::spirit::novelty::on_scan;

/// One hourly scan: `new` never heard, `learning` heard but not yet known.
fn scan(ctx: &mut GameContext, new: f32, learning: f32) {
    on_scan(ctx, Strangeness { new, learning }, true, true);
    live(ctx, 1.0);
}

#[test]
fn a_place_it_can_learn_fascinates_and_one_it_cannot_overwhelms() {
    // A new place that stays put: everything new, then being learned.
    let mut learner = cat_with(60.0);
    scan(&mut learner, 1.0, 0.0);
    for _ in 0..3 {
        scan(&mut learner, 0.0, 1.0);
    }
    let c = &learner.spirit.curiosity;
    assert!(c.fascination > 0.2, "fascinated by what it's learning ({})", c.fascination);
    assert_eq!(c.overwhelm, 0.0);

    // Somewhere everything is new every time: nothing to learn.
    let mut crowd = cat_with(60.0);
    for _ in 0..3 {
        scan(&mut crowd, 0.9, 0.05);
    }
    let c = &crowd.spirit.curiosity;
    assert!(c.overwhelm > 0.3, "overwhelmed ({})", c.overwhelm);
    assert!(c.fascination < 0.05, "not fascinated ({})", c.fascination);

    // Living with it, the cat gets used to it.
    for _ in 0..12 {
        scan(&mut crowd, 0.9, 0.05);
    }
    assert!(crowd.spirit.curiosity.overwhelm < 0.15, "used to it ({})", crowd.spirit.curiosity.overwhelm);
}

use catode32_core::behavior::BehaviorId;
use catode32_core::spirit::habits;

#[test]
fn what_the_player_is_there_for_becomes_a_habit_and_fades() {
    let mut ctx = cat_with(60.0);
    for _ in 0..30 {
        habits::begin(&mut ctx, BehaviorId::Kneading);
        live(&mut ctx, 0.05);
        ctx.spirit.visits.last_seen = ctx.spirit.clock.secs();
        live(&mut ctx, 0.05);
        habits::end(&mut ctx, BehaviorId::Kneading, None, true, None);
    }
    let grown = habits::lean(BehaviorId::Kneading, &ctx);
    assert!(grown > 0.05, "leans toward it ({grown})");
    assert_eq!(habits::lean(BehaviorId::Zoomies, &ctx), 0.0, "and only it");

    // Two weeks without: about half.
    ctx.spirit.habits.fade(14);
    let faded = habits::lean(BehaviorId::Kneading, &ctx);
    assert!(faded < 0.6 * grown && faded > 0.4 * grown, "{grown} -> {faded}");
}

use catode32_core::spirit::moments::{Kind, Moment, Moments, SLOTS};

#[test]
fn moments_keep_the_strongest_and_come_back_a_year_on() {
    let m = |kind, day, strength| Moment { kind, day, strength };
    let mut mo = Moments::new();
    for i in 0..SLOTS as u32 {
        mo.keep(m(Kind::Reunion, i * 30, 100 + i as u8));
    }
    assert_eq!(mo.ring.len(), SLOTS);

    // The same kind within a week is the same moment.
    mo.keep(m(Kind::Reunion, 3, 200));
    assert_eq!(mo.ring.len(), SLOTS);
    assert!(mo.ring.iter().any(|x| x.day == 3 && x.strength == 200));

    // Full: a faint new moment is let go, a strong one pushes out the faintest.
    mo.keep(m(Kind::FriendMet, 900, 50));
    assert!(!mo.has(Kind::FriendMet));
    mo.keep(m(Kind::FriendMet, 900, 180));
    assert!(mo.has(Kind::FriendMet));
    assert!(!mo.ring.iter().any(|x| x.strength == 101), "the faintest went");

    // A year (of game days) later both have faded, but an anniversary
    // brings one back.
    let mut mo = Moments::new();
    mo.keep(m(Kind::NewPlace, 10, 255));
    mo.keep(m(Kind::Nursed, 100, 255));
    mo.roll(10, 375);
    let s = |k| mo.ring.iter().find(|x| x.kind == k).map_or(0, |x| x.strength);
    assert!(s(Kind::Nursed) < 100, "faded ({})", s(Kind::Nursed));
    assert!(s(Kind::NewPlace) >= s(Kind::Nursed) + 50, "remembered on its anniversary");
}

#[test]
fn coming_home_is_never_forgotten_and_snow_comes_round_again() {
    let m = |kind, day, strength| Moment { kind, day, strength };
    let mut mo = Moments::new();
    mo.keep(m(Kind::Adopted, 0, 10));
    // A full ring of strong moments can't push it out, and years can't fade it.
    for i in 0..SLOTS as u32 * 2 {
        mo.keep(m(Kind::Reunion, 100 + i * 30, 250));
    }
    mo.roll(0, 2000);
    let home = mo.ring.iter().find(|x| x.kind == Kind::Adopted).expect("still there");
    assert_eq!(home.strength, 255);

    // Snow is one memory, kept fresh while it snows...
    let mut mo = Moments::new();
    mo.keep(m(Kind::Snow, 10, 200));
    mo.roll(10, 30);
    mo.keep(m(Kind::Snow, 30, 200));
    assert_eq!(mo.ring.iter().filter(|x| x.kind == Kind::Snow).count(), 1);
    assert_eq!(mo.ring[0].day, 30);
    // ...fades through summer and autumn...
    mo.roll(30, 300);
    assert!(mo.ring.iter().all(|x| x.strength < 10), "faded by next winter");
    // ...and the next snow makes it fresh again.
    mo.keep(m(Kind::Snow, 330, 200));
    let snow = mo.ring.iter().find(|x| x.kind == Kind::Snow).unwrap();
    assert_eq!((snow.day, snow.strength), (330, 200));
}

use catode32_core::spirit::{
    brain::Brain,
    senses::{Sense, SENSES},
};

fn ticks(b: &mut Brain, rng: &mut u32, minutes: u32, lit: &[Sense]) {
    for _ in 0..minutes * 12 {
        lit.iter().for_each(|&s| b.light(s));
        b.tick(0.6, false, rng);
    }
}

/// A few weeks: most days it's dressed cozily, taken outside, then loved
/// on; it's also fed kibble in the kitchen, dressed in nothing.
fn cozy_walks(seed: u64) -> (Brain, u32) {
    let (mut b, mut rng) = (Brain::new(), 77);
    b.grow(seed);
    for _ in 0..20 {
        ticks(&mut b, &mut rng, 5, &[Sense::Cozy, Sense::Comfy, Sense::Day]);
        ticks(&mut b, &mut rng, 5, &[Sense::Cozy, Sense::Outside, Sense::Day]);
        b.light(Sense::Love);
        b.matters(1.0);
        ticks(&mut b, &mut rng, 10, &[Sense::Cozy, Sense::Outside, Sense::Day]);
        ticks(&mut b, &mut rng, 90, &[Sense::Bare, Sense::Comfy, Sense::Evening]);
        b.light(Sense::Fed);
        b.light(Sense::Kibble);
        b.matters(1.0);
        ticks(&mut b, &mut rng, 10, &[Sense::Bare, Sense::Utility, Sense::Evening]);
        ticks(&mut b, &mut rng, 90, &[Sense::Bare, Sense::Comfy, Sense::Night]);
    }
    (b, rng)
}

#[test]
fn part_of_a_familiar_moment_brings_back_the_rest() {
    for seed in 1..=20u64 {
        let (mut b, mut rng) = cozy_walks(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15));
        // Just the clothes, for a while: how bright does each sense echo?
        let mut echo = [0.0f32; SENSES];
        for _ in 0..12 * 60 {
            ticks_one(&mut b, &mut rng, Sense::Cozy);
            echo.iter_mut().zip(b.echo).for_each(|(e, x)| *e += x);
        }
        let e = |s: Sense| echo[s as usize];
        let (near, far) = (e(Sense::Outside).min(e(Sense::Love)), e(Sense::Kibble).max(e(Sense::Utility)));
        assert!(near > 5.0 && near > 1.5 * far, "seed {seed}: near {near} far {far}");
    }
}

fn ticks_one(b: &mut Brain, rng: &mut u32, s: Sense) {
    b.light(s);
    b.tick(0.6, false, rng);
}

#[test]
fn the_same_life_wires_two_cats_differently() {
    assert_eq!(cozy_walks(1).0.cells, cozy_walks(1).0.cells);
    assert_ne!(cozy_walks(1).0.cells, cozy_walks(2).0.cells);
}

#[test]
fn good_thoughts_draw_it_in_and_bad_ones_put_it_off() {
    use catode32_core::behavior::BehaviorId;
    use catode32_core::spirit::affect::priority_scale;
    // One thought on its mind, of playing outdoors, feeling like `feeling`.
    let cat = |feeling: f32| {
        let mut ctx = cat_with(50.0);
        let b = &mut ctx.spirit.brain;
        b.grow(1);
        b.cells[0].to = [Sense::Playing as u8, Sense::Outside as u8, 0, 1, 2];
        b.cells[0].weight = [1.0, 1.0, 0.0, 0.0, 0.0];
        b.cells[0].feeling = feeling;
        b.firing[0] = 1.0;
        ctx
    };
    let (good, none, bad) = (cat(0.8), cat(0.0), cat(-0.8));
    let scale = |ctx, id| priority_scale(id, ctx);
    assert!(scale(&good, BehaviorId::Zoomies) < scale(&none, BehaviorId::Zoomies));
    assert!(scale(&bad, BehaviorId::Zoomies) > scale(&none, BehaviorId::Zoomies));
    assert_eq!(scale(&good, BehaviorId::SelfGrooming), scale(&none, BehaviorId::SelfGrooming));
    let yard = |ctx| spirit::curiosity::patrol_weight(ctx, catode32_core::scene::SceneId::Outside);
    assert!(yard(&good) > yard(&none) && yard(&bad) < yard(&none) && yard(&bad) > 0.0);
}

#[test]
fn a_month_leaves_the_brain_in_bounds() {
    let mut ctx = cat_with(70.0);
    let mut thoughts = 0;
    for h in 0..24 * 30u32 {
        ctx.time_hours = (h % 24) as u8;
        let night = h % 24 < 8;
        ctx.current_behavior_name = Some(if night { "sleeping" } else { "idle" });
        if h % 5 == 0 && !night {
            ctx.spirit.brain.light(Sense::Love);
            ctx.spirit.brain.matters(0.8);
        }
        for _ in 0..720 {
            let was = ctx.spirit.brain.firing;
            spirit::advance(&mut ctx, 5.0);
            thoughts += ctx.spirit.brain.firing.iter().zip(was).filter(|(a, b)| **a > *b).count();
        }
        let b = &ctx.spirit.brain;
        let all = b.echo.iter().chain(&b.firing).chain(&b.lit).chain(b.cells.iter().flat_map(|c| c.weight.iter()));
        for v in all.chain(b.cells.iter().map(|c| &c.strength)) {
            assert!((0.0..=1.0).contains(v), "{v}");
        }
        assert!(b.cells.iter().all(|c| c.feeling.abs() <= 1.0));
    }
    let per_hour = thoughts as f32 / (24.0 * 30.0);
    // It thinks now and then: neither silent nor a constant buzz.
    assert!((2.0..200.0).contains(&per_hour), "{per_hour}");
}

#[test]
fn something_new_is_slept_on_before_it_is_kept() {
    use catode32_core::spirit::brain::{CELLS, KEPT};
    let mut ctx = cat_with(70.0);
    let b = &mut ctx.spirit.brain;
    b.grow(1);
    // A long life: every kept cell is well worn, and none is about this.
    for (i, c) in b.cells[..KEPT].iter_mut().enumerate() {
        c.to = [Sense::Bare as u8, Sense::Kibble as u8, Sense::Utility as u8, Sense::Night as u8, Sense::Fed as u8];
        c.weight = [0.8; 5];
        c.strength = 0.6 + 0.03 * i as f32;
    }
    let kept = b.cells[..KEPT].to_vec();
    let mut rng = 77;
    for _ in 0..12 {
        b.light(Sense::Love);
        b.matters(1.0);
        ticks(b, &mut rng, 15, &[Sense::Cozy, Sense::Vacation, Sense::Day]);
    }
    assert_eq!(b.cells[..KEPT], kept[..], "awake, the kept cells are left alone");
    let about = |c: &catode32_core::spirit::brain::Cell| c.links().any(|(s, w)| s == Sense::Vacation && w > 0.5);
    let new = (KEPT..CELLS).find(|&i| about(&b.cells[i])).expect("a young cell learned it");
    assert!(b.cells[new].strength > 0.75, "{}", b.cells[new].strength);

    ctx.current_behavior_name = Some("sleeping");
    spirit::advance(&mut ctx, 60.0);
    let b = &ctx.spirit.brain;
    assert!(b.cells[..KEPT].iter().any(about), "asleep, it's kept");
    assert!(b.cells[KEPT..].iter().any(|c| c.to == kept[0].to), "the one it replaced is still there, for now");
}

#[test]
fn echoes_travel_but_die_away() {
    use catode32_core::spirit::brain::Cell;
    let mut b = Brain::new();
    // A chain: each cell shares one sense with the next, as strongly as can be.
    for i in 0..5u8 {
        b.cells[i as usize] = Cell { to: [i, i + 1, u8::MAX, u8::MAX, u8::MAX], weight: [1.0, 1.0, 0.0, 0.0, 0.0], feeling: 0.0, strength: 1.0 };
    }
    b.echo[0] = 1.0;
    let mut far = 0.0f32;
    let mut most = 1.0f32;
    let mut rng = 5;
    for _ in 0..12 * 30 {
        // Nothing fires, so nothing adds to it.
        b.firing = [0.0; catode32_core::spirit::brain::CELLS];
        b.tick(0.0, false, &mut rng);
        if b.firing.iter().any(|&f| f > 0.0) {
            b.echo.iter_mut().for_each(|e| *e = e.min(most));
        }
        far = far.max(b.echo[3]);
        let now = b.echo.iter().copied().fold(0.0, f32::max);
        assert!(now <= most);
        most = now;
    }
    assert!(far > 0.02, "it reaches three steps on: {far}");
    assert!(most < 0.001, "and is gone in half an hour: {most}");
}

#[test]
fn the_young_cells_outlast_a_reset_but_not_a_new_cat() {
    use catode32_core::spirit::brain;
    let mut before = cat_with(50.0);
    before.pet_seed = 7;
    before.spirit.brain.grow(7);
    let packed = |b: &Brain| b.cells.map(|c| c.pack());
    brain::note(&before);

    let mut after = cat_with(50.0);
    after.pet_seed = 8;
    brain::recall(&mut after);
    assert!(!after.spirit.brain.ready, "someone else's");
    after.pet_seed = 7;
    brain::recall(&mut after);
    assert_eq!(packed(&after.spirit.brain), packed(&before.spirit.brain));
}

#[test]
fn what_stands_out_is_sensed() {
    let mut ctx = cat_with(50.0);
    let lit = |ctx: &catode32_core::context::GameContext, s: Sense| ctx.spirit.brain.lit[s as usize] > 0.9;
    let new = [Sense::You, Sense::Fright, Sense::New, Sense::Hungry, Sense::High];
    spirit::advance(&mut ctx, 5.0);
    assert!(new.iter().all(|&s| !lit(&ctx, s)));
    spirit::visits::on_player_active(&mut ctx);
    ctx.spirit.affect.alarm(0.5);
    ctx.spirit.affect.interest(0.5);
    ctx.fullness = 10.0;
    ctx.perch = Some(catode32_core::behaviors::climbing::Perched { idx: 0, x: 0, floor_y: 0 });
    spirit::advance(&mut ctx, 5.0);
    for s in new {
        assert!(lit(&ctx, s), "{}", s.label());
    }

    // The litterbox, from the bathroom; the plants, from their room.
    ctx.last_main_scene = catode32_core::scene::SceneId::Bathroom;
    spirit::advance(&mut ctx, 5.0);
    assert!(lit(&ctx, Sense::CleanLitter) && !lit(&ctx, Sense::SmellyLitter));
    ctx.litterbox.uses = catode32_core::litterbox::SMELLY_USES;
    spirit::advance(&mut ctx, 5.0);
    assert!(lit(&ctx, Sense::SmellyLitter));
    ctx.reset_plants_to_starter();
    ctx.last_main_scene = ctx.plants[0].scene;
    ctx.plants.iter_mut().for_each(|p| p.stage = catode32_core::assets::plants::PlantStage::Dead);
    spirit::advance(&mut ctx, 5.0);
    assert!(lit(&ctx, Sense::Wilting));
    let two = [ctx.plants[0].clone(), ctx.plants[0].clone()];
    ctx.plants.clear();
    for mut p in two {
        p.stage = catode32_core::assets::plants::PlantStage::Thriving;
        let _ = ctx.plants.push(p);
    }
    spirit::advance(&mut ctx, 5.0);
    assert!(lit(&ctx, Sense::Blooming));
}
