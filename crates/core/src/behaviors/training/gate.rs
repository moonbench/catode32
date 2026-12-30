//! Behavior: dots drift in from the right towards a wall with a gap in it.
//! Up and down move the gap. Each round is a short wave of dots: get them
//! all through and the round is won; the first one to bump the wall loses
//! it. The gap's size, the dots' speed and how many there are change from
//! round to round, never during one.

use embedded_graphics::prelude::{Point, Size};

use super::{Keys, Outcome};
use crate::{rand, render::Renderer};

pub const ROUNDS: u8 = 4;
/// About how long a round takes by hand, for the sim.
#[cfg(feature = "desktop")]
pub const SIM_ROUND_SECS: f32 = 6.0;

/// Per round: the gap's height in rows, the dots' speed in px/s, and how
/// many dots come.
const GAPS: [i32; ROUNDS as usize] = [9, 7, 6, 5];
const SPEEDS: [f32; ROUNDS as usize] = [18.0, 20.0, 22.0, 24.0];
const DOTS: [u8; ROUNDS as usize] = [4, 5, 6, 7];

/// The rows inside the box, TOP..BOTTOM. The gap can go right up against the
/// outline both ways.
const TOP: i32 = 4;
const BOTTOM: i32 = 23;
/// The highest and lowest a dot's top row can be: a row clear of the
/// outline, so the two never merge.
const DOT_TOP: i32 = TOP + 1;
const DOT_BOTTOM: i32 = BOTTOM - DOT - 1;
/// The play area's box: columns LEFT..RIGHT, rows `TOP - 1` to `BOTTOM`, its
/// outline included.
const LEFT: i32 = 28;
const RIGHT: i32 = 104;
/// Where a dot comes in, just inside the box's right edge.
const SPAWN_X: i32 = RIGHT - 1 - DOT;
/// The wall's left column; it's 2 px wide.
const WALL_X: i32 = 48;
const WALL_W: i32 = 2;
const DOT: i32 = 2;

/// How fast the gap moves while up or down is held, px/s. The game runs at
/// 12 FPS, so this is about 2 px a frame.
const GAP_SPEED: f32 = 24.0;

/// Room between one dot and the next, px.
const SPACING_LO: f32 = 18.0;
const SPACING_HI: f32 = 30.0;
/// A new dot's height is kept within this share of what the gap can travel
/// before it arrives, so every dot can be made.
const REACH: f32 = 0.7;
/// Tries at a height that isn't already lined up with the gap.
const SPAWN_TRIES: u8 = 8;

#[derive(Clone, Copy, PartialEq)]
enum DotState {
    Coming,
    /// Through the gap, heading off to the left.
    Through,
    /// Stopped by the wall.
    Bumped,
}

#[derive(Clone, Copy)]
struct Dot {
    x: f32,
    /// Top row.
    y: i32,
    state: DotState,
}

/// Room for the largest wave.
const SLOTS: usize = DOTS[ROUNDS as usize - 1] as usize;

pub struct Gate {
    /// The gap's centre.
    gap_y: f32,
    /// The gap's height in rows.
    gap: i32,
    speed: f32,
    /// Dots in this round's wave.
    wave: u8,
    dots: [Option<Dot>; SLOTS],
    spawned: u8,
    through: u8,
    /// Distance the newest dot must cover before the next one comes in.
    next_in: f32,
    last_y: i32,
}

impl Gate {
    pub fn new() -> Self {
        Self {
            gap_y: (TOP + BOTTOM) as f32 / 2.0,
            gap: GAPS[0],
            speed: SPEEDS[0],
            wave: DOTS[0],
            dots: [None; SLOTS],
            spawned: 0,
            through: 0,
            next_in: 0.0,
            last_y: (TOP + BOTTOM - DOT) / 2,
        }
    }

    /// A fresh wave at this round's gap, speed and size. The gap stays where the
    /// player left it.
    pub fn start_round(&mut self, round: u8, rng: &mut u32) {
        if round == 0 {
            *self = Self::new();
        }
        let r = (round as usize).min(GAPS.len() - 1);
        self.gap = GAPS[r];
        self.speed = SPEEDS[r];
        self.wave = DOTS[r];
        let half = self.gap as f32 / 2.0;
        self.gap_y = self.gap_y.clamp(TOP as f32 + half, BOTTOM as f32 - half);
        self.dots = [None; SLOTS];
        self.spawned = 0;
        self.through = 0;
        self.last_y = self.gap_rows().0;
        self.spawn(rng);
    }

