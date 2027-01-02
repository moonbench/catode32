//! Every minigame and tool opens its options menu on Menu 2, and the menu's
//! last row, Exit, leaves for the home room the player came from.

#![cfg(feature = "desktop")]

mod common;

use catode32_core::{
    context::GameContext,
    input::Button,
    scene::{SceneId, SceneManager},
    scenes::{minigame, tool},
    storage,
};
use common::{fresh, own_buttons, press};

fn all() -> impl Iterator<Item = SceneId> {
    minigame::ALL.iter().chain(tool::ALL).copied()
}

/// Open the options menu, move to its last row and pick it.
fn pick_exit(manager: &mut SceneManager, ctx: &mut GameContext, scene: SceneId) -> Option<SceneId> {
    assert_eq!(press(manager, ctx, Button::Menu2), None, "{scene:?}: Menu 2 opens the menu in place");
    for _ in 0..12 {
        assert_eq!(press(manager, ctx, Button::Down), None, "{scene:?}: moving in the menu");
    }
    press(manager, ctx, Button::A)
}

fn start(scene: SceneId, came_from: SceneId) -> (GameContext, SceneManager) {
    // Some of them save on exit (best scores, settings); keep the desktop save image untouched.
    storage::lock();
    let mut ctx = fresh();
    ctx.pet_seed = 7;
    ctx.last_main_scene = came_from;
    let manager = SceneManager::new(&mut ctx, scene);
    (ctx, manager)
}

#[test]
fn exit_returns_to_the_room_the_player_came_from() {
    let _buttons = own_buttons();
    for scene in all() {
        let (mut ctx, mut manager) = start(scene, SceneId::Kitchen);
        assert_eq!(pick_exit(&mut manager, &mut ctx, scene), Some(SceneId::Kitchen), "{scene:?}");
    }
}

#[test]
fn exit_after_a_vacation_goes_to_the_living_room() {
    let _buttons = own_buttons();
    for scene in all() {
        let (mut ctx, mut manager) = start(scene, SceneId::VacationBeach);
        assert_eq!(pick_exit(&mut manager, &mut ctx, scene), Some(SceneId::Inside), "{scene:?}");
    }
}

/// Restarting an unfinished game from the menu doesn't count it as played,
/// so spamming the restart can't farm rewards. Each of these games pays
/// per round played, and its restart is the menu's first row.
#[test]
fn restarting_an_unfinished_game_pays_nothing() {
    let _buttons = own_buttons();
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
fn menu2_closes_the_menu_and_stays_in_the_scene() {
    let _buttons = own_buttons();
    for scene in all() {
        let (mut ctx, mut manager) = start(scene, SceneId::Outside);
        assert_eq!(press(&mut manager, &mut ctx, Button::Menu2), None, "{scene:?}: open");
        assert_eq!(press(&mut manager, &mut ctx, Button::Menu2), None, "{scene:?}: close");
        assert_eq!(manager.current_id(), scene);
        // Reopened, the menu starts at the top again and Exit still works.
        assert_eq!(pick_exit(&mut manager, &mut ctx, scene), Some(SceneId::Outside), "{scene:?}");
    }
}
