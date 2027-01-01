//! The cat's mind: when it thinks hard (the spinner over its head, see
//! `ui::thought`), it is really working on something.
//!
//! Each think is one small problem, picked at random:
//!
//! - **Slide:** a scrambled 3×3 sliding-tile puzzle, searched with IDA*.
//!   A clever cat guides its search with the Manhattan distance; a simpler
//!   one only counts misplaced tiles, and wastes more of its time.
//! - **Sudoku:** a hidden sudoku board of its own; it looks for a single
//!   blank whose digit it can be sure of. Every cat knows naked singles
//!   (one candidate left); a clever one also knows hidden singles (one
//!   place left for a digit in a row, column or box).
//! - **Hash:** a SHA-256 of its own seed, its current goal and a nonce,
//!   looking for a run of leading bits that matches the goal's pattern.
//!   Guess-and-check is the best anyone can do here, so this one is about
//!   persistence: the nonce counter is lifelong, and the best hash is kept
//!   with the nonce that made it. A new best is folded into the entropy
//!   pool, so every cat carries one more value nobody else has.
//!
//! Hash goals go round in a cycle of [`PATTERNS`]: leading zeros, leading
//! ones, then alternating bits each way, and round again. Within a goal
//! each new record takes about as many tries as all before it, so once its
//! best reaches [`GOAL_CAP_BITS`] the cat moves on to the next goal. The
//! goal number is part of what's hashed, so every goal, every time round,
//! is a fresh search with records coming quickly again: it never stalls.
//! The best ever for each pattern stays as a trophy.
//!
//! Difficulty comes in [`LEVELS`] levels. The cat's skill (its
//! intelligence, in fifths) sets the level it usually gets; now and then
//! it gets an easier one, or a stretch one above its skill. Working a
//! stretch problem out is a moment it remembers (`moments::Kind::Eureka`),
//! as is a new best hash worth the name, so an old cat whose hash records
//! have grown slow still forms new memories.
//!
//! The work is spread over frames: a few hundred search nodes or a few
//! dozen hashes per update. It only happens with the screen on (and never
//! in the balance simulator, `sim_hooks::set_mind_stub`). Time spent
//! thinking out of sight is only counted, then settled with a roll at the
//! odds the real work would have had ([`odds`]), so a cat does as well
//! with the screen off as on.

use core::fmt;

#[cfg(not(feature = "desktop"))]
use micromath::F32Ext;
use sha2::{Digest, Sha256};

use super::moments::{self, Kind as MomentKind};
use crate::context::GameContext;
use crate::scenes::sudokat_scene::{self as sudoku, Grid, Masks, CELLS, N};

/// Difficulty levels, 0 (easiest) to 5. Skill tops out at 4, so level 5
/// only ever comes as a stretch.
///
/// The ladder climbs more slowly than the cat's pace and methods improve, so
/// a cleverer cat gets harder problems and still works more of them out.
/// After changing the slide or sudoku levels, the pace or the methods,
/// measure [`SLIDE_ODDS`] and [`SUDOKU_ODDS`] again.
pub const LEVELS: usize = 6;
/// Random moves that scramble the sliding puzzle, by level. Past about 50
/// the board is as good as shuffled.
const SLIDE_SCRAMBLE: [u8; LEVELS] = [16, 17, 26, 28, 30, 40];
/// Blank cells on the sudoku board, by level. Around 55 blanks a naked
/// single is there only about half the time; hidden singles last longer.
const SUDOKU_BLANKS: [u8; LEVELS] = [55, 55, 60, 60, 60, 62];
/// How hard the hash is, by level: a hash counts when its leading bits
/// (against the goal's pattern) fall in the lowest 1/D of the range, so
/// about D tries on average, like a proof-of-work target. Only a top cat's
/// stretch is harder: otherwise cats differ here by pace alone.
const HASH_DIFFICULTY: [u32; LEVELS] = [3600, 3600, 3600, 3600, 3600, 5000];

