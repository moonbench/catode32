//! TicTacToe minigame. Play against the pet on a 3x3, 4x4, or 5x5 board,
//! or on a playdate against the other player (see [`crate::versus`]).

use crate::reward::Reward;
use embedded_graphics::prelude::{Point, Size};
use heapless::String;
#[cfg(not(feature = "desktop"))]
use micromath::F32Ext;
use crate::t;

use crate::scenes::minigame;
#[cfg(feature = "ble")]
use crate::{
    scenes::versus::{Lobby, LobbyOut, Versus},
    versus::{Game, Match},
};
use crate::ui::menu::{Menu, MenuItem, MenuResult};
use crate::{
    assets::{
        character::PoseId,
        minigame_assets::{PAW_LARGE1, PAW_MED, PAW_SMALL1},
    },
    context::{GameContext, StatId},
    entities::character::Character,
    input::{Button, Buttons},
    rand::rand_range_u32,
    render::{Renderer, Sprite, SpriteOpts},
    scene::{Scene, SceneId},
    ui::popup::Popup,
};

const BOARD_OFFSET_X: i32 = 2;
const BOARD_OFFSET_Y: i32 = 3;

const MAX_BOARD: usize = 25;
const MAX_LINES: usize = 12;
const MAX_LINE_LEN: usize = 5;

// Cell values.
const EMPTY: u8 = 0;
const PLAYER: u8 = 1;
const PET: u8 = 2;

const PET_THINK_DELAY: f32 = 0.5;
const END_DELAY: f32 = 0.5;

#[derive(Clone, Copy, PartialEq, Eq)]
enum State {
    PlayerTurn,
    PetTurn,
    PlayerWin,
    PetWin,
    Draw,
}

#[derive(Clone, Copy)]
enum TicTacToeAction {
    NewGame,
    Exit,
}

const OPTIONS_ITEMS: &[MenuItem<TicTacToeAction>] = &[
    minigame::item(t!("New Game"), TicTacToeAction::NewGame),
    minigame::exit_item(TicTacToeAction::Exit),
];

/// Against the other player: one can't start a new game alone.
#[cfg(feature = "ble")]
const VERSUS_ITEMS: &[MenuItem<TicTacToeAction>] = &[minigame::exit_item(TicTacToeAction::Exit)];

/// A move in a match: `[MSG_MOVE, cell]`.
#[cfg(feature = "ble")]
const MSG_MOVE: u8 = crate::versus::MSG_GAME;

pub struct TicTacToeScene {
    options_menu: Menu<TicTacToeAction>,
    menu_active: bool,
    character: Character,
    eyes: minigame::WanderingEyes,
    result_popup: Popup,

    round_number: u32,
    player_score: f32,
    pet_score: f32,

    board_size: usize,
    cell_size: i32,
    board: [u8; MAX_BOARD],
    win_lines: [[u8; MAX_LINE_LEN]; MAX_LINES],
    win_line_count: usize,

    cursor_pos: usize,
    winning_line: Option<usize>,
    draw_winner: u8,
    pet_think_timer: f32,
    end_delay_timer: f32,
    state: State,

    /// Choosing between the pet and the other player, on a playdate.
    #[cfg(feature = "ble")]
    lobby: Option<Lobby>,
    /// Playing the other player: "Pet" is them.
    #[cfg(feature = "ble")]
    versus: Option<Versus>,
}

impl TicTacToeScene {
    pub fn new() -> Self {
        let mut scene = Self {
            options_menu: Menu::new(OPTIONS_ITEMS),
            menu_active: false,
            character: Character::new(Point::new(100, 63)),
            eyes: minigame::WanderingEyes::new(),
            result_popup: Popup::new(14, 0, 100, 40),

            round_number: 0,
            player_score: 0.0,
            pet_score: 0.0,

            board_size: 3,
            cell_size: 19,
            board: [EMPTY; MAX_BOARD],
            win_lines: [[0; MAX_LINE_LEN]; MAX_LINES],
            win_line_count: 0,

            cursor_pos: 4,
            winning_line: None,
            draw_winner: EMPTY,
            pet_think_timer: 0.0,
            end_delay_timer: 0.0,
            state: State::PlayerTurn,
            #[cfg(feature = "ble")]
            lobby: None,
            #[cfg(feature = "ble")]
            versus: None,
        };
        scene.reset_game();
        scene
    }

