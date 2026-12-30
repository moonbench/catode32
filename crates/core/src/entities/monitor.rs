//! The study's computer screen: off, lit and idle, or with lines of "text"
//! (broken black lines) coming in in fits and starts and scrolling up.

use embedded_graphics::prelude::{Point, Size};

use crate::{
    assets::study::{MONITOR_SCREEN_H, MONITOR_SCREEN_W},
    context::GameContext,
    rand::{child_seed, rand_bool, rand_range_f32, rand_range_u32},
    render::Renderer,
    visit_world::world_seed,
};

/// Lines of text on the screen, every other row, a column in from each side.
const LINES: usize = 5;
const COLS: u8 = MONITOR_SCREEN_W as u8 - 2;

/// Seconds between bits of a line, now and then a longer think, and the
/// pause before a new line.
const BIT_SECS: (f32, f32) = (0.08, 0.3);
const THINK_SECS: (f32, f32) = (0.6, 2.5);
const THINK_CHANCE: f32 = 0.12;
const NEW_LINE_SECS: (f32, f32) = (0.15, 0.9);
/// Most columns that come in at once.
const BIT_COLS: u32 = 4;
const BLANK_LINE_CHANCE: f32 = 0.15;

/// Percent of the time it's off, and lit but idle. The rest it's busy.
const OFF_PERCENT: u32 = 40;
const IDLE_PERCENT: u32 = 20;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Mode {
    Off,
    Idle,
    Busy,
}

/// What the screen is doing, settled for each half hour of the day where
/// we are. Goes only by what a playdate's host shares (its pet seed, moon
/// and clock), so its guest sees the same.
pub fn mode_now(ctx: &GameContext) -> Mode {
    let half_hours = ctx.time_hours as u32 * 2 + ctx.time_minutes as u32 / 30;
    let day = ctx.moon_phase as u32 * 8 + ctx.moon_day();
    let seed = world_seed(ctx);
    let mut rng = (seed ^ (seed >> 32)) as u32 ^ (day * 48 + half_hours + 1).wrapping_mul(0x9E37_79B9);
    let roll = child_seed(&mut rng) % 100;
    if roll < OFF_PERCENT {
        Mode::Off
    } else if roll < OFF_PERCENT + IDLE_PERCENT {
        Mode::Idle
    } else {
        Mode::Busy
    }
}

pub struct MonitorScreen {
    mode: Mode,
    rng: u32,
    /// Each line's columns, bit 0 leftmost, oldest line first.
    lines: [u32; LINES],
    /// Columns of the last line that have come in.
    shown: u8,
    wait: f32,
}

impl MonitorScreen {
    pub const fn new() -> Self {
        Self { mode: Mode::Off, rng: 1, lines: [0; LINES], shown: 0, wait: 0.0 }
    }

    /// Start with whatever it's doing now, with a screenful of text already
    /// there if it's busy.
    pub fn start(&mut self, ctx: &GameContext) {
        // From a copy of the game's dice, so the screen doesn't shift them.
        let mut peek = ctx.rng;
        self.rng = child_seed(&mut peek);
        self.mode = mode_now(ctx);
        self.lines = [0; LINES];
        if self.mode == Mode::Busy {
            for _ in 0..LINES {
                self.new_line();
            }
        }
    }

    pub fn update(&mut self, ctx: &GameContext, dt: f32) {
        let mode = mode_now(ctx);
        if mode != self.mode {
            self.mode = mode;
            self.lines = [0; LINES];
            self.shown = COLS;
        }
        if mode != Mode::Busy {
            return;
        }
        self.wait -= dt;
        if self.wait > 0.0 {
            return;
        }
        // Nothing left to come in on this line?
        if self.shown >= COLS || self.lines[LINES - 1] >> self.shown == 0 {
            self.new_line();
            self.wait = rand_range_f32(&mut self.rng, BIT_SECS.0, BIT_SECS.1);
            return;
        }
        self.shown = (self.shown + rand_range_u32(&mut self.rng, 1, BIT_COLS) as u8).min(COLS);
        let secs = if self.lines[LINES - 1] >> self.shown == 0 {
            NEW_LINE_SECS
        } else if rand_bool(&mut self.rng, THINK_CHANCE) {
            THINK_SECS
        } else {
            BIT_SECS
        };
        self.wait = rand_range_f32(&mut self.rng, secs.0, secs.1);
    }

    /// Scroll up and make up the next line: words of one to six columns,
    /// sometimes indented, sometimes none.
    fn new_line(&mut self) {
        self.lines.rotate_left(1);
        self.shown = 0;
        let rng = &mut self.rng;
        let mut line = 0u32;
        if !rand_bool(rng, BLANK_LINE_CHANCE) {
            let mut col = 2 * rand_range_u32(rng, 0, 2);
            let end = rand_range_u32(rng, 8, COLS as u32);
            while col < end {
                let word = rand_range_u32(rng, 1, 6).min(end - col);
                line |= ((1 << word) - 1) << col;
                col += word + 1;
            }
        }
        self.lines[LINES - 1] = line;
    }

    /// Draw it on a screen with its top-left corner at (x, y).
    pub fn draw(&self, renderer: &mut Renderer, x: i32, y: i32) {
        if self.mode == Mode::Off {
            return;
        }
        let size = Size::new(MONITOR_SCREEN_W as u32, MONITOR_SCREEN_H as u32);
        renderer.draw_rect(Point::new(x, y), size, true);
        for (i, &line) in self.lines.iter().enumerate() {
            let cols = if i == LINES - 1 { self.shown } else { COLS };
            for col in (0..cols).filter(|c| line >> c & 1 == 1) {
                renderer.draw_pixel(Point::new(x + 1 + col as i32, y + 1 + 2 * i as i32), false);
            }
        }
    }
}

impl Default for MonitorScreen {
    fn default() -> Self {
        Self::new()
    }
}
