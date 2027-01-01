//! Conventions shared by every tool's Menu 2 options menu.
//!
//! Like the minigames, every tool opens an options menu on Menu 2, from
//! any state, with shortcuts for the tool's own actions (if it has any) and
//! an Exit row last. Exit leaves for the room the player was in before
//! they opened the tool. While the menu is open the tool carries on as it
//! does under the big menu (its `tick_background`).

use embedded_graphics::prelude::Point;

use crate::{render::Renderer, scene::SceneId, ui::menu::MenuItem};

pub use super::minigame::{exit_item, exit_scene};

/// The options menu of a tool whose only option is to leave.
pub const EXIT_ONLY: &[MenuItem<()>] = &[exit_item(())];

/// Every tool, in the order the big menu's Tools list shows them.
pub const ALL: &[SceneId] = &[
    SceneId::Calculator,
    SceneId::Converter,
    SceneId::Timer,
    SceneId::Pomodoro,
    #[cfg(rgb_led)]
    SceneId::Flashlight,
    SceneId::Dice,
    SceneId::Metronome,
    SceneId::Breathe,
    SceneId::LuckyNumbers,
    SceneId::EightBall,
    SceneId::Morse,
    #[cfg(feature = "ble")]
    SceneId::Remote,
    #[cfg(feature = "wifi")]
    SceneId::WifiScanner,
];

/// 4px-tall triangle pointing left (`dir` = -1) or right (`dir` = 1), tip at x.
pub fn draw_arrow(r: &mut Renderer, tip_x: i32, cy: i32, dir: i32) {
    for k in 0..4 {
        let x = tip_x - dir * k;
        r.draw_line(Point::new(x, cy - k), Point::new(x, cy + k));
    }
}
