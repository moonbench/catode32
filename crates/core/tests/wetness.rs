//! Rain wets a cat that's out in it, and it dries indoors or when the
//! player dries it.

#![cfg(feature = "desktop")]

mod common;

use catode32_core::{
    context::GameContext,
    scene::{SceneId, SceneManager},
    storage,
    time_system::Weather,
    ui::location_menu::LocationAction,
};
use common::{buttons, fresh};

const DT: f32 = 0.1;

/// Run `secs` in the current room, raining throughout.
fn rain(manager: &mut SceneManager, ctx: &mut GameContext, secs: f32) {
    let mut b = buttons();
    for _ in 0..(secs / DT) as u32 {
        ctx.weather = Weather::Rain;
        manager.update(ctx, &mut b, DT);
    }
}

#[test]
fn rain_wets_the_cat_until_it_dries_off() {
    storage::lock();
    let mut ctx = fresh();
    ctx.pet_seed = 7;
    let mut manager = SceneManager::new(&mut ctx, SceneId::Kitchen);
    rain(&mut manager, &mut ctx, 60.0);
    assert!(!ctx.wetness.is_damp(), "no rain indoors");

    manager.swap_to(&mut ctx, SceneId::Outside);
    rain(&mut manager, &mut ctx, 150.0);
    assert!(ctx.wetness.is_soaked());

    manager.swap_to(&mut ctx, SceneId::Kitchen);
    rain(&mut manager, &mut ctx, 10.0);
    assert!(ctx.wetness.is_damp(), "still wet just after coming in");
    rain(&mut manager, &mut ctx, 120.0);
    assert!(!ctx.wetness.is_damp());

    ctx.wetness.set_level(1.0);
    manager.location_mut().unwrap().apply_menu_action(&mut ctx, LocationAction::DryOff);
    assert!(!ctx.wetness.is_damp());
}
