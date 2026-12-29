//! Conventions shared by every minigame's Menu 2 options menu.
//!
//! Every minigame opens an options menu on Menu 2, from any state, with the
//! game's restart/reset choices and an Exit row last. Exit leaves for the
//! room the player was in before they started playing games.
//!
//! Games with a saved best show it on their game over screen with
//! [`best_line`], and raise it with [`record_best`].

use core::fmt::Write as _;
use heapless::String;

use crate::{
    behaviors::common::is_home_room,
    context::GameContext,
    scene::SceneId,
    t,
    ui::menu::MenuItem,
};

/// Every minigame, in the order the big menu's Games list shows them.
pub const ALL: &[SceneId] = &[
    SceneId::Zoomies,
    SceneId::Platformer,
    SceneId::Snake,
    SceneId::Breakout,
    SceneId::PawPong,
    SceneId::PestControl,
    SceneId::Meowteor,
    SceneId::Herding,
    SceneId::LuckyLanding,
    SceneId::BalancingAct,
    SceneId::CatTree,
    SceneId::TreatToss,
    SceneId::MiniGolf,
    SceneId::Scratch,
    SceneId::TicTacToe,
    SceneId::Reversi,
    SceneId::HideSeek,
    SceneId::Purrimeter,
    SceneId::Memory,
    SceneId::Maze,
    SceneId::LightsOut,
    SceneId::Meowltiply,
    SceneId::Pipes,
    SceneId::SunnySpot,
    SceneId::BoxedIn,
    SceneId::LaserBounce,
    SceneId::Yarnball,
    SceneId::SleepingDogs,
    SceneId::Hanjie,
    SceneId::Sudokat,
    SceneId::Life,
];

/// A plain options row that fires `action`.
pub const fn item<A: Copy + 'static>(label: &'static str, action: A) -> MenuItem<A> {
    MenuItem { label, icon: None, submenu: None, action: Some(action), confirm: None, confirm_on_vacation: None }
}

/// The Exit row that ends every minigame's options menu.
pub const fn exit_item<A: Copy + 'static>(action: A) -> MenuItem<A> {
    item(t!("Exit"), action)
}

/// Raise a saved best to `score`. True when the score beat it ("NEW BEST!").
pub fn record_best(best: &mut u32, score: u32) -> bool {
    let beat = score > *best;
    if beat {
        *best = score;
    }
    beat
}

/// "NEW BEST!" when the run just set it, otherwise "Best: n".
pub fn best_line(best: u32, new_best: bool) -> String<24> {
    let mut text = String::new();
    if new_best {
        let _ = text.push_str(t!("NEW BEST!"));
    } else {
        let mut n: String<12> = String::new();
        let _ = write!(n, "{}", best);
        crate::i18n::substitute(&mut text, t!("Best: {n}"), &[("n", n.as_str())]);
    }
    text
}

/// Where Exit goes: the home room the player came from. Starting a game
/// from a vacation ends it, so a vacation (or anything else that isn't a
/// home room) sends the player to the living room rather than back on a
/// free trip.
pub fn exit_scene(ctx: &GameContext) -> SceneId {
    if is_home_room(ctx.last_main_scene) {
        ctx.last_main_scene
    } else {
        SceneId::Inside
    }
}

/// How a game, board or round ended, for the player.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum End {
    Won,
    Lost,
    Drew,
}

/// Log a fresh game, board or run.
pub fn log_new(game: SceneId) {
    log!(Game, "{:?}: new game", game);
}

/// Log a level, wave or round starting. `what` is the game's word for it.
pub fn log_level(game: SceneId, what: &str, n: u32) {
    log!(Game, "{:?}: {} {}", game, what, n);
}

/// Log how it ended, with the score and the best so far if it keeps them.
pub fn log_end(game: SceneId, end: End, score: Option<u32>, best: Option<u32>) {
    log!(
        Game, "{:?}: {}{}",
        game,
        match end {
            End::Won => "won",
            End::Lost => "lost",
            End::Drew => "a draw",
        },
        crate::log::Show(|f| {
            if let Some(s) = score {
                write!(f, ", score {}", s)?;
            }
            match best {
                Some(b) if score == Some(b) && b > 0 => write!(f, " (matches or beats the best)"),
                Some(b) => write!(f, ", best {}", b),
                None => Ok(()),
            }
        })
    );
}
