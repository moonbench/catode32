//! Sunny Spot minigame, a cat's take on Rush Hour. Slide the furniture
//! around until the cat bed (the solid block) can slide out of the gap in the
//! right wall and into the sunbeam.
//!
//! Puzzles come from a bank built ahead of time on a computer
//! (`assets/sunnyspot_puzzles.rs`): generating them on the device took up to
//! seconds per level and 60 KB of RAM. The board grows from 6x6 to 8x8 over
//! the bank's levels; past the last, every level draws from its list.
//!
//! Layout (128x64):
//!   x=0..61    board (size depends on level), exit gap in the right wall
//!   x=66..127  level, moves and par (top), cat in its bed (bottom)

use core::fmt::Write as _;
use crate::reward::Reward;

use embedded_graphics::prelude::{Point, Size};
use heapless::String;
#[cfg(not(feature = "desktop"))]
use micromath::F32Ext;
use crate::t;

use crate::{
    assets::{
        character::PoseId,
        furniture::draw_cat_bed_rim,
        sunnyspot_puzzles::LEVELS,
    },
    context::{GameContext, StatId},
    entities::character::Character,
    input::{Button, Buttons},
    rand::rand_range_u32,
    render::Renderer,
    scene::{Scene, SceneId},
    ui::menu::{Menu, MenuItem, MenuResult},
    ui::popup::Popup,
};

/// Pieces in one puzzle, the bed included. Positions pack 3 bits each into
/// a `u64` state.
const MAX_PIECES: usize = 21;

const UNDO_LEN: usize = 32;

/// Pixels per second the bed slides out once solved.
const EXIT_SPEED: f32 = 40.0;

const PANEL_X: i32 = 68;
/// Left edge of the cat bed, which spans the rest of the screen. The cat sits
/// in it at the same offset as in the bedroom.
const CAT_BED_X: i32 = 66;
const CAT_X: i32 = CAT_BED_X + 29;

/// The bed is always piece 0.
const GOAL: usize = 0;

#[derive(Clone, Copy, PartialEq, Eq)]
struct Piece {
    horizontal: bool,
    len: u8,
    /// Row of a horizontal piece, column of a vertical one.
    lane: u8,
}

const NO_PIECE: Piece = Piece { horizontal: true, len: 0, lane: 0 };

/// The fixed part of a puzzle. The variable part, where each piece sits
/// along its lane, is a packed `u64` state.
#[derive(Clone, Copy)]
struct Layout {
    n: u8,
    count: u8,
    pieces: [Piece; MAX_PIECES],
}

impl Layout {
    fn exit_row(&self) -> u8 {
        (self.n - 1) / 2
    }

    fn is_solved(&self, state: u64) -> bool {
        pos(state, GOAL) == self.n - 2
    }

    /// Board cells covered by piece `i` at `p`, one bit per cell at
    /// `row * 8 + col`.
    fn mask(&self, i: usize, p: u8) -> u64 {
        let piece = self.pieces[i];
        let mut m = 0u64;
        for k in 0..piece.len {
            let (r, c) = if piece.horizontal {
                (piece.lane, p + k)
            } else {
                (p + k, piece.lane)
            };
            m |= 1u64 << (r as u32 * 8 + c as u32);
        }
        m
    }

    fn occupancy(&self, state: u64) -> u64 {
        (0..self.count as usize).fold(0, |occ, i| occ | self.mask(i, pos(state, i)))
    }

    /// Piece covering `(row, col)`, if any.
    fn piece_at(&self, state: u64, row: u8, col: u8) -> Option<usize> {
        let bit = 1u64 << (row as u32 * 8 + col as u32);
        (0..self.count as usize).find(|&i| self.mask(i, pos(state, i)) & bit != 0)
    }

    /// Whether piece `i` can step one cell by `dir` (-1 or 1).
    fn can_step(&self, state: u64, i: usize, dir: i32) -> bool {
        let p = pos(state, i) as i32 + dir;
        if p < 0 || p + self.pieces[i].len as i32 > self.n as i32 {
            return false;
        }
        let others = self.occupancy(state) & !self.mask(i, pos(state, i));
        others & self.mask(i, p as u8) == 0
    }
}

fn pos(state: u64, i: usize) -> u8 {
    ((state >> (3 * i)) & 7) as u8
}

fn set_pos(state: u64, i: usize, p: u8) -> u64 {
    let shift = 3 * i;
    (state & !(7u64 << shift)) | ((p as u64) << shift)
}

/// A puzzle ready to play.
#[derive(Clone, Copy)]
struct Puzzle {
    layout: Layout,
    start: u64,
    /// Fewest moves that solve it.
    par: u8,
}