    fn start_game(&mut self) {
        minigame::log_new(SceneId::TicTacToe);
        self.reset_game();
    }

    fn reset_game(&mut self) {
        self.board_size = if self.round_number < 3 {
            3
        } else if self.round_number < 7 {
            4
        } else {
            5
        };
        self.cell_size = match self.board_size {
            3 => 19,
            4 => 14,
            _ => 11,
        };

        self.generate_win_lines();

        let n = self.board_size;
        for i in 0..MAX_BOARD {
            self.board[i] = EMPTY;
        }
        self.cursor_pos = (n / 2) * n + (n / 2);
        self.winning_line = None;
        self.draw_winner = EMPTY;
        self.pet_think_timer = 0.0;
        self.end_delay_timer = 0.0;

        self.character.set_pose(PoseId::LayingSideNeutral);

        self.state = if self.player_starts() {
            State::PlayerTurn
        } else {
            State::PetTurn
        };
    }

    /// Who goes first this round: turn about, the other player's invite
    /// deciding who starts a match.
    fn player_starts(&self) -> bool {
        #[cfg(feature = "ble")]
        if let Some(v) = &self.versus {
            return v.m.i_start(self.round_number);
        }
        self.round_number % 2 == 0
    }

    /// Playing the other player rather than the pet.
    fn versus(&self) -> bool {
        #[cfg(feature = "ble")]
        return self.versus.is_some();
        #[cfg(not(feature = "ble"))]
        false
    }

    fn generate_win_lines(&mut self) {
        let n = self.board_size;
        let mut idx = 0;
        // Rows.
        for r in 0..n {
            for c in 0..n {
                self.win_lines[idx][c] = (r * n + c) as u8;
            }
            idx += 1;
        }
        // Columns.
        for c in 0..n {
            for r in 0..n {
                self.win_lines[idx][r] = (r * n + c) as u8;
            }
            idx += 1;
        }
        // Main diagonal.
        for i in 0..n {
            self.win_lines[idx][i] = (i * n + i) as u8;
        }
        idx += 1;
        // Anti-diagonal.
        for i in 0..n {
            self.win_lines[idx][i] = (i * n + (n - 1 - i)) as u8;
        }
        idx += 1;
        self.win_line_count = idx;
    }

    fn line(&self, i: usize) -> &[u8] {
        &self.win_lines[i][..self.board_size]
    }

    fn cell_to_pixel(&self, cell_idx: usize) -> (i32, i32) {
        let row = (cell_idx / self.board_size) as i32;
        let col = (cell_idx % self.board_size) as i32;
        let x = BOARD_OFFSET_X + col * (self.cell_size + 1);
        let y = BOARD_OFFSET_Y + row * (self.cell_size + 1);
        (x, y)
    }

    fn check_winner(&self, mark: u8) -> Option<usize> {
        for li in 0..self.win_line_count {
            let mut won = true;
            for &c in self.line(li) {
                if self.board[c as usize] != mark {
                    won = false;
                    break;
                }
            }
            if won {
                return Some(li);
            }
        }
        None
    }

    fn is_board_full(&self) -> bool {
        let total = self.board_size * self.board_size;
        for i in 0..total {
            if self.board[i] == EMPTY {
                return false;
            }
        }
        true
    }

    fn find_longest_run(&self, mark: u8) -> u8 {
        let mut longest = 0u8;
        for li in 0..self.win_line_count {
            let mut run = 0u8;
            for &c in self.line(li) {
                if self.board[c as usize] == mark {
                    run += 1;
                    if run > longest {
                        longest = run;
                    }
                } else {
                    run = 0;
                }
            }
        }
        longest
    }

