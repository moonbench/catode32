//! The cat finds its own way to the litterbox when it needs it, and only
//! emptying it resets it.

#![cfg(feature = "desktop")]

use catode32_core::{
    context::GameContext,
    input::{ButtonPin, Buttons},
    led::Led,
    litterbox::{self, FULL_USES},
    scene::{SceneId, SceneManager},
};

#[test]
fn a_cat_in_the_treehouse_goes_to_the_litterbox_with_the_screen_off() {
    let mut ctx = GameContext::new(Led::new());
    ctx.pet_seed = 99;
    ctx.day_number = 10;
    ctx.litterbox.due_at = 1;
    let mut manager = SceneManager::new(&mut ctx, SceneId::Treehouse);
    let mut b = Buttons::new([0, 1, 2, 3, 4, 5, 6, 7].map(ButtonPin::new));

    let dt = 0.5;
    let mut t = 0.0;
    while ctx.litterbox.uses == 0 && t < 2.0 * 60.0 * 60.0 {
        manager.sleep_update(&mut ctx, &mut b, dt);
        t += dt;
    }

    assert_eq!(ctx.litterbox.uses, 1, "never used it");
    assert_eq!(manager.current_id(), SceneId::Bathroom);
    let wait = ctx.litterbox.due_at - (ctx.day_number * 24 + ctx.time_hours as u32);
    assert!((23..=48).contains(&wait), "next in {wait} h");
}

#[test]
fn it_fills_up_until_emptied() {
    let mut ctx = GameContext::new(Led::new());
    for _ in 0..FULL_USES + 3 {
        litterbox::record_use(&mut ctx);
    }
    assert_eq!(ctx.litterbox.uses, FULL_USES);
    assert!(ctx.litterbox.smelly() && ctx.litterbox.full());
    let due = ctx.litterbox.due_at;
    ctx.litterbox.empty();
    assert_eq!((ctx.litterbox.uses, ctx.litterbox.due_at), (0, due));
    assert!(!ctx.litterbox.smelly());
}

#[test]
fn a_sleepy_cat_leaves_the_bathroom_to_sleep() {
    use catode32_core::behavior::{BehaviorId, NextBehavior};
    let mut ctx = GameContext::new(Led::new());
    ctx.pet_seed = 99;
    ctx.energy = 5.0;
    let mut manager = SceneManager::new(&mut ctx, SceneId::Bathroom);
    let mut b = Buttons::new([0, 1, 2, 3, 4, 5, 6, 7].map(ButtonPin::new));
    let room = manager.location_mut().unwrap();
    room.behaviors.trigger(NextBehavior::Napping, &mut ctx, &mut room.character);

    let mut t = 0.0;
    while manager.current_id() == SceneId::Bathroom && t < 5.0 * 60.0 {
        let id = manager.location_mut().unwrap().current_behavior_id();
        assert!(!matches!(id, BehaviorId::Sleeping | BehaviorId::Napping));
        manager.sleep_update(&mut ctx, &mut b, 0.5);
        t += 0.5;
    }
    assert_eq!(manager.current_id(), SceneId::Bedroom);
}