impl Puzzle {
    /// Decode a banked puzzle for an `n`x`n` board (format in
    /// `assets/sunnyspot_puzzles.rs`).
    fn unpack(n: u8, bytes: &[u8]) -> Self {
        let mut layout = Layout { n, count: 0, pieces: [NO_PIECE; MAX_PIECES] };
        let mut start = 0;
        for (i, &b) in bytes[1..].iter().enumerate() {
            layout.pieces[i] = Piece {
                horizontal: b & 0x80 != 0,
                len: if b & 0x40 != 0 { 3 } else { 2 },
                lane: (b >> 3) & 7,
            };
            start = set_pos(start, i, b & 7);
            layout.count += 1;
        }
        Self { layout, start, par: bytes[0] }
    }
}

/// Size tier of a board, used to weight rewards.
fn board_points(n: u8) -> u32 {
    (n - 5) as u32
}

// ---------------------------------------------------------------------------
// Scene
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, PartialEq, Eq)]
enum State {
    Playing,
    /// The bed is sliding out into the sun.
    Exiting,
    Won,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum SunnySpotAction {
    Retry,
    NewBoard,
}

const OPTIONS_ITEMS: &[MenuItem<SunnySpotAction>] = &[
    MenuItem { label: t!("Retry"),     icon: None, submenu: None, action: Some(SunnySpotAction::Retry),    confirm: None, confirm_on_vacation: None },
    MenuItem { label: t!("New Board"), icon: None, submenu: None, action: Some(SunnySpotAction::NewBoard), confirm: None, confirm_on_vacation: None },
];

pub struct SunnySpotScene {
    character: Character,
    win_popup: Popup,

    level: u32,
    puzzle: Puzzle,
    board: u64,
    moves: u32,
    cursor_row: u8,
    cursor_col: u8,
    /// Piece being slid, and where it was picked up.
    held: Option<(usize, u8)>,
    /// (piece, position before the move).
    undo: [(u8, u8); UNDO_LEN],
    undo_len: usize,
    exit_offset: f32,
    state: State,
    /// The bank list (`LEVELS` index) and puzzle being played, so the next
    /// board drawn from the same list is a different one.
    list: usize,
    puzzle_index: usize,
    /// Board-size points of puzzles solved this visit, for the exit rewards.
    session_points: u32,

    options_menu: Menu<SunnySpotAction>,
    menu_active: bool,
}

impl SunnySpotScene {
    pub fn new() -> Self {
        Self {
            character: Character::new(Point::new(CAT_X, 63)),
            win_popup: Popup::new(10, 8, 108, 48),

            level: 1,
            puzzle: Puzzle {
                layout: Layout { n: 6, count: 0, pieces: [NO_PIECE; MAX_PIECES] },
                start: 0,
                par: 0,
            },
            board: 0,
            moves: 0,
            cursor_row: 0,
            cursor_col: 0,
            held: None,
            undo: [(0, 0); UNDO_LEN],
            undo_len: 0,
            exit_offset: 0.0,
            state: State::Playing,
            list: usize::MAX,
            puzzle_index: 0,
            session_points: 0,

            options_menu: Menu::new(OPTIONS_ITEMS),
            menu_active: false,
        }
    }

    /// Start a random banked puzzle for the current level. Levels past the
    /// bank share its last list; a board drawn from the list just played
    /// is never the one just played.
    fn load_puzzle(&mut self, rng: &mut u32) {
        let list = (self.level as usize).clamp(1, LEVELS.len()) - 1;
        let puzzles = LEVELS[list].puzzles;
        let count = puzzles.len() as u32;
        let index = if list == self.list && count > 1 {
            let i = rand_range_u32(rng, 0, count - 2) as usize;
            if i >= self.puzzle_index { i + 1 } else { i }
        } else {
            rand_range_u32(rng, 0, count - 1) as usize
        };
        self.list = list;
        self.puzzle_index = index;
        self.puzzle = Puzzle::unpack(LEVELS[list].n, puzzles[index]);
        self.reset_board();
    }

    fn reset_board(&mut self) {
        self.board = self.puzzle.start;
        self.moves = 0;
        self.held = None;
        self.undo_len = 0;
        self.exit_offset = 0.0;
        self.cursor_row = self.puzzle.layout.exit_row();
        self.cursor_col = pos(self.board, GOAL);
        self.state = State::Playing;
        self.character.set_pose(PoseId::SittingSideNeutral);
    }

