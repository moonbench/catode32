//! While the screen is off the device steps the sim in 500 ms steps. A
//! walker moving more than a pixel per step must still arrive: the climb
//! walk used to overshoot its goal back and forth forever, leaving the cat
//! stuck "climbing" (earning and costing nothing) until the device woke.
//!
//! The weather is pinned clear. Outdoors in rain the cat heads for shelter
//! over and over (the screen-off sim drops the room change), which is a
//! separate, known issue this test isn't about.

#![cfg(feature = "desktop")]

use catode32_core::{
    context::GameContext,
    input::{ButtonPin, Buttons},
    led::Led,
    scene::{SceneId, SceneManager},
    sleep_manager::SLEEP_STEP_MS,
    time_system::{TimeSystem, Weather},
};

#[test]
fn screen_off_stepping_never_gets_stuck_in_one_behavior() {
    catode32_core::sim_hooks::set_log_quiet(true);
    for seed in [1u64, 0xC0FFEE, 0xDEAD_BEEF_1234] {
        let mut ctx = GameContext::new(Led::new());
        ctx.reseed(seed);
        ctx.rng = seed as u32 | 1;
        let mut buttons = Buttons::new([0, 1, 2, 3, 4, 5, 6, 7].map(ButtonPin::new));
        let mut time = TimeSystem::new();
        for room in [SceneId::Inside, SceneId::Bedroom, SceneId::Kitchen, SceneId::Outside] {
            let mut scenes = SceneManager::new(&mut ctx, room);
            let dt = SLEEP_STEP_MS as f32 / 1000.0;
            let mut current: Option<&'static str> = None;
            let mut run = 0.0f32;
            let mut longest = (0.0f32, "");
            for _ in 0..(4 * 3600 * 2) {
                time.advance(&mut ctx, dt);
                ctx.weather = Weather::Clear;
                scenes.sleep_update(&mut ctx, &mut buttons, dt);
                let name = ctx.current_behavior_name;
                if name == current {
                    run += dt;
                } else {
                    current = name;
                    run = 0.0;
                }
                if run > longest.0 {
                    longest = (run, name.unwrap_or("none"));
                }
            }
            assert!(
                longest.0 < 3600.0,
                "seed {seed:#x} in {room:?}: stuck in '{}' for {:.0} s",
                longest.1,
                longest.0
            );
        }
    }
}