    fn resolve_draw(&mut self) {
        self.state = State::Draw;
        minigame::log_end(SceneId::TicTacToe, minigame::End::Drew, None, None);
        self.end_delay_timer = 0.0;
        self.draw_winner = EMPTY;
        if self.board_size > 3 {
            let player_run = self.find_longest_run(PLAYER);
            let pet_run = self.find_longest_run(PET);
            if player_run > pet_run {
                self.draw_winner = PLAYER;
                self.player_score += 0.5;
                self.character.set_pose(PoseId::LayingSideAnnoyed);
            } else if pet_run > player_run {
                self.draw_winner = PET;
                self.pet_score += 0.5;
                self.character.set_pose(PoseId::LayingSideHappy);
            }
        }
        self.set_end_popup();
    }

    fn set_end_popup(&mut self) {
        let mut msg: heapless::String<64> = heapless::String::new();
        match self.state {
            State::PlayerWin => {
                let _ = msg.push_str(t!("You Win!"));
                let _ = msg.push('\n');
                let _ = msg.push_str(t!("A: New Game"));
            }
            State::PetWin => {
                let _ = msg.push_str(t!("You Lose!"));
                let _ = msg.push('\n');
                let _ = msg.push_str(t!("A: New Game"));
            }
            State::Draw => {
                let _ = msg.push_str(t!("Draw!"));
                let _ = msg.push('\n');
                match self.draw_winner {
                    PLAYER => {
                        let _ = msg.push_str(t!("You had the\nlongest row"));
                        let _ = msg.push('\n');
                    }
                    PET => {
                        let _ = msg.push_str(self.pet_had_longest().as_str());
                        let _ = msg.push('\n');
                    }
                    _ => {}
                }
                let _ = msg.push_str(t!("A: New Game"));
            }
            _ => return,
        }
        // Against the other player, A says we're ready for the next one.
        #[cfg(feature = "ble")]
        if self.versus.as_ref().is_some_and(|v| v.waiting(self.round_number + 1)) {
            if let Some(i) = msg.rfind('\n') {
                msg.truncate(i + 1);
                let _ = msg.push_str(t!("Waiting..."));
            }
        }
        self.result_popup.set_text(msg.as_str(), false, true);
        self.result_popup.fit_height(40, 20);
    }

    fn score_cell(&self, cell: usize) -> i32 {
        let n = self.board_size as i32;
        let row = (cell as i32) / n;
        let col = (cell as i32) % n;
        let center = n / 2;
        // Center preference.
        let mut score = n - (row - center).abs() - (col - center).abs();

        let cell_u8 = cell as u8;
        for li in 0..self.win_line_count {
            let line = self.line(li);
            if !line.contains(&cell_u8) {
                continue;
            }
            let mut pet_count = 0i32;
            let mut player_count = 0i32;
            for &c in line {
                match self.board[c as usize] {
                    PET => pet_count += 1,
                    PLAYER => player_count += 1,
                    _ => {}
                }
            }
            if player_count == 0 {
                score += pet_count * 3;
            } else if pet_count == 0 {
                score += player_count;
            }
        }
        score
    }