/// Work per update at average skill, at 12 frames a second. Each is well
/// under a millisecond on device. A cat thinks at `(2 + skill) / 4` of
/// this: half as fast at the bottom, half again as fast at the top.
const SLIDE_NODES_PER_STEP: u32 = 60;
const SUDOKU_LOOKS_PER_STEP: u32 = 2;
const HASHES_PER_STEP: u32 = 32;

/// Seconds of thinking in one update with the screen on.
const STEP_SECS: f32 = 1.0 / 12.0;

/// Seconds of thinking that the measured odds below are for.
const ODDS_SECS: [f32; 4] = [3.0, 6.0, 12.0, 24.0];
/// Percent of problems worked out within each of [`ODDS_SECS`], by skill,
/// then by level (one below the skill, at it, one above).
type Odds = [[[u8; ODDS_SECS.len()]; 3]; 5];
/// Measured from the real solvers. To measure again:
/// `cargo test -p catode32-core --features desktop,lang-en --target
/// x86_64-unknown-linux-gnu --release --lib measure_odds -- --ignored
/// --nocapture`
const SLIDE_ODDS: Odds = [
    [[13, 23, 40, 90], [13, 23, 41, 91], [12, 19, 32, 51]],
    [[18, 32, 69, 100], [17, 26, 41, 84], [6, 10, 16, 25]],
    [[94, 100, 100, 100], [49, 68, 84, 96], [45, 64, 81, 93]],
    [[56, 73, 89, 97], [52, 70, 86, 96], [49, 67, 85, 95]],
    [[57, 74, 89, 97], [54, 72, 88, 97], [45, 64, 81, 93]],
];
const SUDOKU_ODDS: Odds = [
    [[27, 47, 50, 50], [26, 46, 50, 50], [27, 47, 51, 51]],
    [[27, 49, 52, 52], [27, 47, 51, 51], [6, 13, 14, 14]],
    [[47, 91, 99, 99], [14, 59, 82, 83], [13, 58, 82, 83]],
    [[14, 58, 81, 81], [13, 58, 82, 82], [14, 58, 82, 84]],
    [[38, 76, 83, 83], [37, 76, 81, 81], [24, 60, 68, 68]],
];

/// Work per update for a cat of `skill`, from a `base` at average skill.
fn pace(base: u32, skill: u8) -> u32 {
    (base * (2 + skill as u32) / 4).max(1)
}

/// The hash goal patterns, in turn: leading zeros, ones, then alternating
/// bits each way. Goal `g` uses pattern `g % PATTERNS`.
pub const PATTERNS: usize = 4;
const GOAL_PATTERNS: [u64; PATTERNS] = [0, u64::MAX, 0x5555_5555_5555_5555, 0xAAAA_AAAA_AAAA_AAAA];
/// A goal's best this long moves the cat on to the next goal: about a
/// million tries, months of thinking with the screen on now and then.
pub const GOAL_CAP_BITS: u8 = 20;
/// The smallest new best hash worth remembering as a moment.
const MEMORABLE_BITS: u8 = 8;
/// Deepest the sliding search goes (scrambles are at most 26 moves).
const SLIDE_MAX_DEPTH: usize = 40;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ProblemKind {
    Slide,
    Sudoku,
    Hash,
}