    fn push_undo(&mut self, piece: usize, from: u8) {
        if self.undo_len == UNDO_LEN {
            self.undo.copy_within(1.., 0);
            self.undo_len -= 1;
        }
        self.undo[self.undo_len] = (piece as u8, from);
        self.undo_len += 1;
    }

    fn pop_undo(&mut self) {
        if self.undo_len == 0 {
            return;
        }
        self.undo_len -= 1;
        let (piece, from) = self.undo[self.undo_len];
        self.board = set_pos(self.board, piece as usize, from);
        self.moves = self.moves.saturating_sub(1);
    }

    /// Put the held piece down, counting a move if it went anywhere.
    fn drop_held(&mut self) {
        if let Some((piece, from)) = self.held.take() {
            if pos(self.board, piece) != from {
                self.moves += 1;
                self.push_undo(piece, from);
            }
        }
    }

    fn move_cursor(&mut self, buttons: &mut Buttons) {
        let n = self.puzzle.layout.n;
        if buttons.was_just_pressed(Button::Up) && self.cursor_row > 0 {
            self.cursor_row -= 1;
        } else if buttons.was_just_pressed(Button::Down) && self.cursor_row < n - 1 {
            self.cursor_row += 1;
        } else if buttons.was_just_pressed(Button::Left) && self.cursor_col > 0 {
            self.cursor_col -= 1;
        } else if buttons.was_just_pressed(Button::Right) && self.cursor_col < n - 1 {
            self.cursor_col += 1;
        }
    }

    /// Slide the held piece one cell along its lane; the cursor rides along.
    fn slide_held(&mut self, piece: usize, buttons: &mut Buttons) {
        let horizontal = self.puzzle.layout.pieces[piece].horizontal;
        let dir = if horizontal {
            if buttons.was_just_pressed(Button::Left) {
                -1
            } else if buttons.was_just_pressed(Button::Right) {
                1
            } else {
                0
            }
        } else if buttons.was_just_pressed(Button::Up) {
            -1
        } else if buttons.was_just_pressed(Button::Down) {
            1
        } else {
            0
        };
        if dir == 0 || !self.puzzle.layout.can_step(self.board, piece, dir) {
            return;
        }
        let p = (pos(self.board, piece) as i32 + dir) as u8;
        self.board = set_pos(self.board, piece, p);
        if horizontal {
            self.cursor_col = (self.cursor_col as i32 + dir) as u8;
        } else {
            self.cursor_row = (self.cursor_row as i32 + dir) as u8;
        }

        if piece == GOAL && self.puzzle.layout.is_solved(self.board) {
            self.drop_held();
            self.state = State::Exiting;
            self.exit_offset = 0.0;
            self.character.set_pose(PoseId::SittingSideHappy);
        }
    }

    fn finish(&mut self) {
        self.state = State::Won;
        self.session_points += board_points(self.puzzle.layout.n);

        let mut text: String<64> = String::new();
        let _ = text.push_str(t!("Nap time!"));
        let _ = text.push('\n');
        let mut num: String<8> = String::new();
        let _ = write!(num, "{}", self.moves);
        crate::i18n::substitute(&mut text, t!("Moves: {n}"), &[("n", num.as_str())]);
        let _ = text.push('\n');
        let _ = text.push_str(t!("Par:"));
        let _ = write!(text, " {}\n", self.puzzle.par);
        let _ = text.push_str(t!("A: Next"));
        self.win_popup.set_text(text.as_str(), false, true);
    }

    fn open_menu(&mut self) {
        self.menu_active = true;
        self.options_menu.reset_to(OPTIONS_ITEMS);
    }

    fn handle_menu(&mut self, buttons: &mut Buttons, rng: &mut u32) {
        match self.options_menu.handle_input(buttons, false) {
            MenuResult::Continue => {}
            MenuResult::Closed => {
                self.menu_active = false;
            }
            MenuResult::Action(action) => {
                self.menu_active = false;
                match action {
                    SunnySpotAction::Retry => self.reset_board(),
                    SunnySpotAction::NewBoard => self.load_puzzle(rng),
                }
            }
        }
    }

    fn cell_px(&self) -> i32 {
        match self.puzzle.layout.n {
            6 => 10,
            7 => 8,
            _ => 7,
        }
    }

    /// Top-left of the board's outer border.
    fn origin(&self) -> (i32, i32) {
        let span = self.puzzle.layout.n as i32 * self.cell_px() + 2;
        (0, (64 - span) / 2)
    }