    fn find_best_move(&mut self, rng: &mut u32) -> Option<usize> {
        let total = self.board_size * self.board_size;
        let mut empty_buf = [0usize; MAX_BOARD];
        let mut empty_len = 0usize;
        for i in 0..total {
            if self.board[i] == EMPTY {
                empty_buf[empty_len] = i;
                empty_len += 1;
            }
        }
        if empty_len == 0 {
            return None;
        }

        // 5% random move (keeps game winnable).
        if rand_range_u32(rng, 1, 100) <= 5 && empty_len > 1 {
            let pick = rand_range_u32(rng, 0, (empty_len - 1) as u32) as usize;
            return Some(empty_buf[pick]);
        }

        // Win immediately.
        for k in 0..empty_len {
            let i = empty_buf[k];
            self.board[i] = PET;
            let won = self.check_winner(PET).is_some();
            self.board[i] = EMPTY;
            if won {
                return Some(i);
            }
        }

        // Block player win.
        for k in 0..empty_len {
            let i = empty_buf[k];
            self.board[i] = PLAYER;
            let won = self.check_winner(PLAYER).is_some();
            self.board[i] = EMPTY;
            if won {
                return Some(i);
            }
        }

        // Score each empty cell.
        let mut best_score = i32::MIN;
        let mut best_buf = [0usize; MAX_BOARD];
        let mut best_len = 0usize;
        for k in 0..empty_len {
            let i = empty_buf[k];
            let s = self.score_cell(i);
            if s > best_score {
                best_score = s;
                best_buf[0] = i;
                best_len = 1;
            } else if s == best_score {
                best_buf[best_len] = i;
                best_len += 1;
            }
        }
        let pick = rand_range_u32(rng, 0, (best_len - 1) as u32) as usize;
        Some(best_buf[pick])
    }

    fn make_pet_move(&mut self, rng: &mut u32) {
        let mut best_move = self.find_best_move(rng);
        if best_move.is_none() {
            let total = self.board_size * self.board_size;
            for i in 0..total {
                if self.board[i] == EMPTY {
                    best_move = Some(i);
                    break;
                }
            }
        }

        match best_move {
            Some(m) => self.place_pet_mark(m),
            None => self.state = State::PlayerTurn,
        }
    }

    /// The pet's (or the other player's) mark goes in `m`.
    fn place_pet_mark(&mut self, m: usize) {
        {
            self.board[m] = PET;
            if let Some(li) = self.check_winner(PET) {
                self.winning_line = Some(li);
                self.state = State::PetWin;
                minigame::log_end(SceneId::TicTacToe, minigame::End::Lost, None, None);
                self.pet_score += 1.0;
                self.end_delay_timer = 0.0;
                self.character.set_pose(PoseId::LayingSideHappy);
                self.set_end_popup();
            } else if self.is_board_full() {
                self.resolve_draw();
            } else {
                self.state = State::PlayerTurn;
            }
        }
    }

    /// Returns whether a mark went down.
    fn player_place_mark(&mut self) -> bool {
        if self.board[self.cursor_pos] != EMPTY {
            return false;
        }
        self.board[self.cursor_pos] = PLAYER;
        if let Some(li) = self.check_winner(PLAYER) {
            self.winning_line = Some(li);
            self.state = State::PlayerWin;
            minigame::log_end(SceneId::TicTacToe, minigame::End::Won, None, None);
            self.player_score += 1.0;
            self.end_delay_timer = 0.0;
            self.character.set_pose(PoseId::LayingSideAnnoyed);
            self.set_end_popup();
        } else if self.is_board_full() {
            self.resolve_draw();
        } else {
            self.state = State::PetTurn;
            self.pet_think_timer = 0.0;
        }
        true
    }

    fn draw_board(&self, r: &mut Renderer) {
        let n = self.board_size as i32;
        let board_span = n * self.cell_size + (n - 1);
        for i in 1..n {
            let x = BOARD_OFFSET_X + i * (self.cell_size + 1) - 1;
            r.draw_line(
                Point::new(x, BOARD_OFFSET_Y),
                Point::new(x, BOARD_OFFSET_Y + board_span - 1),
            );
        }
        for i in 1..n {
            let y = BOARD_OFFSET_Y + i * (self.cell_size + 1) - 1;
            r.draw_line(
                Point::new(BOARD_OFFSET_X, y),
                Point::new(BOARD_OFFSET_X + board_span - 1, y),
            );
        }
    }

