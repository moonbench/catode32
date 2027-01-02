//! Menu 1 is the global escape hatch: it opens the big menu from every
//! scene except the ones the player must not leave.

#![cfg(feature = "desktop")]

mod common;

use catode32_core::{
    input::Button,
    scene::{SceneId, SceneManager},
};
use common::{fresh, press};

/// Start `id`, press Menu 1 once, and report whether the menu opened.
fn menu1_opens_menu(id: SceneId) -> bool {
    let mut ctx = fresh();
    ctx.pet_seed = 99;
    let mut manager = SceneManager::new(&mut ctx, id);
    let requested = press(&mut manager, &mut ctx, Button::Menu1);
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