    fn draw_board(&self, r: &mut Renderer) {
        let cell = self.cell_px();
        let n = self.puzzle.layout.n as i32;
        let (ox, oy) = self.origin();
        let span = n * cell + 2;
        r.draw_rect(Point::new(ox, oy), Size::new(span as u32, span as u32), false);

        // Gap in the right wall for the bed to leave through.
        let exit_y = oy + 1 + self.puzzle.layout.exit_row() as i32 * cell;
        r.fill_rect_off(Point::new(ox + span - 1, exit_y + 1), Size::new(1, cell as u32 - 2));

        let playing = self.state == State::Playing;
        for i in 0..self.puzzle.layout.count as usize {
            let piece = self.puzzle.layout.pieces[i];
            let p = pos(self.board, i) as i32;
            let (row, col) = if piece.horizontal {
                (piece.lane as i32, p)
            } else {
                (p, piece.lane as i32)
            };
            let mut x = ox + 1 + col * cell + 1;
            let y = oy + 1 + row * cell + 1;
            if i == GOAL {
                x += self.exit_offset as i32;
            }
            let long = piece.len as i32 * cell - 2;
            let (w, h) = if piece.horizontal { (long, cell - 2) } else { (cell - 2, long) };
            let held = self.held.map_or(false, |(h, _)| h == i);
            draw_piece(r, x, y, w, h, i == GOAL, held);
        }

        // Dot on the cursor cell, cleared around so it shows over pieces
        // too and moves visibly while crossing a long one.
        if playing {
            let dot = if cell >= 8 { 2 } else { 1 };
            let inset = (cell - dot) / 2;
            let cx = ox + 1 + self.cursor_col as i32 * cell + inset;
            let cy = oy + 1 + self.cursor_row as i32 * cell + inset;
            let halo = (dot + 2) as u32;
            r.fill_rect_off(Point::new(cx - 1, cy - 1), Size::new(halo, halo));
            r.draw_rect(Point::new(cx, cy), Size::new(dot as u32, dot as u32), true);
        }
    }

    fn draw_panel(&self, r: &mut Renderer) {
        let mut buf: String<24> = String::new();
        let mut num: String<8> = String::new();
        let _ = write!(num, "{}", self.level);
        crate::i18n::substitute(&mut buf, t!("Level {n}"), &[("n", num.as_str())]);
        r.draw_text_small(buf.as_str(), Point::new(PANEL_X, 2));

        buf.clear();
        num.clear();
        let _ = write!(num, "{}", self.moves);
        crate::i18n::substitute(&mut buf, t!("Moves: {n}"), &[("n", num.as_str())]);
        r.draw_text_small(buf.as_str(), Point::new(PANEL_X, 9));

        buf.clear();
        let _ = buf.push_str(t!("Par:"));
        let _ = write!(buf, " {}", self.puzzle.par);
        r.draw_text_small(buf.as_str(), Point::new(PANEL_X, 16));
    }
}

/// A piece: hollow furniture, or the solid bed. The held one gets a checker
/// fill.
fn draw_piece(r: &mut Renderer, x: i32, y: i32, w: i32, h: i32, goal: bool, held: bool) {
    let (pos, size) = (Point::new(x, y), Size::new(w as u32, h as u32));
    r.draw_rect(pos, size, goal && !held);
    if held {
        for py in y + 1..y + h - 1 {
            for px in x + 1..x + w - 1 {
                r.draw_pixel(Point::new(px, py), (px + py) % 2 == 0);
            }
        }
    }
}

impl Scene for SunnySpotScene {
    fn enter(&mut self, ctx: &mut GameContext) {
        self.level = 1;
        self.session_points = 0;
        self.menu_active = false;
        self.load_puzzle(&mut ctx.rng);
    }

    fn exit(&mut self, ctx: &mut GameContext) {
        rewards(self.session_points as u32).apply(ctx);
    }

    fn update(
        &mut self,
        ctx: &mut GameContext,
        buttons: &mut Buttons,
        dt: f32,
    ) -> Option<SceneId> {
        self.character.animate(dt);

        if self.menu_active {
            self.handle_menu(buttons, &mut ctx.rng);
            return None;
        }

        match self.state {
            State::Exiting => {
                self.exit_offset += EXIT_SPEED * dt;
                if self.exit_offset >= (2 * self.cell_px()) as f32 {
                    self.finish();
                }
            }
            State::Won => {
                if buttons.was_just_pressed(Button::A) {
                    self.level += 1;
                    self.load_puzzle(&mut ctx.rng);
                }
            }
            State::Playing => {
                if buttons.was_just_pressed(Button::Menu2) {
                    self.drop_held();
                    self.open_menu();
                    return None;
                }
                match self.held {
                    Some((piece, _)) => {
                        if buttons.was_just_pressed(Button::A) || buttons.was_just_pressed(Button::B) {
                            self.drop_held();
                        } else {
                            self.slide_held(piece, buttons);
                        }
                    }
                    None => {
                        if buttons.was_just_pressed(Button::A) {
                            self.held = self
                                .puzzle
                                .layout
                                .piece_at(self.board, self.cursor_row, self.cursor_col)
                                .map(|i| (i, pos(self.board, i)));
                        } else if buttons.was_just_pressed(Button::B) {
                            self.pop_undo();
                        } else {
                            self.move_cursor(buttons);
                        }
                    }
                }
            }
        }

        None
    }