    fn draw_marks(&self, r: &mut Renderer) {
        let n = self.board_size;
        let (paw, radius) = match n {
            3 => (&PAW_LARGE1 as &Sprite, 7i32),
            4 => (&PAW_MED as &Sprite, 5i32),
            _ => (&PAW_SMALL1 as &Sprite, 4i32),
        };
        let half = self.cell_size / 2;

        for i in 0..n * n {
            if self.board[i] == EMPTY {
                continue;
            }
            let (cx, cy) = self.cell_to_pixel(i);
            if self.board[i] == PLAYER {
                r.draw_circle_outline(Point::new(cx + half, cy + half), radius);
            } else {
                let sx = cx + (self.cell_size - paw.width as i32) / 2;
                let sy = cy + (self.cell_size - paw.height as i32) / 2;
                r.draw_sprite(
                    paw,
                    Point::new(sx, sy),
                    SpriteOpts { transparent: true, ..Default::default() },
                );
            }
        }
    }

    fn draw_cursor(&self, r: &mut Renderer) {
        let (cx, cy) = self.cell_to_pixel(self.cursor_pos);
        let s = (self.cell_size - 2) as u32;
        r.draw_rect(Point::new(cx + 1, cy + 1), Size::new(s, s), false);
    }

    fn pet_had_longest(&self) -> heapless::String<32> {
        #[cfg(feature = "ble")]
        if let Some(v) = &self.versus {
            let mut out = heapless::String::new();
            let _ = out.push_str(v.named(t!("{name} had the\nlongest row")).as_str());
            return out;
        }
        let mut out = heapless::String::new();
        let _ = out.push_str(t!("Pet had the\nlongest row"));
        out
    }

    /// What the score column calls the other side.
    fn pet_label(&self) -> &str {
        #[cfg(feature = "ble")]
        if let Some(v) = &self.versus {
            return v.short_name(5);
        }
        t!("Pet")
    }

    fn draw_score(&self, r: &mut Renderer) {
        let score_x = 62;
        let mut buf: String<8> = String::new();
        r.draw_text(t!("You"), Point::new(score_x, 4));
        format_score(&mut buf, self.player_score);
        r.draw_text(buf.as_str(), Point::new(score_x, 12));
        r.draw_text(self.pet_label(), Point::new(score_x + 28, 4));
        buf.clear();
        format_score(&mut buf, self.pet_score);
        r.draw_text(buf.as_str(), Point::new(score_x + 28, 12));
    }

    fn draw_state_message(&self, r: &mut Renderer) {
        match self.state {
            State::PlayerWin | State::PetWin | State::Draw => {
                self.result_popup.draw(r, false);
            }
            State::PetTurn => {
                r.draw_text("...", Point::new(76, 20));
            }
            _ => {}
        }
    }

    /// The current game has been won, lost or drawn.
    fn round_over(&self) -> bool {
        matches!(self.state, State::PlayerWin | State::PetWin | State::Draw)
    }

    fn open_menu(&mut self) {
        self.menu_active = true;
        #[cfg(feature = "ble")]
        if self.versus() {
            self.options_menu.reset_to(VERSUS_ITEMS);
            return;
        }
        self.options_menu.reset_to(OPTIONS_ITEMS);
    }

    fn handle_menu(&mut self, ctx: &mut GameContext, buttons: &mut Buttons) -> Option<SceneId> {
        match self.options_menu.handle_input(buttons, false) {
            MenuResult::Continue => {}
            MenuResult::Closed => self.menu_active = false,
            MenuResult::Action(action) => {
                self.menu_active = false;
                match action {
                    TicTacToeAction::NewGame => {
                        // A finished game counts, as it does when A starts
                        // the next one. An abandoned one replays the round.
                        if self.round_over() {
                            self.round_number += 1;
                        }
                        self.start_game();
                    }
                    TicTacToeAction::Exit => return Some(minigame::exit_scene(ctx)),
                }
            }
        }
        None
    }
}

