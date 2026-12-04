//! Conventions shared by every minigame's Menu 2 options menu.
//!
//! Every minigame opens an options menu on Menu 2, from any state, with the
//! game's restart/reset choices and an Exit row last. Exit leaves for the
//! room the player was in before they started playing games.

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
