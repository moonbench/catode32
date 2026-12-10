//! Menu 1 is the global escape hatch: it opens the big menu from every
//! scene except the ones the player must not leave. Kept in its own test
//! binary because desktop button state is a process-wide static.

#![cfg(feature = "desktop")]

use catode32_core::{
    context::GameContext,
    input::{set_desktop_button, Button, ButtonPin, Buttons},
    led::Led,
    scene::{SceneId, SceneManager},
};

fn buttons() -> Buttons {
    Buttons::new([0, 1, 2, 3, 4, 5, 6, 7].map(ButtonPin::new))
}

/// Start `id`, press Menu 1 once, and report whether the menu opened.
fn menu1_opens_menu(id: SceneId) -> bool {
    let mut ctx = GameContext::new(Led::new());
    ctx.pet_seed = 99;
    let mut manager = SceneManager::new(&mut ctx, id);
    let mut b = buttons();
    set_desktop_button(Button::Menu1 as usize, true);
    let requested = manager.update(&mut ctx, &mut b, 1.0 / 12.0);
    set_desktop_button(Button::Menu1 as usize, false);
    assert_eq!(requested, None, "{id:?}: opening the menu never swaps scenes");
    manager.menu_open()
}

#[test]
fn menu1_opens_the_menu_everywhere_except_guarded_scenes() {
    for id in [
        SceneId::Stats,
        SceneId::PetInfo,
        SceneId::Store,
        SceneId::Vet,
        SceneId::Forecast,
        SceneId::Credits,
        #[cfg(debug_menu)]
        SceneId::PoseViewer,
        #[cfg(debug_menu)]
        SceneId::DebugBehaviors,
        SceneId::Inside,
        SceneId::Snake,
        SceneId::Calculator,
    ] {
        assert!(menu1_opens_menu(id), "{id:?} should open the menu on Menu 1");
    }
    for id in [SceneId::Adoption, SceneId::SaveRecovery] {
        assert!(!menu1_opens_menu(id), "{id:?} must not be escapable");
    }
}
