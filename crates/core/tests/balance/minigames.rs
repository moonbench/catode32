//! Minigame catalog: a modeled session for each game, scored by the game's
//! own `rewards(...)` function.
//!
//! "Typical" counters are each formula's own reference session (the value
//! it normalizes by, i.e. a 1x reward) or what the scene's comments call a
//! decent run. Poor and Great scale those counters. Session lengths are a
//! rough guess at how long a player spends in one sitting.

use catode32_core::reward::Reward;
use catode32_core::scenes::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Perf {
    Poor,
    Typical,
    Great,
}

impl Perf {
    fn scale(self) -> f32 {
        match self {
            Perf::Poor => 0.3,
            Perf::Typical => 1.0,
            Perf::Great => 2.5,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Minigame {
    Zoomies,
    Snake,
    Breakout,
    Meowteor,
    PestControl,
    PawPong,
    Platformer,
    CatTree,
    Balancing,
    LuckyLanding,
    TreatToss,
    Herding,
    MiniGolf,
    Memory,
    Maze,
    Hanjie,
    LightsOut,
    Pipes,
    Meowltiply,
    Sudokat,
    SunnySpot,
    Yarnball,
    SleepingDogs,
    LaserBounce,
    BoxedIn,
    Life,
    TicTacToe,
    Reversi,
    Purrimeter,
    Scratch,
    HideSeek,
}

impl Minigame {
    pub const ALL: &'static [Minigame] = &[
        Minigame::Zoomies,
        Minigame::Snake,
        Minigame::Breakout,
        Minigame::Meowteor,
        Minigame::PestControl,
        Minigame::PawPong,
        Minigame::Platformer,
        Minigame::CatTree,
        Minigame::Balancing,
        Minigame::LuckyLanding,
        Minigame::TreatToss,
        Minigame::Herding,
        Minigame::MiniGolf,
        Minigame::Memory,
        Minigame::Maze,
        Minigame::Hanjie,
        Minigame::LightsOut,
        Minigame::Pipes,
        Minigame::Meowltiply,
        Minigame::Sudokat,
        Minigame::SunnySpot,
        Minigame::Yarnball,
        Minigame::SleepingDogs,
        Minigame::LaserBounce,
        Minigame::BoxedIn,
        Minigame::Life,
        Minigame::TicTacToe,
        Minigame::Reversi,
        Minigame::Purrimeter,
        Minigame::Scratch,
        Minigame::HideSeek,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Minigame::Zoomies => "zoomies",
            Minigame::Snake => "snake",
            Minigame::Breakout => "breakout",
            Minigame::Meowteor => "meowteor",
            Minigame::PestControl => "pestcontrol",
            Minigame::PawPong => "pawpong",
            Minigame::Platformer => "platformer",
            Minigame::CatTree => "cattree",
            Minigame::Balancing => "balancing",
            Minigame::LuckyLanding => "luckylanding",
            Minigame::TreatToss => "treattoss",
            Minigame::Herding => "herding",
            Minigame::MiniGolf => "minigolf",
            Minigame::Memory => "memory",
            Minigame::Maze => "maze",
            Minigame::Hanjie => "hanjie",
            Minigame::LightsOut => "lightsout",
            Minigame::Pipes => "pipes",
            Minigame::Meowltiply => "meowltiply",
            Minigame::Sudokat => "sudokat",
            Minigame::SunnySpot => "sunnyspot",
            Minigame::Yarnball => "yarnball",
            Minigame::SleepingDogs => "sleepingdogs",
            Minigame::LaserBounce => "laserbounce",
            Minigame::BoxedIn => "boxedin",
            Minigame::Life => "life",
            Minigame::TicTacToe => "tictactoe",
            Minigame::Reversi => "reversi",
            Minigame::Purrimeter => "purrimeter",
            Minigame::Scratch => "scratch",
            Minigame::HideSeek => "hideseek",
        }
    }

    pub fn source(self) -> &'static str {
        match self {
            Minigame::Zoomies => "minigame:zoomies",
            Minigame::Snake => "minigame:snake",
            Minigame::Breakout => "minigame:breakout",
            Minigame::Meowteor => "minigame:meowteor",
            Minigame::PestControl => "minigame:pestcontrol",
            Minigame::PawPong => "minigame:pawpong",
            Minigame::Platformer => "minigame:platformer",
            Minigame::CatTree => "minigame:cattree",
            Minigame::Balancing => "minigame:balancing",
            Minigame::LuckyLanding => "minigame:luckylanding",
            Minigame::TreatToss => "minigame:treattoss",
            Minigame::Herding => "minigame:herding",
            Minigame::MiniGolf => "minigame:minigolf",
            Minigame::Memory => "minigame:memory",
            Minigame::Maze => "minigame:maze",
            Minigame::Hanjie => "minigame:hanjie",
            Minigame::LightsOut => "minigame:lightsout",
            Minigame::Pipes => "minigame:pipes",
            Minigame::Meowltiply => "minigame:meowltiply",
            Minigame::Sudokat => "minigame:sudokat",
            Minigame::SunnySpot => "minigame:sunnyspot",
            Minigame::Yarnball => "minigame:yarnball",
            Minigame::SleepingDogs => "minigame:sleepingdogs",
            Minigame::LaserBounce => "minigame:laserbounce",
            Minigame::BoxedIn => "minigame:boxedin",
            Minigame::Life => "minigame:life",
            Minigame::TicTacToe => "minigame:tictactoe",
            Minigame::Reversi => "minigame:reversi",
            Minigame::Purrimeter => "minigame:purrimeter",
            Minigame::Scratch => "minigame:scratch",
            Minigame::HideSeek => "minigame:hideseek",
        }
    }