impl ProblemKind {
    pub fn label(self) -> &'static str {
        match self {
            ProblemKind::Slide => "slide",
            ProblemKind::Sudoku => "sudoku",
            ProblemKind::Hash => "hash",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Outcome {
    Thinking,
    Solved,
    Stumped,
}

/// A best hash: how many leading bits matched, the nonce that made it, and
/// the goal it was for (the hash is `hash(seed, goal, nonce)`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Record {
    pub bits: u8,
    pub nonce: u32,
    pub goal: u16,
}

pub struct Mind {
    /// The hash goal it's working on; it counts up for life, round the
    /// patterns. Saved.
    pub goal: u16,
    /// Nonces tried, lifelong: the next hash uses this one. Saved.
    pub tried: u32,
    /// Best hash for the current goal. Saved.
    pub best: Record,
    /// Best hash ever for each pattern. Saved.
    pub trophies: [Record; PATTERNS],
    /// Problems worked out, and how many were stretches. Saved.
    pub solved: u16,
    pub stretches: u16,
    /// What it's thinking about right now (RAM only).
    problem: Option<Problem>,
    /// The last problem settled, for the debug page (RAM only).
    pub last: Option<(ProblemKind, u8, bool)>,
}

impl Mind {
    pub const fn new() -> Self {
        Self {
            goal: 0,
            tried: 0,
            best: Record { bits: 0, nonce: 0, goal: 0 },
            trophies: [Record { bits: 0, nonce: 0, goal: 0 }; PATTERNS],
            solved: 0,
            stretches: 0,
            problem: None,
            last: None,
        }
    }

    /// The problem in hand, for the debug page: kind, level, and whether
    /// any real work has gone into it yet.
    pub fn current(&self) -> Option<(ProblemKind, u8, bool)> {
        self.problem.as_ref().map(|p| (p.kind, p.level, p.ran))
    }
}

impl Default for Mind {
    fn default() -> Self {
        Self::new()
    }
}

struct Problem {
    kind: ProblemKind,
    level: u8,
    /// Harder than the cat's skill.
    stretch: bool,
    /// Built on the first real step, so a problem settled out of sight
    /// costs nothing.
    work: Option<Work>,
    /// Whether any real work went in.
    ran: bool,
    /// Seconds really worked on it, and seconds thought about it out of
    /// sight.
    worked: f32,
    unseen: f32,
    /// Worked out (`Some(true)`) or given up on (`Some(false)`).
    done: Option<bool>,
}

/// For the log: "sudoku, level 2 (a stretch)".
impl fmt::Display for Problem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}, level {}{}", self.kind.label(), self.level, if self.stretch { " (a stretch)" } else { "" })
    }
}

enum Work {
    Slide(Slide),
    Sudoku(SudokuLook),
    Hash { difficulty: u32 },
}

/// The cat's skill, 0..=4, from its intelligence.
fn skill(ctx: &GameContext) -> u8 {
    ((ctx.intelligence / 20.0) as u8).min(4)
}

/// Start thinking about something new. Called as the spinner appears.
pub fn begin(ctx: &mut GameContext) {
    let s = skill(ctx);
    let r = crate::rand::rand_f32(&mut ctx.rng);
    let (level, stretch) = if r < 0.25 && s > 0 {
        (s - 1, false)
    } else if r < 0.75 {
        (s, false)
    } else {
        (s + 1, true)
    };
    let kind = match crate::rand::rand_range_u32(&mut ctx.rng, 0, 2) {
        0 => ProblemKind::Slide,
        1 => ProblemKind::Sudoku,
        _ => ProblemKind::Hash,
    };
    let p = Problem { kind, level, stretch, work: None, ran: false, worked: 0.0, unseen: 0.0, done: None };
    log!(Mind, "thinking about a problem: {}", p);
    ctx.spirit.mind.problem = Some(p);
}

/// Whether thinking is real right now: the screen is on, and this isn't
/// the balance simulator.
fn real(ctx: &GameContext) -> bool {
    #[cfg(feature = "desktop")]
    if crate::sim_hooks::mind_stub() {
        return false;
    }
    !ctx.screen_dark
}