fn format_score(out: &mut String<8>, v: f32) {
    use core::fmt::Write as _;
    let whole = v as i32;
    if (v - whole as f32).abs() < 0.001 {
        let _ = write!(out, "{}", whole);
    } else {
        let _ = write!(out, "{}.5", whole);
    }
}

#[cfg(feature = "ble")]
impl TicTacToeScene {
    /// Opening: straight into a match the other player said yes to, or
    /// asking who to play on a playdate.
    fn enter_versus(&mut self, ctx: &mut GameContext) {
        self.versus = None;
        self.lobby = None;
        match ctx.versus.take() {
            Some(m) => self.start_versus(ctx, m),
            None => self.lobby = Lobby::offer(ctx, Game::TicTacToe),
        }
    }

    fn start_versus(&mut self, ctx: &GameContext, m: Match) {
        self.lobby = None;
        self.versus = Some(Versus::new(ctx, m));
        self.round_number = 0;
        self.player_score = 0.0;
        self.pet_score = 0.0;
        self.start_game();
    }

    /// The lobby and the match, before the rest of `update`. `Some` ends
    /// the frame there.
    fn update_versus(&mut self, ctx: &mut GameContext, buttons: &mut Buttons, dt: f32) -> Option<Option<SceneId>> {
        if let Some(lobby) = self.lobby.as_mut() {
            return match lobby.update(ctx, buttons, dt) {
                LobbyOut::Pending => Some(None),
                LobbyOut::Pet | LobbyOut::Cancel => {
                    self.lobby = None;
                    Some(None)
                }
                LobbyOut::Play(m) if m.game == Game::TicTacToe => {
                    self.start_versus(ctx, m);
                    Some(None)
                }
                LobbyOut::Play(m) => {
                    ctx.versus = Some(m);
                    Some(Some(m.game.scene()))
                }
                LobbyOut::Go(next) => Some(Some(next)),
            };
        }
        let v = self.versus.as_mut()?;
        if let Some(next) = v.poll(ctx, dt) {
            return Some(Some(next));
        }
        if v.peer_left() {
            return Some(v.after_left(ctx, buttons));
        }
        // Their moves on their turn; one that comes early (we're still
        // showing a pass, or the last round) waits for it.
        while self.state == State::PetTurn {
            let Some(msg) = self.versus.as_mut().and_then(Versus::next) else {
                break;
            };
            if let [MSG_MOVE, cell] = &msg[..] {
                let cell = *cell as usize;
                if cell < self.board_size * self.board_size && self.board[cell] == EMPTY {
                    self.place_pet_mark(cell);
                }
            }
        }
        let next = self.round_number + 1;
        let over = self.round_over();
        let v = self.versus.as_mut()?;
        if over && v.go(next) {
            self.round_number = next;
            self.start_game();
        }
        None
    }

    /// A on a finished round: ready for the next.
    fn ready_for_next(&mut self, ctx: &GameContext) {
        let next = self.round_number + 1;
        if let Some(v) = self.versus.as_mut() {
            v.ready(ctx, next);
        }
        self.set_end_popup();
    }

    fn send_move(&mut self, ctx: &GameContext, cell: usize) {
        if let Some(v) = self.versus.as_mut() {
            v.send(ctx, &[MSG_MOVE, cell as u8]);
        }
    }
}

impl Scene for TicTacToeScene {
    fn enter(&mut self, ctx: &mut GameContext) {
        self.round_number = 0;
        self.player_score = 0.0;
        self.pet_score = 0.0;
        self.start_game();
        #[cfg(feature = "ble")]
        self.enter_versus(ctx);
        #[cfg(not(feature = "ble"))]
        let _ = ctx;
    }

    fn exit(&mut self, ctx: &mut GameContext) {
        #[cfg(feature = "ble")]
        if let Some(v) = self.versus.as_mut() {
            v.leave(ctx);
        }
        let current_ended = self.round_over();
        let total_rounds = self.round_number + if current_ended { 1 } else { 0 };
        rewards(total_rounds as u32).apply(ctx);
    }