    /// The reward for one session at `perf`, and how many real minutes the
    /// session takes.
    pub fn session(self, perf: Perf) -> (Reward, f64) {
        let s = |n: f32| -> u32 { (n * perf.scale()).round().max(1.0) as u32 };
        let w = perf != Perf::Poor;
        match self {
            Minigame::Zoomies => (zoomies_scene::rewards(s(1000.0) as i32), 4.0),
            Minigame::Snake => (snake_scene::rewards(s(50.0) as i32), 4.0),
            Minigame::Breakout => (breakout_scene::rewards(s(90.0), s(10.0), w), 5.0),
            Minigame::Meowteor => (meowteor_scene::rewards(s(21.0), if w { 1 } else { 0 }), 4.0),
            Minigame::PestControl => (pestcontrol_scene::rewards(s(24.0), if w { 1 } else { 0 }), 4.0),
            Minigame::PawPong => (pawpong_scene::rewards(s(11.0), if w { 1 } else { 0 }, s(2.0)), 5.0),
            Minigame::Platformer => (platformer_scene::rewards(s(2.0), s(15.0), s(10.0) as i32), 8.0),
            Minigame::CatTree => (cattree_scene::rewards(s(150.0), s(3.0)), 4.0),
            Minigame::Balancing => (balancing_scene::rewards(s(40.0)), 4.0),
            Minigame::LuckyLanding => (luckylanding_scene::rewards(s(400.0) as i32), 4.0),
            Minigame::TreatToss => (treattoss_scene::rewards(s(5.0), s(100.0), s(3.0)), 5.0),
            Minigame::Herding => (herding_scene::rewards(s(6000.0) as i32, s(2.0) as i32), 5.0),
            Minigame::MiniGolf => (minigolf_scene::rewards(s(9.0), 0), 8.0),
            Minigame::Memory => (memory_scene::rewards(s(40.0)), 5.0),
            Minigame::Maze => (maze_scene::rewards(s(2.0), 0), 5.0),
            Minigame::Hanjie => (hanjie_scene::rewards(s(2.0)), 10.0),
            Minigame::LightsOut => (lightsout_scene::rewards(s(3.0)), 6.0),
            Minigame::Pipes => (pipes_scene::rewards(s(2.0)), 6.0),
            Minigame::Meowltiply => (meowltiply_scene::rewards(s(2000.0) as i32), 5.0),
            Minigame::Sudokat => (sudokat_scene::rewards(s(1.0)), 15.0),
            Minigame::SunnySpot => (sunnyspot_scene::rewards(s(2.0)), 8.0),
            Minigame::Yarnball => (yarnball_scene::rewards(s(2.0)), 8.0),
            Minigame::SleepingDogs => (sleepingdogs_scene::rewards(s(3.0), s(6.0) as i32), 6.0),
            Minigame::LaserBounce => (laserbounce_scene::rewards(s(3.0), s(6.0) as i32), 6.0),
            Minigame::BoxedIn => (boxedin_scene::rewards(s(3.0), s(6.0) as i32), 6.0),
            Minigame::Life => (life_scene::rewards(s(30.0), s(300.0)), 5.0),
            Minigame::TicTacToe => (tictactoe_scene::rewards(s(5.0)), 4.0),
            Minigame::Reversi => (reversi_scene::rewards(s(2.0)), 8.0),
            Minigame::Purrimeter => (purrimeter_scene::rewards(s(3.0)), 6.0),
            Minigame::Scratch => (scratch_scene::rewards(s(3.0), s(1.0)), 5.0),
            Minigame::HideSeek => (hideseek_scene::rewards(s(3.0)), 5.0),
        }
    }
}