    fn draw(&self, _ctx: &GameContext, renderer: &mut Renderer, _dt_ms: u64) {
        if self.menu_active {
            self.options_menu.draw(renderer);
            return;
        }

        self.draw_board(renderer);
        self.draw_panel(renderer);
        self.character.draw(renderer, 0);
        // Rim after the cat so it sits inside the bed.
        draw_cat_bed_rim(renderer, CAT_BED_X);

        if self.state == State::Won {
            self.win_popup.draw(renderer, false);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::{HashSet, VecDeque};

    /// Fewest moves to solve, by a plain BFS forward from `start`. A move
    /// slides one piece any distance along its lane, as the game counts it.
    fn solve(layout: &Layout, start: u64) -> u32 {
        let mut seen = HashSet::from([start]);
        let mut queue = VecDeque::from([(start, 0)]);
        while let Some((s, d)) = queue.pop_front() {
            if layout.is_solved(s) {
                return d;
            }
            for i in 0..layout.count as usize {
                for dir in [-1, 1] {
                    let mut next = s;
                    while layout.can_step(next, i, dir) {
                        next = set_pos(next, i, (pos(next, i) as i32 + dir) as u8);
                        if seen.insert(next) {
                            queue.push_back((next, d + 1));
                        }
                    }
                }
            }
        }
        panic!("unsolvable puzzle");
    }

    /// Every puzzle the game can deal is a legal board, not already solved,
    /// and its par is the fewest moves that solve it.
    #[test]
    fn every_banked_puzzle_is_sound() {
        for (i, level) in LEVELS.iter().enumerate() {
            assert!(!level.puzzles.is_empty(), "level {} has no puzzles", i + 1);
            for (k, bytes) in level.puzzles.iter().enumerate() {
                let at = std::format!("level {} puzzle {k}", i + 1);
                assert!(bytes.len() >= 2 && bytes.len() <= MAX_PIECES + 1, "{at}");
                let p = Puzzle::unpack(level.n, bytes);
                let layout = &p.layout;
                let bed = layout.pieces[GOAL];
                assert!(bed.horizontal && bed.len == 2 && bed.lane == layout.exit_row(), "{at}");
                let mut covered = 0u32;
                for j in 0..layout.count as usize {
                    let piece = layout.pieces[j];
                    assert!(piece.lane < level.n && pos(p.start, j) + piece.len <= level.n, "{at}");
                    covered += layout.mask(j, pos(p.start, j)).count_ones();
                }
                assert_eq!(covered, layout.occupancy(p.start).count_ones(), "{at}: pieces overlap");
                assert!(!layout.is_solved(p.start), "{at}");
                assert_eq!(solve(layout, p.start), p.par as u32, "{at}");
            }
        }
    }

    #[test]
    fn a_new_board_is_never_the_one_just_played() {
        let mut scene = SunnySpotScene::new();
        let mut rng = 7;
        for level in [1, LEVELS.len() as u32, LEVELS.len() as u32 + 5] {
            scene.level = level;
            scene.load_puzzle(&mut rng);
            for _ in 0..200 {
                let (list, index) = (scene.list, scene.puzzle_index);
                scene.load_puzzle(&mut rng);
                assert_eq!(scene.list, list);
                assert_ne!(scene.puzzle_index, index);
                let dealt = Puzzle::unpack(LEVELS[list].n, LEVELS[list].puzzles[scene.puzzle_index]);
                assert_eq!((scene.puzzle.start, scene.puzzle.par), (dealt.start, dealt.par));
            }
        }
    }
}

/// Reward for a session that earned `points` puzzle points.
pub fn rewards(points: u32) -> Reward {
    if points == 0 {
        return Reward::none();
    }
    let reward = (points as f32 / 2.0).sqrt();
    Reward::new(&[
        (StatId::Intelligence, 5.0 * reward),
        (StatId::Focus,        5.0 * reward),
        (StatId::Serenity,     2.0 * reward),
        (StatId::Loyalty,      0.5 * reward),
    ], 3 * points as i32)
}
