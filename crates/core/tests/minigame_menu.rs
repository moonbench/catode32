//! Every minigame opens its options menu on Menu 2, and the menu's last
//! row, Exit, leaves for the home room the player came from. Kept in its
//! own test binary because desktop button state is a process-wide static.

#![cfg(feature = "desktop")]

use std::sync::{Mutex, MutexGuard};

use catode32_core::{
    context::GameContext,
    input::{set_desktop_button, Button, ButtonPin, Buttons},
    led::Led,
    scene::{SceneId, SceneManager},
    scenes::minigame,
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
fn pick_exit(manager: &mut SceneManager, ctx: &mut GameContext, game: SceneId) -> Option<SceneId> {
    assert_eq!(press(manager, ctx, Button::Menu2), None, "{game:?}: Menu 2 opens the menu in place");
    for _ in 0..12 {
        assert_eq!(press(manager, ctx, Button::Down), None, "{game:?}: moving in the menu");
    }
    press(manager, ctx, Button::A)
}

fn start(game: SceneId, came_from: SceneId) -> (GameContext, SceneManager) {
    // Some games save best scores on exit; keep the desktop save image untouched.
    storage::lock();
    let mut ctx = GameContext::new(Led::new());
    ctx.pet_seed = 7;
    ctx.last_main_scene = came_from;
    let manager = SceneManager::new(&mut ctx, game);
    (ctx, manager)
}

#[test]
fn exit_returns_to_the_room_the_player_came_from() {
    let _buttons = buttons();
    for &game in minigame::ALL {
        let (mut ctx, mut manager) = start(game, SceneId::Kitchen);
        assert_eq!(pick_exit(&mut manager, &mut ctx, game), Some(SceneId::Kitchen), "{game:?}");
    }
}

#[test]
fn exit_after_a_vacation_goes_to_the_living_room() {
    let _buttons = buttons();
    for &game in minigame::ALL {
        let (mut ctx, mut manager) = start(game, SceneId::VacationBeach);
        assert_eq!(pick_exit(&mut manager, &mut ctx, game), Some(SceneId::Inside), "{game:?}");
    }
}

/// Restarting an unfinished game from the menu doesn't count it as played,
/// so spamming the restart can't farm rewards. Each of these games pays
/// per round played, and its restart is the menu's first row.
#[test]
fn restarting_an_unfinished_game_pays_nothing() {
    let _buttons = buttons();
    for game in [SceneId::TicTacToe, SceneId::Reversi, SceneId::Purrimeter] {
        let (mut ctx, mut manager) = start(game, SceneId::Kitchen);
        let coins = ctx.coins;
        for _ in 0..5 {
            assert_eq!(press(&mut manager, &mut ctx, Button::Menu2), None, "{game:?}");
            assert_eq!(press(&mut manager, &mut ctx, Button::A), None, "{game:?}: restart");
        }
        let to = pick_exit(&mut manager, &mut ctx, game).expect("Exit leaves");
        manager.swap_to(&mut ctx, to);
        assert_eq!(ctx.coins, coins, "{game:?}: abandoned games paid out");
    }
}

#[test]
fn menu2_closes_the_menu_and_stays_in_the_game() {
    let _buttons = buttons();
    for &game in minigame::ALL {
        let (mut ctx, mut manager) = start(game, SceneId::Outside);
        assert_eq!(press(&mut manager, &mut ctx, Button::Menu2), None, "{game:?}: open");
        assert_eq!(press(&mut manager, &mut ctx, Button::Menu2), None, "{game:?}: close");
        assert_eq!(manager.current_id(), game);
        // Reopened, the menu starts at the top again and Exit still works.
        assert_eq!(pick_exit(&mut manager, &mut ctx, game), Some(SceneId::Outside), "{game:?}");
    }
}
