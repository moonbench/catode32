//! Conventions shared by every minigame's Menu 2 options menu.
//!
//! Every minigame opens an options menu on Menu 2, from any state, with the
//! game's restart/reset choices and an Exit row last. Exit leaves for the
//! room the player was in before they started playing games.
//!
//! Games with a saved best show it on their game over screen with
//! [`best_line`], and raise it with [`record_best`].

use core::fmt::Write as _;
use embedded_graphics::prelude::{Point, Size};
use heapless::String;

use crate::{
    assets::character::{Look, LookKind, PoseId},
    behaviors::common::is_home_room,
    board::DISPLAY_W,
    context::GameContext,
    rand,
    render::{text_width, Renderer},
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

/// The running score top left and the best so far top right, in small type.
pub fn draw_score(r: &mut Renderer, score: u32, best: u32) {
    let mut n: String<12> = String::new();
    let _ = write!(n, "{}", score);
    r.draw_text_small(n.as_str(), Point::new(2, 1));

    let best = best.max(score);
    if best > 0 {
        r.draw_text_small_right(&best_line(best, false), DISPLAY_W - 1, 1);
    }
}

/// A line of text across the middle of a running game, on a cleared
/// background so the game doesn't show through it.
pub fn draw_message(r: &mut Renderer, text: &str, y: i32) {
    let w = text_width(text);
    r.fill_rect_off(Point::new((DISPLAY_W - w) / 2 - 1, y - 1), Size::new(w as u32 + 2, 12));
    r.draw_text_centered(text, DISPLAY_W / 2, y);
}

/// A finished run's score, how it stands against the best, and how to go
/// again, for the result popup.
pub fn result_text(score: u32, best: u32, new_best: bool) -> String<64> {
    let mut n: String<12> = String::new();
    let _ = write!(n, "{}", score);
    let mut line: String<32> = String::new();
    crate::i18n::substitute(&mut line, t!("\n\nScore: {n}"), &[("n", n.as_str())]);
    let mut text = String::new();
    let _ = text.push_str(line.trim_start_matches('\n'));
    let _ = text.push('\n');
    let _ = text.push_str(&best_line(best, new_best));
    let _ = text.push('\n');
    let _ = text.push_str(t!("A: RETRY"));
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

/// Seconds the cat looks one way before its eyes wander.
const LOOK_MIN_SECS: f32 = 2.0;
const LOOK_MAX_SECS: f32 = 7.0;
/// Shortest it looks somewhere that takes another kind of eyes (`LookKind`).
const LOOK_NEW_KIND_SECS: f32 = 4.0;
/// How often it looks at the player while it's their go, and up at the
/// board, on their go and on its own. Otherwise it's just neutral.
const LOOK_AT_PLAYER: f32 = 0.2;
const LOOK_AT_BOARD: f32 = 0.35;
const LOOK_AT_BOARD_OWN_GO: f32 = 0.55;
/// How often it looks about the room, either go.
const LOOK_ABOUT: f32 = 0.2;

/// Where the cat beside a game is looking: its eyes wander between the
/// board, up in front of it, the player, the room, and nowhere much.
pub struct WanderingEyes {
    look: Option<Look>,
    left: f32,
}

impl WanderingEyes {
    pub const fn new() -> Self {
        Self { look: None, left: 0.0 }
    }

    /// `base`, a neutral pose, with its eyes where they are now.
    pub fn update(&mut self, rng: &mut u32, base: PoseId, players_go: bool, dt: f32) -> PoseId {
        self.left -= dt;
        // It gets on with its own go rather than watching the player.
        if self.left <= 0.0 || (!players_go && self.look == Some(Look::Player)) {
            let before = LookKind::of(self.look);
            let (player, board) =
                if players_go { (LOOK_AT_PLAYER, LOOK_AT_BOARD) } else { (0.0, LOOK_AT_BOARD_OWN_GO) };
            let roll = rand::rand_f32(rng);
            self.look = if roll < player {
                Some(Look::Player)
            } else if roll < player + board {
                Some(Look::UpAhead)
            } else if roll < player + board + LOOK_ABOUT {
                Some(if rand::rand_bool(rng, 0.5) { Look::Ahead } else { Look::Back })
            } else {
                None
            };
            let shortest =
                if LookKind::of(self.look) == before { LOOK_MIN_SECS } else { LOOK_NEW_KIND_SECS };
            self.left = rand::rand_range_f32(rng, shortest, LOOK_MAX_SECS);
        }
        self.look.and_then(|l| base.looking(l)).unwrap_or(base)
    }
}
