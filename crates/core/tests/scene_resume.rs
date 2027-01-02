//! Stepping out of a room to a non-room scene (stats, store, a game) and
//! coming straight back leaves the cat as it was. Anything else (another
//! room, too long away) ends the behavior as leaving always has.

#![cfg(feature = "desktop")]

mod common;

use catode32_core::{
    behavior::{BehaviorId, NextBehavior},
    context::GameContext,
    input::Buttons,
    location_scene::SUSPEND_MAX_AWAY_SECS,
    scene::{SceneId, SceneManager},
    storage,
    time_system::Weather,
};
use common::{buttons, fresh};

const DT: f32 = 0.1;

fn setup(room: SceneId) -> (GameContext, SceneManager, Buttons) {
    // Napping saves on settling in; keep the desktop save image untouched.
    storage::lock();
    let mut ctx = fresh();
    ctx.pet_seed = 7;
    ctx.energy = 20.0;
    ctx.sickness = 1.0;
    let manager = SceneManager::new(&mut ctx, room);
    (ctx, manager, buttons())
}

fn trigger(manager: &mut SceneManager, ctx: &mut GameContext, next: NextBehavior) {
    let room = manager.location_mut().unwrap();
    room.behaviors.trigger(next, ctx, &mut room.character);
}

fn behavior(manager: &mut SceneManager) -> (BehaviorId, f32) {
    let room = manager.location_mut().unwrap();
    (room.behaviors.current_id(), room.behaviors.current_progress())
}

/// Start a nap in the current room and tick until it's partway through.
fn nap_partway(manager: &mut SceneManager, ctx: &mut GameContext, b: &mut Buttons) {
    trigger(manager, ctx, NextBehavior::Napping);
    for _ in 0..10_000 {
        let (id, progress) = behavior(manager);
        assert_eq!(id, BehaviorId::Napping);
        if progress > 0.3 {
            return;
        }
        manager.update(ctx, b, DT);
    }
    panic!("nap never got going");
}

#[test]
fn a_quick_look_at_stats_leaves_the_cat_napping_where_it_was() {
    let (mut ctx, mut manager, mut b) = setup(SceneId::Kitchen);
    nap_partway(&mut manager, &mut ctx, &mut b);
    let before = behavior(&mut manager);
    let room = manager.location_mut().unwrap();
    let (pos, mirror) = (room.character.pos, room.character.mirror_h);
    let sickness = ctx.sickness;

    manager.swap_to(&mut ctx, SceneId::Stats);
    assert_eq!(ctx.sickness, sickness, "stepping out shouldn't pay the nap out");
    manager.update(&mut ctx, &mut b, DT);
    manager.swap_to(&mut ctx, SceneId::Kitchen);

    assert!(!manager.suspended().active());
    assert_eq!(behavior(&mut manager), before);
    let room = manager.location_mut().unwrap();
    assert_eq!(room.character.pos, pos);
    assert_eq!(room.character.mirror_h, mirror);
}

#[test]
fn hopping_between_non_room_scenes_keeps_the_stash() {
    let (mut ctx, mut manager, mut b) = setup(SceneId::Kitchen);
    nap_partway(&mut manager, &mut ctx, &mut b);
    let before = behavior(&mut manager);

    manager.swap_to(&mut ctx, SceneId::Stats);
    manager.swap_to(&mut ctx, SceneId::PetInfo);
    manager.swap_to(&mut ctx, SceneId::Kitchen);

    assert_eq!(behavior(&mut manager), before);
}

#[test]
fn a_cat_on_the_couch_is_still_on_it() {
    let (mut ctx, mut manager, mut b) = setup(SceneId::Inside);
    trigger(&mut manager, &mut ctx, NextBehavior::Climbing(true));
    for _ in 0..1_000 {
        if ctx.perch.is_some() && behavior(&mut manager).0 != BehaviorId::Climbing {
            break;
        }
        // It may choose to hop straight back down.
        if ctx.perch.is_none() && behavior(&mut manager).0 != BehaviorId::Climbing {
            trigger(&mut manager, &mut ctx, NextBehavior::Climbing(true));
        }
        manager.update(&mut ctx, &mut b, DT);
    }
    assert!(ctx.perch.is_some(), "never got onto the couch");
    let before = behavior(&mut manager);
    let pos = manager.location_mut().unwrap().character.pos;

    manager.swap_to(&mut ctx, SceneId::Stats);
    manager.swap_to(&mut ctx, SceneId::Inside);

    assert!(ctx.perch.is_some());
    assert_eq!(behavior(&mut manager), before);
    assert_eq!(manager.location_mut().unwrap().character.pos, pos);
}

