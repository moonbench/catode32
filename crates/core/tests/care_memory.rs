//! Slow stats move through the care memory: care raises where they're
//! heading, not the stat itself; spaced-out care counts more than spam; and
//! a fresh memory starts out matching the cat, so nothing jumps.

#![cfg(feature = "desktop")]

use catode32_core::{
    care_memory::{self, CareKind, TICK_SECS},
    context::{GameContext, StatId},
    led::Led,
};

fn ctx() -> GameContext {
    let mut ctx = GameContext::new(Led::new());
    ctx.affection = 50.0;
    ctx.fullness = 80.0;
    ctx.cleanliness = 80.0;
    ctx.sickness = 0.0;
    ctx
}

fn hours(ctx: &mut GameContext, h: f32) {
    let mut t = 0.0;
    while t < h * 3600.0 {
        care_memory::tick(ctx, TICK_SECS);
        t += TICK_SECS;
    }
}

const PETTING: &[(StatId, f32)] = &[(StatId::Affection, 5.0)];

#[test]
fn care_moves_slow_stats_gradually() {
    let mut c = ctx();
    c.apply_care(CareKind::Affection, PETTING);
    assert_eq!(c.affection, 50.0, "care shouldn't bump a slow stat at once");
    let mut cared = c;
    let mut alone = ctx();
    hours(&mut cared, 6.0);
    hours(&mut alone, 6.0);
    assert!(cared.affection > alone.affection);
}

#[test]
fn spaced_care_beats_spam() {
    let mut spam = ctx();
    spam.apply_care(CareKind::Affection, PETTING);
    spam.apply_care(CareKind::Affection, PETTING);
    hours(&mut spam, 6.0);

    let mut spaced = ctx();
    spaced.apply_care(CareKind::Affection, PETTING);
    hours(&mut spaced, 6.0);
    spaced.apply_care(CareKind::Affection, PETTING);

    let i = 0; // affection
    assert!(spaced.care.score(i) > spam.care.score(i));
}

#[test]
fn a_fresh_memory_matches_the_cat() {
    let mut c = ctx();
    c.affection = 80.0;
    care_memory::tick(&mut c, TICK_SECS);
    assert!((c.affection - 80.0).abs() < 1.0, "affection jumped to {}", c.affection);
}

#[test]
fn neglect_lets_slow_stats_sink() {
    let mut c = ctx();
    c.affection = 80.0;
    hours(&mut c, 72.0);
    assert!(c.affection < 70.0, "affection {}", c.affection);
}

#[test]
fn the_cats_own_behaviors_count_a_little() {
    let mut own = ctx();
    own.apply_stat_changes(&[(StatId::Fitness, 10.0)]);
    assert_eq!(own.fitness, 50.0);
    let mut player = ctx();
    player.apply_care(CareKind::Play, &[(StatId::Fitness, 10.0)]);
    let mut none = ctx();
    hours(&mut own, 6.0);
    hours(&mut player, 6.0);
    hours(&mut none, 6.0);
    assert!(own.fitness > none.fitness);
    assert!(player.fitness > own.fitness);
}

#[test]
fn traits_follow_the_care_memory_too() {
    let mut c = ctx();
    let before = c.curiosity;
    c.apply_stat_changes(&[(StatId::Curiosity, 10.0)]);
    assert_eq!(c.curiosity, before, "the cat's own change shouldn't bump a trait at once");
}

#[test]
fn playing_alone_again_soon_counts_less() {
    let fit = &[(StatId::Fitness, 1.0)];
    let mut spam = ctx();
    spam.apply_own(CareKind::OwnPlay, fit);
    spam.apply_own(CareKind::OwnPlay, fit);
    hours(&mut spam, 6.0);

    let mut spaced = ctx();
    spaced.apply_own(CareKind::OwnPlay, fit);
    hours(&mut spaced, 6.0);
    spaced.apply_own(CareKind::OwnPlay, fit);

    let i = care_memory::SLOW_STATS.iter().position(|s| s.stat == StatId::Fitness).unwrap();
    assert!(spaced.care.score(i) > spam.care.score(i));
}

#[test]
fn the_cats_own_life_only_gets_a_stat_so_far() {
    let mut c = ctx();
    for _ in 0..50 {
        c.apply_stat_changes(&[(StatId::Fitness, 10.0)]);
    }
    let i = care_memory::SLOW_STATS.iter().position(|s| s.stat == StatId::Fitness).unwrap();
    assert!(c.care.score(i) <= care_memory::OWN_MAX_SCORE + 0.6, "score {}", c.care.score(i));
}

#[test]
fn regular_care_lifts_the_everyday_level() {
    let mut cared = ctx();
    let mut alone = ctx();
    cared.comfort = 50.0;
    alone.comfort = 50.0;
    for _ in 0..3 {
        cared.apply_care(CareKind::Affection, PETTING);
        hours(&mut cared, 8.0);
        hours(&mut alone, 8.0);
    }
    assert!(cared.comfort > alone.comfort + 10.0, "cared {} alone {}", cared.comfort, alone.comfort);
}

#[test]
fn petting_cleans_far_less_than_a_groom() {
    use catode32_core::{
        behavior::{AffectionVariant, Behavior},
        behaviors::{AffectionBehavior, BeingGroomedBehavior},
        care_memory::CARE_LEVELS,
    };
    let level = CARE_LEVELS.iter().position(|l| l.stat == StatId::Cleanliness).unwrap();
    // What it cleans at once, and toward the everyday level.
    let cleaned = |b: &dyn Behavior| {
        let mut c = ctx();
        c.cleanliness = 50.0;
        // Starts the memory out, so only the care itself is measured.
        care_memory::tick(&mut c, TICK_SECS);
        let (was, score) = (c.cleanliness, c.care.level_score(level));
        b.apply_completion_bonus(&mut c, 1.0);
        (c.cleanliness - was, c.care.level_score(level) - score)
    };
    let groom = cleaned(&BeingGroomedBehavior::new());
    let pet = cleaned(&AffectionBehavior::new(AffectionVariant::Pets));
    let kiss = cleaned(&AffectionBehavior::new(AffectionVariant::Kiss));
    assert!(pet.0 > 0.0 && pet.0 < 0.1 * groom.0, "{pet:?} {groom:?}");
    assert!(pet.1 > 0.0 && pet.1 < 0.1 * groom.1, "{pet:?} {groom:?}");
    assert_eq!(kiss, (0.0, 0.0));
}