/// Think for one update of `dt` seconds. Returns whether it has been worked
/// out yet; out of sight that waits for [`settle`].
pub fn think(ctx: &mut GameContext, dt: f32) -> Outcome {
    let Some(mut p) = ctx.spirit.mind.problem.take() else {
        return Outcome::Thinking;
    };
    if p.done.is_none() && !real(ctx) {
        p.unseen += dt;
    } else if p.done.is_none() {
        p.ran = true;
        p.worked += STEP_SECS;
        let skill = skill(ctx);
        let work = p.work.get_or_insert_with(|| build(ctx, p.kind, p.level, skill));
        p.done = match work {
            Work::Slide(s) => (0..pace(SLIDE_NODES_PER_STEP, skill)).find_map(|_| s.step()),
            Work::Sudoku(s) => (0..pace(SUDOKU_LOOKS_PER_STEP, skill)).find_map(|_| s.step()),
            Work::Hash { difficulty } => {
                let difficulty = *difficulty;
                (0..pace(HASHES_PER_STEP, skill)).find_map(|_| hash_step(ctx, difficulty))
            }
        };
    }
    let out = match p.done {
        Some(true) => Outcome::Solved,
        Some(false) => Outcome::Stumped,
        None => Outcome::Thinking,
    };
    ctx.spirit.mind.problem = Some(p);
    out
}

/// The chance that a cat of `skill` works out a problem within `secs`.
fn odds(kind: ProblemKind, level: u8, skill: u8, secs: f32) -> f32 {
    let table = match kind {
        ProblemKind::Hash => {
            let tries = secs / STEP_SECS * pace(HASHES_PER_STEP, skill) as f32;
            let difficulty = HASH_DIFFICULTY[(level as usize).min(LEVELS - 1)];
            return 1.0 - (-tries / difficulty as f32).exp();
        }
        ProblemKind::Slide => &SLIDE_ODDS,
        ProblemKind::Sudoku => &SUDOKU_ODDS,
    };
    let row = &table[skill.min(4) as usize][(level + 1).saturating_sub(skill).min(2) as usize];
    let (mut t0, mut p0) = (0.0, 0.0);
    for (&t1, &p1) in ODDS_SECS.iter().zip(row) {
        let p1 = p1 as f32 / 100.0;
        if secs < t1 {
            return p0 + (p1 - p0) * (secs - t0) / (t1 - t0);
        }
        (t0, p0) = (t1, p1);
    }
    p0
}

/// Time's up: did it work it out? Any time it spent thinking out of sight
/// is settled with a roll, at the odds of working it out in that time given
/// that it hadn't by then.
pub fn settle(ctx: &mut GameContext) -> bool {
    let Some(p) = ctx.spirit.mind.problem.take() else {
        return false;
    };
    let rolled = p.done.is_none() && p.unseen > 0.0;
    let solved = if rolled {
        let skill = skill(ctx);
        let before = odds(p.kind, p.level, skill, p.worked);
        let by_now = odds(p.kind, p.level, skill, p.worked + p.unseen);
        let chance = (by_now - before) / (1.0 - before).max(0.01);
        crate::rand::rand_bool(&mut ctx.rng, chance)
    } else {
        p.done == Some(true)
    };
    log!(
        Mind, "{}: {}{}",
        p,
        if solved { "worked it out" } else { "stumped" },
        // Settled with a roll, not by really working on it.
        if rolled { " (out of sight)" } else { "" }
    );
    let mind = &mut ctx.spirit.mind;
    mind.last = Some((p.kind, p.level, solved));
    if solved {
        mind.solved = mind.solved.saturating_add(1);
        if p.stretch {
            mind.stretches = mind.stretches.saturating_add(1);
            moments::happened(ctx, MomentKind::Eureka, 0.45 + 0.05 * p.level as f32);
        }
    }
    solved
}

/// Stop thinking without an answer (the behaviour was cut short).
pub fn abandon(ctx: &mut GameContext) {
    if let Some(p) = ctx.spirit.mind.problem.take() {
        log!(Mind, "{}: interrupted", p);
    }
}

fn build(ctx: &mut GameContext, kind: ProblemKind, level: u8, skill: u8) -> Work {
    let level = (level as usize).min(LEVELS - 1);
    match kind {
        ProblemKind::Slide => {
            Work::Slide(Slide::scrambled(SLIDE_SCRAMBLE[level], skill >= 2, &mut ctx.rng))
        }
        ProblemKind::Sudoku => {
            Work::Sudoku(SudokuLook::new(SUDOKU_BLANKS[level], skill >= 2, &mut ctx.rng))
        }
        ProblemKind::Hash => Work::Hash { difficulty: HASH_DIFFICULTY[level] },
    }
}