    fn update(
        &mut self,
        ctx: &mut GameContext,
        buttons: &mut Buttons,
        dt: f32,
    ) -> Option<SceneId> {
        #[cfg(feature = "ble")]
        if let Some(next) = self.update_versus(ctx, buttons, dt) {
            return next;
        }
        if self.menu_active {
            return self.handle_menu(ctx, buttons);
        }
        if buttons.was_just_pressed(Button::Menu2) {
            self.open_menu();
            return None;
        }

        if matches!(self.state, State::PlayerTurn | State::PetTurn) {
            let players_go = self.state == State::PlayerTurn;
            let pose = self.eyes.update(&mut ctx.rng, PoseId::LayingSideNeutral, players_go, dt);
            self.character.set_pose(pose);
        }
        self.character.animate(dt);

        if self.state == State::PetTurn && !self.versus() {
            self.pet_think_timer += dt;
            if self.pet_think_timer >= PET_THINK_DELAY {
                let mut rng = ctx.rng;
                self.make_pet_move(&mut rng);
                ctx.rng = rng;
                self.pet_think_timer = 0.0;
            }
        }

        if matches!(
            self.state,
            State::PlayerWin | State::PetWin | State::Draw
        ) {
            self.end_delay_timer += dt;
            if buttons.was_just_pressed(Button::A) && self.end_delay_timer >= END_DELAY {
                #[cfg(feature = "ble")]
                if self.versus() {
                    self.ready_for_next(ctx);
                    return None;
                }
                self.round_number += 1;
                self.start_game();
            }
            return None;
        }

        if self.state == State::PlayerTurn {
            let n = self.board_size;
            let row = self.cursor_pos / n;
            let col = self.cursor_pos % n;

            if buttons.was_just_pressed(Button::Up) && row > 0 {
                self.cursor_pos -= n;
            } else if buttons.was_just_pressed(Button::Down) && row < n - 1 {
                self.cursor_pos += n;
            } else if buttons.was_just_pressed(Button::Left) && col > 0 {
                self.cursor_pos -= 1;
            } else if buttons.was_just_pressed(Button::Right) && col < n - 1 {
                self.cursor_pos += 1;
            }

            if buttons.was_just_pressed(Button::A) {
                let cell = self.cursor_pos;
                if self.player_place_mark() {
                    #[cfg(feature = "ble")]
                    self.send_move(ctx, cell);
                    #[cfg(not(feature = "ble"))]
                    let _ = cell;
                }
            }
        }

        None
    }

    fn draw(&self, ctx: &GameContext, renderer: &mut Renderer, _dt_ms: u64) {
        #[cfg(feature = "ble")]
        if let Some(lobby) = &self.lobby {
            lobby.draw(renderer);
            return;
        }
        if self.menu_active {
            self.options_menu.draw(renderer);
            return;
        }
        self.draw_board(renderer);
        self.draw_marks(renderer);
        if self.state == State::PlayerTurn {
            self.draw_cursor(renderer);
        }
        self.draw_score(renderer);
        self.draw_state_message(renderer);
        self.character.draw(renderer, 0, ctx.accessory_worn);
        #[cfg(feature = "ble")]
        if let Some(v) = self.versus.as_ref().filter(|v| v.peer_left()) {
            v.draw_left(renderer);
        }
    }
}

/// Reward for a session of `rounds` rounds.
pub fn rewards(rounds: u32) -> Reward {
    if rounds == 0 {
        return Reward::none();
    }
    let scale = (rounds as f32 / 8.0).sqrt();
    Reward::new(&[
        (StatId::Sociability,  3.0 * scale),
        (StatId::Intelligence, 4.0 * scale),
        (StatId::Focus,        3.0 * scale),
        (StatId::Fulfillment,  3.0 * scale),
        (StatId::Loyalty,      1.0 * scale),
    ], 2 * rounds as i32)
}
