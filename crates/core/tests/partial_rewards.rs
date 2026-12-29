//! A behavior cut short (by a player interaction or by leaving the scene)
//! pays out a share of its reward along `partial_reward_scale`.

#![cfg(feature = "desktop")]

use catode32_core::{
    behavior::{
        partial_reward_scale, Behavior, BehaviorId, BehaviorManager, NextBehavior, PlayVariant,
    },
    behaviors::PlayingBehavior,
    context::{GameContext, ToyVariant},
    entities::character::Character,
    led::Led,
    storage,
};
use embedded_graphics::prelude::Point;

const DT: f32 = 0.1;

fn setup() -> (GameContext, Character, BehaviorManager) {
    // Napping saves on settling in; keep the desktop save image untouched.
    storage::lock();
    let mut ctx = GameContext::new(Led::new());
    ctx.energy = 20.0;
    ctx.sickness = 0.0;
    let mut character = Character::new(Point::new(100, 60));
    let mut mgr = BehaviorManager::new();
    mgr.start(&mut ctx, &mut character);
    mgr.trigger(NextBehavior::Napping, &mut ctx, &mut character);
    assert_eq!(mgr.current_id(), BehaviorId::Napping);
    (ctx, character, mgr)
}

/// Tick until the nap is partway through its main phase.
fn nap_until_partway(ctx: &mut GameContext, character: &mut Character, mgr: &mut BehaviorManager) {
    nap_until(0.3, ctx, character, mgr);
}

fn nap_until(progress: f32, ctx: &mut GameContext, character: &mut Character, mgr: &mut BehaviorManager) {
    for _ in 0..10_000 {
        assert_eq!(mgr.current_id(), BehaviorId::Napping);
        if mgr.current_progress() > progress {
            return;
        }
        mgr.update(ctx, character, DT);
    }
    panic!("nap never got going");
}

#[test]
fn curve_trails_linear_and_hits_the_ends() {
    assert_eq!(partial_reward_scale(0.0), 0.0);
    assert!((partial_reward_scale(1.0) - 1.0).abs() < 1e-6);
    assert_eq!(partial_reward_scale(-1.0), 0.0);
    assert!((partial_reward_scale(2.0) - 1.0).abs() < 1e-6);
    let mut prev = 0.0;
    for i in 1..=100 {
        let p = i as f32 / 100.0;
        let f = partial_reward_scale(p);
        assert!(f > prev, "not increasing at {}", p);
        assert!(f <= p + 1e-6, "ahead of linear at {}", p);
        prev = f;
    }
}

#[test]
fn napping_restores_energy_while_asleep() {
    let (mut ctx, mut character, mut mgr) = setup();
    // Rest is credited a step at a time: far enough in for one, however
    // short a nap was rolled.
    nap_until(0.9, &mut ctx, &mut character, &mut mgr);
    assert!(ctx.energy > 20.0);
}

/// Energy comes minute by minute (above); the rest of a nap's reward
/// (healing a little sickness among it) is paid at the end, or a share of
/// it when cut short.
#[test]
fn interrupted_nap_pays_part_of_its_reward() {
    let (mut ctx, mut character, mut mgr) = setup();
    ctx.sickness = 1.0;
    nap_until_partway(&mut ctx, &mut character, &mut mgr);
    mgr.trigger(NextBehavior::Idle, &mut ctx, &mut character);
    assert!(ctx.sickness < 1.0);
    assert!(ctx.sickness > 0.0, "a partial nap shouldn't heal as much as a full one");
}

#[test]
fn interrupting_before_the_nap_starts_pays_nothing() {
    let (mut ctx, mut character, mut mgr) = setup();
    assert_eq!(mgr.current_progress(), 0.0);
    let before = ctx.energy;
    mgr.trigger(NextBehavior::Idle, &mut ctx, &mut character);
    assert_eq!(ctx.energy, before);
}

#[test]
fn leaving_the_scene_pays_once() {
    let (mut ctx, mut character, mut mgr) = setup();
    ctx.sickness = 1.0;
    nap_until_partway(&mut ctx, &mut character, &mut mgr);
    mgr.leave(&mut ctx);
    let after = ctx.sickness;
    assert!(after < 1.0);
    mgr.leave(&mut ctx);
    assert_eq!(ctx.sickness, after);
}