// ---------------------------------------------------------------------------
// Hash
// ---------------------------------------------------------------------------

/// The hash of nonce `nonce` towards goal `goal`: SHA-256 of the cat's
/// seed, the goal and the nonce (14 bytes, little-endian).
pub fn hash(pet_seed: u64, goal: u16, nonce: u32) -> [u8; 32] {
    let mut input = [0u8; 14];
    input[..8].copy_from_slice(&pet_seed.to_le_bytes());
    input[8..10].copy_from_slice(&goal.to_le_bytes());
    input[10..].copy_from_slice(&nonce.to_le_bytes());
    Sha256::digest(input).into()
}

/// Goal `goal`'s pattern, as an index and a short label.
pub fn pattern(goal: u16) -> (usize, &'static str) {
    let i = goal as usize % PATTERNS;
    (i, ["0s", "1s", "01", "10"][i])
}

/// The first 64 bits of `h` against goal `goal`'s pattern: the bits that
/// match it are the leading zeros.
fn against_goal(h: &[u8; 32], goal: u16) -> u64 {
    let mut head = [0u8; 8];
    head.copy_from_slice(&h[..8]);
    u64::from_be_bytes(head) ^ GOAL_PATTERNS[pattern(goal).0]
}

/// How many leading bits of `h` match goal `goal`'s pattern.
pub fn matching_bits(h: &[u8; 32], goal: u16) -> u8 {
    against_goal(h, goal).leading_zeros() as u8
}

/// Try the next nonce. `Some(true)` once a hash meets `difficulty`.
fn hash_step(ctx: &mut GameContext, difficulty: u32) -> Option<bool> {
    let goal = ctx.spirit.mind.goal;
    let nonce = ctx.spirit.mind.tried;
    ctx.spirit.mind.tried = nonce.wrapping_add(1);
    let h = hash(ctx.pet_seed, goal, nonce);
    let bits = matching_bits(&h, goal);
    if bits > ctx.spirit.mind.best.bits {
        new_record(ctx, Record { bits, nonce, goal }, &h);
    }
    (against_goal(&h, goal) < u64::MAX / difficulty.max(1) as u64).then_some(true)
}

fn new_record(ctx: &mut GameContext, rec: Record, h: &[u8; 32]) {
    let mind = &mut ctx.spirit.mind;
    mind.best = rec;
    let trophy = &mut mind.trophies[pattern(rec.goal).0];
    if rec.bits > trophy.bits {
        *trophy = rec;
    }
    log!(Mind, "new best hash: {} bits of {} (goal {}, nonce {})", rec.bits, pattern(rec.goal).1, rec.goal, rec.nonce);
    let word = |i: usize| u32::from_le_bytes([h[i], h[i + 1], h[i + 2], h[i + 3]]);
    super::entropy::stir(ctx, super::entropy::Source::Insight, &[rec.nonce, word(0), word(4)]);
    if rec.bits >= MEMORABLE_BITS {
        moments::happened(ctx, MomentKind::Eureka, 0.4 + rec.bits as f32 / 60.0);
    }
    if rec.bits >= GOAL_CAP_BITS {
        // On to the next goal: a fresh search, its records starting over.
        let mind = &mut ctx.spirit.mind;
        mind.goal = rec.goal.wrapping_add(1);
        mind.best = Record { bits: 0, nonce: 0, goal: mind.goal };
        log!(Mind, "hash goal {} done; on to goal {} ({})", rec.goal, mind.goal, pattern(mind.goal).1);
        moments::happened(ctx, MomentKind::Eureka, 0.9);
    }
}

// ---------------------------------------------------------------------------
// Sliding puzzle
// ---------------------------------------------------------------------------