#[test]
fn coming_back_to_another_room_ends_the_nap_with_its_partial_reward() {
    let (mut ctx, mut manager, mut b) = setup(SceneId::Kitchen);
    nap_partway(&mut manager, &mut ctx, &mut b);
    let sickness = ctx.sickness;

    manager.swap_to(&mut ctx, SceneId::Stats);
    manager.swap_to(&mut ctx, SceneId::Inside);

    assert!(!manager.suspended().active());
    assert!(ctx.sickness < sickness, "the cut-short nap should pay its share");
    assert_ne!(behavior(&mut manager).0, BehaviorId::Napping);
}

#[test]
fn too_long_away_starts_the_room_fresh() {
    let (mut ctx, mut manager, mut b) = setup(SceneId::Kitchen);
    nap_partway(&mut manager, &mut ctx, &mut b);
    let sickness = ctx.sickness;

    manager.swap_to(&mut ctx, SceneId::Stats);
    let mut away = 0.0;
    while away <= SUSPEND_MAX_AWAY_SECS {
        manager.update(&mut ctx, &mut b, 1.0);
        away += 1.0;
    }
    manager.swap_to(&mut ctx, SceneId::Kitchen);

    assert!(!manager.suspended().active());
    assert!(ctx.sickness < sickness, "the cut-short nap should pay its share");
    assert_ne!(behavior(&mut manager).0, BehaviorId::Napping);
}

#[test]
fn room_to_room_moves_end_the_behavior_as_before() {
    let (mut ctx, mut manager, mut b) = setup(SceneId::Kitchen);
    nap_partway(&mut manager, &mut ctx, &mut b);
    let sickness = ctx.sickness;

    manager.swap_to(&mut ctx, SceneId::Inside);
    assert!(!manager.suspended().active());
    assert!(ctx.sickness < sickness);
    manager.swap_to(&mut ctx, SceneId::Kitchen);
    assert_ne!(behavior(&mut manager).0, BehaviorId::Napping);
}

#[test]
fn every_room_is_a_location_scene() {
    let mut ctx = fresh();
    for room in [
        SceneId::Inside,
        SceneId::Outside,
        SceneId::Bedroom,
        SceneId::Kitchen,
        SceneId::Treehouse,
        SceneId::Garage,
        SceneId::Bathroom,
        SceneId::Study,
        SceneId::VacationPark,
        SceneId::VacationForest,
        SceneId::VacationAquarium,
        SceneId::VacationBeach,
    ] {
        assert!(room.is_room(), "{:?}", room);
        let mut manager = SceneManager::new(&mut ctx, room);
        assert!(manager.location_mut().is_some(), "{:?}", room);
    }
    for screen in [SceneId::Stats, SceneId::Store, SceneId::PetInfo, SceneId::Snake] {
        assert!(!screen.is_room(), "{:?}", screen);
    }
}

#[test]
fn a_balloon_is_still_there_from_the_next_room() {
    let (mut ctx, mut manager, mut b) = setup(SceneId::Inside);
    manager.location_mut().unwrap().sky.spawn_sky_event_from_packet(0, true, 10, 4.0);
    for _ in 0..100 {
        manager.update(&mut ctx, &mut b, DT);
    }
    let balloon = |m: &mut SceneManager| m.location_mut().unwrap().sky.sky_event_x();
    let seen = balloon(&mut manager).unwrap();

    manager.swap_to(&mut ctx, SceneId::Outside);
    assert_eq!(balloon(&mut manager), Some(seen));

    // It keeps going while the player looks at something else.
    manager.swap_to(&mut ctx, SceneId::Stats);
    for _ in 0..50 {
        manager.update(&mut ctx, &mut b, DT);
    }
    manager.swap_to(&mut ctx, SceneId::Inside);
    let later = balloon(&mut manager).unwrap();
    assert!((later - seen - 20.0).abs() < 0.1, "{seen} -> {later}");

    // Another place has another sky.
    manager.swap_to(&mut ctx, SceneId::VacationBeach);
    assert_eq!(balloon(&mut manager), None);
}

#[test]
fn rain_keeps_building_up_in_the_next_room() {
    let (mut ctx, mut manager, mut b) = setup(SceneId::Outside);
    ctx.weather = Weather::Overcast;
    manager.update(&mut ctx, &mut b, DT);
    ctx.weather = Weather::Rain;
    for _ in 0..100 {
        manager.update(&mut ctx, &mut b, DT);
    }
    let rain = |m: &mut SceneManager| m.location_mut().unwrap().sky.rain_heaviness();
    let outside = rain(&mut manager);
    assert!(outside > 0.0 && outside < 0.5, "{outside}");

    manager.swap_to(&mut ctx, SceneId::Inside);
    assert_eq!(rain(&mut manager), outside);
}