    /// A new dot comes in on the right, never already lined up with the gap
    /// (so every dot needs a move), but within reach of the last dot's
    /// height.
    fn spawn(&mut self, rng: &mut u32) {
        let Some(slot) = self.dots.iter().position(|d| d.is_none()) else {
            return;
        };
        let spacing = rand::rand_range_f32(rng, SPACING_LO, SPACING_HI);
        // The gap has (distance / speed) seconds to get from where it is (or
        // the last dot's height) to this one's.
        let run = if self.spawned == 0 { (SPAWN_X - WALL_X) as f32 } else { spacing };
        let reach = (GAP_SPEED * run / self.speed * REACH) as i32;
        let lo = (self.last_y - reach).max(DOT_TOP);
        let hi = (self.last_y + reach).min(DOT_BOTTOM);
        let (gap_top, gap_bottom) = self.gap_rows();
        let lined_up = |y: i32| y >= gap_top && y + DOT <= gap_bottom;
        let mut y = None;
        for _ in 0..SPAWN_TRIES {
            let c = rand::rand_range_u32(rng, lo as u32, hi as u32) as i32;
            if !lined_up(c) {
                y = Some(c);
                break;
            }
        }
        // The gap covers most of the reach: just past whichever edge of it
        // is nearer the last dot.
        let y = y.unwrap_or_else(|| {
            let above = gap_top - DOT + 1;
            let below = gap_bottom - 1;
            let pick = if (self.last_y - above).abs() <= (below - self.last_y).abs() { above } else { below };
            if pick < DOT_TOP { below } else if pick > DOT_BOTTOM { above } else { pick }
        });
        self.dots[slot] = Some(Dot { x: SPAWN_X as f32, y, state: DotState::Coming });
        self.spawned += 1;
        self.last_y = y;
        self.next_in = spacing;
    }

    /// The gap in whole rows, as drawn: (first open row, first wall row
    /// below it).
    fn gap_rows(&self) -> (i32, i32) {
        let top = ((self.gap_y - self.gap as f32 / 2.0 + 0.5) as i32).clamp(TOP, BOTTOM - self.gap);
        (top, top + self.gap)
    }

    pub fn update(&mut self, keys: Keys, dt: f32, rng: &mut u32) -> Option<Outcome> {
        let dy = match (keys.up, keys.down) {
            (true, false) => -GAP_SPEED * dt,
            (false, true) => GAP_SPEED * dt,
            _ => 0.0,
        };
        let half = self.gap as f32 / 2.0;
        self.gap_y = (self.gap_y + dy).clamp(TOP as f32 + half, BOTTOM as f32 - half);

        let step = self.speed * dt;
        if self.spawned < self.wave {
            self.next_in -= step;
            if self.next_in <= 0.0 {
                self.spawn(rng);
            }
        }

        let (gap_top, gap_bottom) = self.gap_rows();
        for slot in self.dots.iter_mut() {
            let Some(dot) = slot else { continue };
            match dot.state {
                DotState::Coming => {
                    dot.x -= step;
                    if dot.x <= (WALL_X + WALL_W) as f32 {
                        if dot.y >= gap_top && dot.y + DOT <= gap_bottom {
                            dot.state = DotState::Through;
                            self.through += 1;
                        } else {
                            // One bump loses the round; the dot stays
                            // against the wall while the result shows.
                            dot.x = (WALL_X + WALL_W) as f32;
                            dot.state = DotState::Bumped;
                            return Some(Outcome::Miss);
                        }
                    }
                }
                DotState::Through => {
                    dot.x -= step;
                    // Gone before it reaches the box's left edge.
                    if dot.x < (LEFT + 1) as f32 {
                        *slot = None;
                    }
                }
                DotState::Bumped => {}
            }
        }
        // Won once the last dot has cleared the wall and drifted off.
        if self.through >= self.wave && self.dots.iter().all(|d| d.is_none()) {
            return Some(Outcome::Hit);
        }
        None
    }

    /// A black box with an outline, so the game reads over any room; the
    /// wall runs edge to edge of it, broken by the gap.
    pub fn draw(&self, renderer: &mut Renderer) {
        // Clear of the round pips (rows 0–2) and the cat's head.
        let frame = Point::new(LEFT, TOP - 1);
        let frame_size = Size::new((RIGHT - LEFT) as u32, (BOTTOM - TOP + 2) as u32);
        renderer.fill_rect_off(frame, frame_size);
        renderer.draw_rect(frame, frame_size, false);
        let (gap_top, gap_bottom) = self.gap_rows();
        for (y0, y1) in [(TOP, gap_top), (gap_bottom, BOTTOM)] {
            // No wall on a side the gap is flush with.
            if y1 > y0 {
                renderer.draw_rect(Point::new(WALL_X, y0), Size::new(WALL_W as u32, (y1 - y0) as u32), true);
            }
        }
        for dot in self.dots.iter().flatten() {
            renderer.draw_rect(Point::new(dot.x as i32, dot.y), Size::new(DOT as u32, DOT as u32), true);
        }
    }
}