/// Solved: tiles 1-8 in order, the blank (0) last.
const SLIDE_GOAL: [u8; 9] = [1, 2, 3, 4, 5, 6, 7, 8, 0];

/// A resumable IDA* search: one node per [`Slide::step`].
struct Slide {
    board: [u8; 9],
    blank: u8,
    manhattan: bool,
    bound: u8,
    next_bound: u8,
    depth: u8,
    /// Next direction to try at each depth.
    dir: [u8; SLIDE_MAX_DEPTH + 1],
    /// The direction taken from each depth to the next.
    moves: [u8; SLIDE_MAX_DEPTH],
}

impl Slide {
    /// `moves` random moves from solved, never straight back.
    fn scrambled(moves: u8, manhattan: bool, rng: &mut u32) -> Self {
        let mut s = Slide {
            board: SLIDE_GOAL,
            blank: 8,
            manhattan,
            bound: 0,
            next_bound: u8::MAX,
            depth: 0,
            dir: [0; SLIDE_MAX_DEPTH + 1],
            moves: [0; SLIDE_MAX_DEPTH],
        };
        let mut last: Option<u8> = None;
        let mut made = 0;
        while made < moves || s.board == SLIDE_GOAL {
            let d = crate::rand::rand_range_u32(rng, 0, 3) as u8;
            if last == Some(d ^ 1) || !s.can(d) {
                continue;
            }
            s.shift(d);
            last = Some(d);
            made += 1;
        }
        s.bound = s.heuristic();
        s
    }

    /// Directions move the blank: 0 up, 1 down, 2 left, 3 right. `d ^ 1`
    /// undoes `d`.
    fn can(&self, d: u8) -> bool {
        let b = self.blank;
        match d {
            0 => b >= 3,
            1 => b < 6,
            2 => b % 3 > 0,
            _ => b % 3 < 2,
        }
    }

    fn shift(&mut self, d: u8) {
        let b = self.blank as usize;
        let to = match d {
            0 => b - 3,
            1 => b + 3,
            2 => b - 1,
            _ => b + 1,
        };
        self.board.swap(b, to);
        self.blank = to as u8;
    }

    /// Estimated moves left: Manhattan distance, or misplaced tiles.
    fn heuristic(&self) -> u8 {
        let mut h = 0;
        for (i, &t) in self.board.iter().enumerate() {
            if t == 0 {
                continue;
            }
            let g = (t - 1) as usize;
            h += if self.manhattan {
                ((i / 3).abs_diff(g / 3) + (i % 3).abs_diff(g % 3)) as u8
            } else {
                (i != g) as u8
            };
        }
        h
    }

    /// Visit one node. `Some(true)` solved, `Some(false)` gave up.
    fn step(&mut self) -> Option<bool> {
        let d = self.depth as usize;
        if self.dir[d] >= 4 {
            if d == 0 {
                // This pass is done: look a little deeper.
                if self.next_bound as usize > SLIDE_MAX_DEPTH {
                    return Some(false);
                }
                self.bound = self.next_bound;
                self.next_bound = u8::MAX;
                self.dir[0] = 0;
                return None;
            }
            self.shift(self.moves[d - 1] ^ 1);
            self.depth -= 1;
            self.dir[d - 1] += 1;
            return None;
        }
        let dir = self.dir[d];
        if (d > 0 && dir == self.moves[d - 1] ^ 1) || !self.can(dir) {
            self.dir[d] += 1;
            return None;
        }
        self.shift(dir);
        let h = self.heuristic();
        if h == 0 {
            return Some(true);
        }
        let f = d as u8 + 1 + h;
        if f > self.bound || d + 1 >= SLIDE_MAX_DEPTH {
            if f > self.bound {
                self.next_bound = self.next_bound.min(f);
            }
            self.shift(dir ^ 1);
            self.dir[d] += 1;
            return None;
        }
        self.moves[d] = dir;
        self.depth += 1;
        self.dir[d + 1] = 0;
        None
    }
}

