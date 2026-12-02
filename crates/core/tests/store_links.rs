//! Store links can open the store on a given section, and Back from that
//! section goes to the store's top menu before leaving. Kept in its own test
//! binary because desktop button state is a process-wide static, and the
//! tests here take `BUTTONS` so they don't press each other's buttons.

#![cfg(feature = "desktop")]

use std::sync::{Mutex, MutexGuard};

use catode32_core::{
    context::GameContext,
    input::{set_desktop_button, Button, ButtonPin, Buttons},
    led::Led,
    scene::{SceneId, SceneManager},
    scenes::store_scene::StoreSection,
};

static BUTTONS: Mutex<()> = Mutex::new(());

/// Hold the desktop buttons for a whole test.
fn buttons() -> MutexGuard<'static, ()> {
    BUTTONS.lock().unwrap_or_else(|e| e.into_inner())
}

/// Press and release `button` for one frame. A fresh `Buttons` each time
/// keeps the debounce timer from swallowing back-to-back presses.
fn press(manager: &mut SceneManager, ctx: &mut GameContext, button: Button) -> Option<SceneId> {
    let mut b = Buttons::new([0, 1, 2, 3, 4, 5, 6, 7].map(ButtonPin::new));
    set_desktop_button(button as usize, true);
    let requested = manager.update(ctx, &mut b, 1.0 / 12.0);
    set_desktop_button(button as usize, false);
    requested
}

#[test]
fn section_link_opens_section_and_back_goes_to_store_top_first() {
    let _buttons = buttons();
    let mut ctx = GameContext::new(Led::new());
    ctx.pet_seed = 99;
    ctx.last_main_scene = SceneId::Kitchen;
    ctx.store_section = Some(StoreSection::Trips);

    let mut manager = SceneManager::new(&mut ctx, SceneId::Store);
    assert_eq!(ctx.store_section, None, "the store consumes the request on entry");

    assert_eq!(press(&mut manager, &mut ctx, Button::B), None, "first Back stays in the store");
    assert_eq!(
        press(&mut manager, &mut ctx, Button::B),
        Some(SceneId::Kitchen),
        "second Back leaves the store",
    );
}

#[test]
fn plain_store_entry_leaves_on_first_back() {
    let _buttons = buttons();
    let mut ctx = GameContext::new(Led::new());
    ctx.pet_seed = 99;
    ctx.last_main_scene = SceneId::Kitchen;

    let mut manager = SceneManager::new(&mut ctx, SceneId::Store);
    assert_eq!(press(&mut manager, &mut ctx, Button::B), Some(SceneId::Kitchen));
}
