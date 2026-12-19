//! Intelligence: four squares in a diamond light up in a sequence; repeat
//! it on the d-pad. The session plays one sequence: a correct round adds a
//! step to the end of it, a wrong one plays the same steps again.

use embedded_graphics::prelude::{Point, Size};

use super::{Dir, Keys, Outcome};
use crate::{rand, render::Renderer};

pub const ROUNDS: u8 = 5;
/// About how long a round takes by hand (show plus answer), for the sim.
#[cfg(feature = "desktop")]
pub const SIM_ROUND_SECS: f32 = 6.0;

const LEN_START: u8 = 3;
/// Long enough for a session won every round.
const LEN_MAX: u8 = LEN_START + ROUNDS - 1;

/// A pause before the sequence plays, so the round's start reads.
const LEAD_IN: f32 = 0.5;
const STEP_ON: f32 = 0.45;
const STEP_GAP: f32 = 0.15;
/// How long a pressed square stays lit.
const PRESS_LIT: f32 = 0.2;
/// Time allowed for each press.
const PRESS_TIMEOUT: f32 = 4.0;

const SQUARE: i32 = 10;
const CX: i32 = 64;

/// Top-left of each square, in `Dir` order (up, left, right, down).
const SQUARES: [(i32, i32); 4] = [
    (CX - SQUARE / 2, 0),
    (CX - SQUARE / 2 - 12, 6),
    (CX - SQUARE / 2 + 12, 6),
    (CX - SQUARE / 2, 12),
];

#[derive(Clone, Copy)]
enum Stage {
    /// Playing the sequence back; `timer` runs from `-LEAD_IN`.
    Show { step: u8, timer: f32 },
    /// Waiting for press `step`.
    Input { step: u8, timer: f32 },
}

pub struct Simon {
    seq: [Dir; LEN_MAX as usize],
    len: u8,
    stage: Stage,
    /// The square lit by the last press, and for how much longer.
    lit: Option<(Dir, f32)>,
}

impl Simon {
    pub fn new() -> Self {
        Self {
            seq: [Dir::Up; LEN_MAX as usize],
            len: LEN_START,
            stage: Stage::Show { step: 0, timer: -LEAD_IN },
            lit: None,
        }
    }

    /// The first round draws the session's whole sequence (never the same
    /// square twice in a row); every round plays it from the start, up to
    /// the current length.
    pub fn start_round(&mut self, round: u8, rng: &mut u32) {
        if round == 0 {
            let mut prev: Option<Dir> = None;
            for slot in self.seq.iter_mut() {
                let d = loop {
                    let d = Dir::ALL[rand::rand_range_u32(rng, 0, 3) as usize];
                    if Some(d) != prev {
                        break d;
                    }
                };
                *slot = d;
                prev = Some(d);
            }
            self.len = LEN_START;
        }
        self.stage = Stage::Show { step: 0, timer: -LEAD_IN };
        self.lit = None;
    }

    pub fn update(&mut self, keys: Keys, dt: f32) -> Option<Outcome> {
        if let Some((_, t)) = self.lit.as_mut() {
            *t -= dt;
            if *t <= 0.0 {
                self.lit = None;
            }
        }
        match &mut self.stage {
            Stage::Show { step, timer } => {
                *timer += dt;
                if *timer >= STEP_ON + STEP_GAP {
                    *timer = 0.0;
                    *step += 1;
                    if *step >= self.len {
                        self.stage = Stage::Input { step: 0, timer: 0.0 };
                    }
                }
                None
            }
            Stage::Input { step, timer } => {
                *timer += dt;
                if let Some(d) = keys.dir_pressed {
                    self.lit = Some((d, PRESS_LIT));
                    if d != self.seq[*step as usize] {
                        return Some(Outcome::Miss);
                    }
                    *step += 1;
                    *timer = 0.0;
                    if *step >= self.len {
                        self.len = (self.len + 1).min(LEN_MAX);
                        return Some(Outcome::Hit);
                    }
                    return None;
                }
                if *timer >= PRESS_TIMEOUT {
                    return Some(Outcome::Miss);
                }
                None
            }
        }
    }

    /// The square lit right now, if any.
    fn lit_square(&self) -> Option<Dir> {
        match self.stage {
            Stage::Show { step, timer } if timer >= 0.0 && timer < STEP_ON && step < self.len => {
                Some(self.seq[step as usize])
            }
            _ => self.lit.map(|(d, _)| d),
        }
    }

    pub fn draw(&self, renderer: &mut Renderer) {
        let lit = self.lit_square();
        let size = Size::new(SQUARE as u32, SQUARE as u32);
        // All the backing first: each square's margin overlaps a neighbour.
        for &(x, y) in SQUARES.iter() {
            renderer.fill_rect_off(Point::new(x - 1, y - 1), Size::new(SQUARE as u32 + 2, SQUARE as u32 + 2));
        }
        for (i, &(x, y)) in SQUARES.iter().enumerate() {
            renderer.draw_rect(Point::new(x, y), size, Some(Dir::ALL[i]) == lit);
        }
    }
}