// ---------------------------------------------------------------------------
// Sudoku
// ---------------------------------------------------------------------------

/// Looking over a board for one digit it can be sure of: every cell for a
/// naked single, then (if it knows how) every unit and digit for a hidden
/// single.
struct SudokuLook {
    grid: Grid,
    masks: Masks,
    hidden: bool,
    /// Looks taken: cells first, then unit-digit pairs.
    at: u16,
    /// Cell it started looking from.
    start: u8,
}

impl SudokuLook {
    fn new(blanks: u8, hidden: bool, rng: &mut u32) -> Self {
        let mut grid: Grid = [0; CELLS];
        let mut m = Masks::of(&grid);
        sudoku::fill(&mut grid, &mut m, rng);
        let mut left = blanks.min(CELLS as u8 - 1);
        while left > 0 {
            let i = crate::rand::rand_range_u32(rng, 0, CELLS as u32 - 1) as usize;
            if grid[i] != 0 {
                grid[i] = 0;
                left -= 1;
            }
        }
        let start = crate::rand::rand_range_u32(rng, 0, CELLS as u32 - 1) as u8;
        SudokuLook { masks: Masks::of(&grid), grid, hidden, at: 0, start }
    }

    /// Take one look. `Some(true)` found a sure digit, `Some(false)` none.
    fn step(&mut self) -> Option<bool> {
        let at = self.at as usize;
        self.at += 1;
        if at < CELLS {
            let i = (self.start as usize + at) % CELLS;
            let sure = self.grid[i] == 0 && self.masks.candidates(i).count_ones() == 1;
            return sure.then_some(true);
        }
        let k = at - CELLS;
        if !self.hidden || k >= 3 * N * 9 {
            return Some(false);
        }
        let (u, d) = (k / 9, (k % 9) as u8 + 1);
        let bit = 1u16 << d;
        if self.masks.unit(u) & bit != 0 {
            return None;
        }
        let places = (0..N)
            .map(|j| sudoku::unit_cell(u, j))
            .filter(|&i| self.grid[i] == 0 && self.masks.candidates(i) & bit != 0)
            .count();
        (places == 1).then_some(true)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sliding_search_solves_scrambles() {
        for seed in 1..20u32 {
            let mut rng = seed;
            let mut s = Slide::scrambled(16, true, &mut rng);
            let done = (0..2_000_000).find_map(|_| s.step());
            assert_eq!(done, Some(true), "seed {seed}");
            assert_eq!(s.board, SLIDE_GOAL);
        }
    }

    #[test]
    fn hash_goals_match_their_patterns() {
        let mut h = [0u8; 32];
        h[0] = 0b0001_0000;
        assert_eq!(matching_bits(&h, 0), 3);
        h[0] = 0b1110_1111;
        assert_eq!(matching_bits(&h, 1), 3);
        h[0] = 0b0101_1000;
        assert_eq!(matching_bits(&h, 2), 4);
        h[0] = 0b1010_1000;
        assert_eq!(matching_bits(&h, 3), 6);
        // Round again: goal 4 is leading zeros once more.
        h[0] = 0b0001_0000;
        assert_eq!(matching_bits(&h, 4), 3);
    }

    fn thinker(intelligence: f32, seed: u32) -> GameContext {
        let mut ctx = GameContext::new(crate::led::Led::new());
        ctx.intelligence = intelligence;
        ctx.rng = seed;
        ctx
    }

    #[test]
    fn a_problem_begun_on_screen_can_be_solved_in_the_dark() {
        let mut ctx = thinker(90.0, 7);
        let mut solved = 0;
        for _ in 0..100 {
            // Unsolved when the screen goes off.
            begin(&mut ctx);
            if think(&mut ctx, STEP_SECS) != Outcome::Thinking {
                continue;
            }
            ctx.screen_dark = true;
            for _ in 0..24 {
                think(&mut ctx, 0.5);
            }
            ctx.screen_dark = false;
            solved += settle(&mut ctx) as u16;
        }
        assert!(solved > 0);
        assert!(ctx.spirit.mind.solved >= solved);
    }

    /// Prints [`SLIDE_ODDS`] and [`SUDOKU_ODDS`], ready to paste, then how
    /// often a puzzled cat works it out with the screen on and off.
    #[test]
    #[ignore = "opt-in measurement; see `SLIDE_ODDS` for the command"]
    fn measure_odds() {
        use std::{string::String, thread, vec::Vec};
        crate::sim_hooks::set_log_quiet(true);
        const SAMPLES: u32 = 2000;

        let row = |kind: ProblemKind, skill: u8, rel: u8| {
            let level = (skill + rel).saturating_sub(1);
            let mut by = [0u32; ODDS_SECS.len()];
            let mut ctx = thinker(0.0, 1 + skill as u32 * 3 + rel as u32);
            for _ in 0..SAMPLES {
                let mut work = build(&mut ctx, kind, level, skill);
                let limit = (ODDS_SECS[ODDS_SECS.len() - 1] / STEP_SECS).round() as u32;
                let found = (1..=limit).find_map(|step| {
                    let done = match &mut work {
                        Work::Slide(s) => (0..pace(SLIDE_NODES_PER_STEP, skill)).find_map(|_| s.step()),
                        Work::Sudoku(s) => (0..pace(SUDOKU_LOOKS_PER_STEP, skill)).find_map(|_| s.step()),
                        Work::Hash { .. } => unreachable!(),
                    };
                    done.map(|ok| (ok, step))
                });
                if let Some((true, step)) = found {
                    for (n, &secs) in by.iter_mut().zip(&ODDS_SECS) {
                        *n += (step as f32 * STEP_SECS <= secs + 0.01) as u32;
                    }
                }
            }
            by.map(|n| (n * 100 + SAMPLES / 2) / SAMPLES)
        };
        let rate = |skill: u8, focus: f32, dark: bool| {
            let mut ctx = thinker(skill as f32 * 20.0 + 10.0, 99 + skill as u32);
            ctx.focus = focus;
            let mut solved = 0;
            for _ in 0..SAMPLES {
                let secs = crate::behaviors::common::puzzle_patience(&mut ctx);
                let dt = if dark { 0.5 } else { STEP_SECS };
                begin(&mut ctx);
                ctx.screen_dark = dark;
                let mut t = 0.0;
                while t < secs && think(&mut ctx, dt) == Outcome::Thinking {
                    t += dt;
                }
                ctx.screen_dark = false;
                solved += settle(&mut ctx) as u32;
            }
            solved as f32 * 100.0 / SAMPLES as f32
        };

        thread::scope(|s| {
            let (row, rate) = (&row, &rate);
            let tables = [("SLIDE", ProblemKind::Slide), ("SUDOKU", ProblemKind::Sudoku)].map(|(name, kind)| {
                let rows: Vec<_> = (0..5u8)
                    .map(|skill| s.spawn(move || [0, 1, 2].map(|rel| row(kind, skill, rel))))
                    .collect();
                (name, rows)
            });
            for (name, rows) in tables {
                std::println!("const {name}_ODDS: Odds = [");
                for r in rows {
                    std::println!("    {:?},", r.join().unwrap());
                }
                std::println!("];");
            }
            std::println!("Worked out, screen on/off, by intelligence 10, 30, 50, 70, 90:");
            for focus in [30.0, 50.0, 80.0] {
                let cells: Vec<_> = (0..5u8)
                    .map(|skill| s.spawn(move || (rate(skill, focus, false), rate(skill, focus, true))))
                    .collect();
                let line: String = cells
                    .into_iter()
                    .map(|c| c.join().unwrap())
                    .map(|(on, off)| std::format!("  {on:.0}/{off:.0}"))
                    .collect();
                std::println!("focus {focus}:{line}");
            }
        });
    }
}
