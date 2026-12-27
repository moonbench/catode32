//! While the screen is off the pet keeps living: its own moves between home
//! rooms go through, so a cat caught outside in a storm can still get inside,
//! and a screen that isn't a room gives way to the cat's room in time.

#![cfg(feature = "desktop")]

use catode32_core::{
    context::GameContext,
    input::{Buttons, ButtonPin},
    led::Led,
    scene::{SceneId, SceneManager, DARK_EXIT_SECS},
    scenes::minigame,
    storage,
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

#[test]
fn a_screen_left_dark_goes_back_to_the_cats_room() {
    // Some games save best scores on exit; keep the desktop save image untouched.
    storage::lock();
    let dt = 0.5;
    let steps = (DARK_EXIT_SECS / dt) as u32;
    let mut b = buttons();
    let screens = minigame::ALL.iter().copied().chain([SceneId::Stats, SceneId::Store]);
    for screen in screens {
        let mut ctx = GameContext::new(Led::new());
        ctx.pet_seed = 7;
        ctx.last_main_scene = SceneId::Kitchen;
        let mut manager = SceneManager::new(&mut ctx, screen);
        // Waking in between starts the wait over.
        for _ in 0..2 {
            manager.update(&mut ctx, &mut b, 1.0 / 12.0);
            for _ in 0..steps - 1 {
                manager.sleep_update(&mut ctx, &mut b, dt);
            }
            assert_eq!(manager.current_id(), screen, "left too early");
        }
        manager.sleep_update(&mut ctx, &mut b, dt);
        assert_eq!(manager.current_id(), SceneId::Kitchen, "{screen:?}");
    }

    // There's no cat to go back to before one is adopted.
    let mut ctx = GameContext::new(Led::new());
    let mut manager = SceneManager::new(&mut ctx, SceneId::Adoption);
    for _ in 0..steps * 2 {
        manager.sleep_update(&mut ctx, &mut b, dt);
    }
    assert_eq!(manager.current_id(), SceneId::Adoption);
}