#[test]
fn interrupted_nap_keeps_medicine_pending() {
    let (mut ctx, mut character, mut mgr) = setup();
    ctx.sickness = 5.0;
    ctx.medicine_pending = true;
    nap_until_partway(&mut ctx, &mut character, &mut mgr);
    mgr.leave(&mut ctx);
    assert!(ctx.medicine_pending);
    assert!(ctx.sickness < 5.0);
}

fn ctx_with_ball(seed: u32) -> GameContext {
    storage::lock();
    let mut ctx = GameContext::new(Led::new());
    ctx.rng = seed.max(1);
    ctx.toys.clear();
    assert!(ctx.add_toy(ToyVariant::Ball));
    // No stat below its rejection threshold, so the cat never turns the toy down.
    ctx.energy = 60.0;
    ctx.playfulness = 60.0;
    ctx.fullness = 60.0;
    ctx.comfort = 60.0;
    ctx.focus = 60.0;
    ctx.curiosity = 60.0;
    ctx.affection = 60.0;
    ctx.sociability = 60.0;
    ctx.courage = 60.0;
    ctx
}

/// Player-started play with the yarn ball.
fn ball_play(seed: u32) -> (GameContext, Character, BehaviorManager) {
    let mut ctx = ctx_with_ball(seed);
    let mut character = Character::new(Point::new(100, 60));
    let mut mgr = BehaviorManager::new();
    mgr.start(&mut ctx, &mut character);
    mgr.trigger(
        NextBehavior::Playing(PlayVariant::Ball, false),
        &mut ctx,
        &mut character,
    );
    assert_eq!(mgr.current_id(), BehaviorId::Playing);
    (ctx, character, mgr)
}

fn ball_durability(ctx: &GameContext) -> u8 {
    ctx.toys[ctx.find_toy(ToyVariant::Ball).unwrap()].durability
}

#[test]
fn play_cut_short_before_any_progress_never_wears_the_toy() {
    for seed in 1..50 {
        let (mut ctx, mut character, mut mgr) = ball_play(seed);
        let before = ball_durability(&ctx);
        mgr.trigger(NextBehavior::Idle, &mut ctx, &mut character);
        assert_eq!(ball_durability(&ctx), before);
    }
}

#[test]
fn play_cut_short_partway_sometimes_wears_the_toy() {
    let (mut worn, mut kept) = (0, 0);
    for seed in 1..200 {
        let (mut ctx, mut character, mut mgr) = ball_play(seed * 7919);
        let before = ball_durability(&ctx);
        let mut steps = 0;
        while mgr.current_id() == BehaviorId::Playing
            && !(mgr.current_progress() > 0.0 && mgr.current_progress() < 1.0)
            && steps < 20_000
        {
            mgr.update(&mut ctx, &mut character, DT);
            steps += 1;
        }
        if mgr.current_id() != BehaviorId::Playing || mgr.current_progress() <= 0.0 {
            continue;
        }
        mgr.trigger(NextBehavior::Idle, &mut ctx, &mut character);
        if ball_durability(&ctx) < before {
            worn += 1;
        } else {
            kept += 1;
        }
    }
    assert!(worn > 0, "never wore");
    assert!(kept > 0, "always wore");
}

/// Wear from ending a fresh play session as if it had run to completion.
fn finished_session_wore(seed: u32, self_initiated: bool) -> bool {
    let mut ctx = ctx_with_ball(seed);
    let before = ball_durability(&ctx);
    let mut play = PlayingBehavior::new(PlayVariant::Ball, self_initiated);
    play.exit(&mut ctx, true);
    ball_durability(&ctx) < before
}

#[test]
fn finished_player_play_always_wears_the_toy() {
    for seed in 1..200 {
        assert!(finished_session_wore(seed * 7919, false), "seed {seed} kept the toy");
    }
}

#[test]
fn finished_solo_play_only_sometimes_wears_the_toy() {
    let worn = (1..200).filter(|&seed| finished_session_wore(seed * 7919, true)).count();
    assert!(worn > 0, "never wore");
    assert!(worn < 199, "always wore");
}
