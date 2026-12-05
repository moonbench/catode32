//! Every tool opens its options menu on Menu 2, and the menu's last row,
//! Exit, leaves for the home room the player came from. Kept in its own
//! test binary because desktop button state is a process-wide static.

#![cfg(feature = "desktop")]

use std::sync::{Mutex, MutexGuard};

use catode32_core::{
    context::GameContext,
    input::{set_desktop_button, Button, ButtonPin, Buttons},
    led::Led,
    scene::{SceneId, SceneManager},
    scenes::tool,
    storage,
};

static BUTTONS: Mutex<()> = Mutex::new(());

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

/// Open the options menu, move to its last row and pick it.
fn pick_exit(manager: &mut SceneManager, ctx: &mut GameContext, tool: SceneId) -> Option<SceneId> {
    assert_eq!(press(manager, ctx, Button::Menu2), None, "{tool:?}: Menu 2 opens the menu in place");
    for _ in 0..12 {
        assert_eq!(press(manager, ctx, Button::Down), None, "{tool:?}: moving in the menu");
    }
    press(manager, ctx, Button::A)
}

fn start(tool: SceneId, came_from: SceneId) -> (GameContext, SceneManager) {
    // Tools save their settings on exit; keep the desktop save image untouched.
    storage::lock();
    let mut ctx = GameContext::new(Led::new());
    ctx.pet_seed = 7;
    ctx.last_main_scene = came_from;
    let manager = SceneManager::new(&mut ctx, tool);
    (ctx, manager)
}

#[test]
fn exit_returns_to_the_room_the_player_came_from() {
    let _buttons = buttons();
    for &tool in tool::ALL {
        let (mut ctx, mut manager) = start(tool, SceneId::Kitchen);
        assert_eq!(pick_exit(&mut manager, &mut ctx, tool), Some(SceneId::Kitchen), "{tool:?}");
    }
}

#[test]
fn exit_after_a_vacation_goes_to_the_living_room() {
    let _buttons = buttons();
    for &tool in tool::ALL {
        let (mut ctx, mut manager) = start(tool, SceneId::VacationBeach);
        assert_eq!(pick_exit(&mut manager, &mut ctx, tool), Some(SceneId::Inside), "{tool:?}");
    }
}

#[test]
fn menu2_closes_the_menu_and_stays_in_the_tool() {
    let _buttons = buttons();
    for &tool in tool::ALL {
        let (mut ctx, mut manager) = start(tool, SceneId::Outside);
        assert_eq!(press(&mut manager, &mut ctx, Button::Menu2), None, "{tool:?}: open");
        assert_eq!(press(&mut manager, &mut ctx, Button::Menu2), None, "{tool:?}: close");
        assert_eq!(manager.current_id(), tool);
        // Reopened, Exit is still the last row and still works.
        assert_eq!(pick_exit(&mut manager, &mut ctx, tool), Some(SceneId::Outside), "{tool:?}");
    }
}
