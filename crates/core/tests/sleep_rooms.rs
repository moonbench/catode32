//! While the screen is off the pet keeps living: its own moves between home
//! rooms go through, so a cat caught outside in a storm can still get inside.

#![cfg(feature = "desktop")]

use catode32_core::{
    context::GameContext,
    input::{Buttons, ButtonPin},
    led::Led,
    scene::{SceneId, SceneManager},
    time_system::Weather,
};

fn buttons() -> Buttons {
    Buttons::new([0, 1, 2, 3, 4, 5, 6, 7].map(ButtonPin::new))
}

#[test]
fn sleeping_device_lets_the_cat_shelter_from_a_storm() {
    let mut ctx = GameContext::new(Led::new());
    ctx.pet_seed = 99;
    let mut manager = SceneManager::new(&mut ctx, SceneId::Outside);
    let mut b = buttons();

    // Sick enough that every finished behavior heads for shelter.
    ctx.weather = Weather::Storm;
    ctx.sickness = 2.0;

    // Screen-off ticks, as `SleepManager` runs them.
    let dt = 0.5;
    let mut t = 0.0;
    while manager.current_id() == SceneId::Outside && t < 60.0 * 60.0 {
        manager.sleep_update(&mut ctx, &mut b, dt);
        t += dt;
    }

    assert_eq!(manager.current_id(), SceneId::Inside, "cat never got inside");
    assert_eq!(ctx.last_main_scene, SceneId::Inside);
}
