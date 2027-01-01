//! Snake minigame. Guide the cat to eat spots on a 32x16 grid.

use core::fmt::Write as _;
use crate::reward::Reward;

use embedded_graphics::prelude::{Point, Size};
use heapless::{String, Vec};
#[cfg(not(feature = "desktop"))]
use micromath::F32Ext;
use crate::t;

use crate::scenes::minigame;
use crate::ui::menu::{Menu, MenuItem, MenuResult};
use crate::{
    assets::minigame_assets::{CAT_THIN_DOWN, CAT_THIN_RIGHT, SPOT},
    context::{GameContext, StatId},
    input::{Button, Buttons},
    rand::xorshift32,
    render::{Renderer, SpriteOpts},
    scene::{Scene, SceneId},
};

const CELL: i32 = 4;
const GRID_W: i32 = 32; // 128 / CELL
const GRID_H: i32 = 16; // 64 / CELL
const TOTAL_CELLS: usize = (GRID_W * GRID_H) as usize; // 512

const SPEED: f32 = 6.0; // cells per second

/// The body slides along the path of cells behind the head. Places on it
/// are pixels back from the head; this is its front, just behind the head.
const BODY_FRONT: i32 = CELL;
/// This much of it is cut off a pixel clear of the head (round corners too).
/// Further back, the head passes over it.
const NECK: i32 = 3 * CELL;

const MAX_DIRT: usize = 64;

#[derive(Clone, Copy, PartialEq, Eq)]
enum State {
    Playing,
    Win,
    Lose,
}

#[derive(Clone, Copy)]
enum SnakeAction {
    NewGame,
    Exit,
}

const OPTIONS_ITEMS: &[MenuItem<SnakeAction>] = &[
    minigame::item(t!("New Game"), SnakeAction::NewGame),
    minigame::exit_item(SnakeAction::Exit),
];

pub struct SnakeScene {
    options_menu: Menu<SnakeAction>,
    menu_active: bool,
    state: State,
    snake: Vec<(u8, u8), TOTAL_CELLS>,
    occupied: [u8; TOTAL_CELLS],
    direction: (i8, i8),
    next_dir: (i8, i8),
    move_progress: f32,
    /// Ate on the last step: the tail stays put for this one.
    grew: bool,
    food: Option<(u8, u8)>,
    dirt: Vec<(u8, u8), MAX_DIRT>,
    score: i32,
    session_score: i32,
}

impl SnakeScene {
    pub fn new() -> Self {
        Self {
            options_menu: Menu::new(OPTIONS_ITEMS),
            menu_active: false,
            state: State::Playing,
            snake: Vec::new(),
            occupied: [0; TOTAL_CELLS],
            direction: (1, 0),
            next_dir: (1, 0),
            move_progress: 0.0,
            grew: false,
            food: None,
            dirt: Vec::new(),
            score: 0,
            session_score: 0,
        }
    }

    fn generate_dirt(&mut self, rng: &mut u32) {
        const W: i32 = 128;
        const H: i32 = 64;
        const EDGE: i32 = 13;

        self.dirt.clear();
        let zones = 4 + (xorshift32(rng) % 4) as i32; // 4..=7
        for _ in 0..zones {
            let edge = xorshift32(rng) % 4;
            let (cx, cy) = match edge {
                0 => (
                    4 + (xorshift32(rng) % (W - 8) as u32) as i32, // 4..=W-5
                    1 + (xorshift32(rng) % EDGE as u32) as i32,    // 1..=EDGE
                ),
                1 => (
                    4 + (xorshift32(rng) % (W - 8) as u32) as i32,
                    (H - EDGE - 1) + (xorshift32(rng) % EDGE as u32) as i32, // H-EDGE-1..=H-2
                ),
                2 => (
                    1 + (xorshift32(rng) % EDGE as u32) as i32,
                    4 + (xorshift32(rng) % (H - 8) as u32) as i32,
                ),
                _ => (
                    (W - EDGE - 1) + (xorshift32(rng) % EDGE as u32) as i32,
                    4 + (xorshift32(rng) % (H - 8) as u32) as i32,
                ),
            };
            let mut placed = 0;
            let mut attempts = 0;
            // Re-roll the target each loop iteration.
            while placed < 2 + (xorshift32(rng) % 5) as i32 && attempts < 20 {
                attempts += 1;
                let dx = (xorshift32(rng) % 9) as i32 - 4;
                let dy = (xorshift32(rng) % 9) as i32 - 4;
                let px = (cx + dx).clamp(0, W - 1) as u8;
                let py = (cy + dy).clamp(0, H - 1) as u8;
                let too_close = self.dirt.iter().any(|&(ex, ey)| {
                    (px as i32 - ex as i32).abs() <= 2 && (py as i32 - ey as i32).abs() <= 2
                });
                if !too_close {
                    if self.dirt.push((px, py)).is_err() {
                        return;
                    }
                    placed += 1;
                }
            }
        }
    }

    fn init_game(&mut self, rng: &mut u32) {
        minigame::log_new(SceneId::Snake);
        // Accumulate score from the run that just ended before resetting.
        self.session_score += self.score;
        self.generate_dirt(rng);

        let mid_x = (GRID_W / 2) as u8;
        let mid_y = (GRID_H / 2) as u8;
        self.snake.clear();
        let _ = self.snake.push((mid_x, mid_y));
        let _ = self.snake.push((mid_x - 1, mid_y));
        let _ = self.snake.push((mid_x - 2, mid_y));

        for cell in self.occupied.iter_mut() {
            *cell = 0;
        }
        for &(x, y) in &self.snake {
            self.occupied[y as usize * GRID_W as usize + x as usize] = 1;
        }

        self.direction = (1, 0);
        self.next_dir = (1, 0);
        self.move_progress = 0.0;
        self.grew = false;
        self.food = None;
        self.place_food(rng);
        self.score = 0;
        self.state = State::Playing;
    }

    fn place_food(&mut self, rng: &mut u32) {
        let empty_count = TOTAL_CELLS - self.snake.len();
        if empty_count == 0 {
            self.food = None;
            return;
        }
        let mut k = xorshift32(rng) % empty_count as u32;
        for i in 0..TOTAL_CELLS {
            if self.occupied[i] == 0 {
                if k == 0 {
                    let gx = (i as i32 % GRID_W) as u8;
                    let gy = (i as i32 / GRID_W) as u8;
                    self.food = Some((gx, gy));
                    return;
                }
                k -= 1;
            }
        }
    }

    /// The head arrives in the cell it was moving into, and only then turns.
    fn step(&mut self, rng: &mut u32) {
        let (dx, dy) = self.direction;
        self.direction = self.next_dir;
        let (hx, hy) = self.snake[0];
        let nx = (hx as i32 + dx as i32).rem_euclid(GRID_W) as u8;
        let ny = (hy as i32 + dy as i32).rem_euclid(GRID_H) as u8;
        let idx = ny as usize * GRID_W as usize + nx as usize;

        // The tail has just left the last cell, so that one's free.
        if self.occupied[idx] != 0 && self.snake.last() != Some(&(nx, ny)) {
            self.state = State::Lose;
            return;
        }

        self.grew = self.food == Some((nx, ny));
        if !self.grew {
            if let Some((tx, ty)) = self.snake.pop() {
                self.occupied[ty as usize * GRID_W as usize + tx as usize] = 0;
            }
        }
        if self.snake.insert(0, (nx, ny)).is_err() {
            return;
        }
        self.occupied[idx] = 1;

        if self.grew {
            self.score += 1;
            if self.snake.len() == TOTAL_CELLS {
                self.state = State::Win;
                self.food = None;
                return;
            }
            self.place_food(rng);
        }
    }

    fn apply_rewards(&self, ctx: &mut GameContext) {
        rewards((self.session_score + self.score) as i32).apply(ctx);
    }

    /// Pixels the head has moved on from its cell.
    fn head_px(&self) -> i32 {
        (self.move_progress * CELL as f32) as i32
    }

    /// Top left of the cell-sized piece of body `back` pixels behind the
    /// head, and whether it's going sideways there. At least `head_px` back.
    fn body_at(&self, back: i32) -> (Point, bool) {
        let along = back - self.head_px();
        let last = self.snake.len() - 1;
        let i = ((along / CELL) as usize).min(last);
        let px = along % CELL;
        // Between two cells, or in one and about to go on to the next.
        let (from, to) = if px > 0 { (i, (i + 1).min(last)) } else { (i.max(1) - 1, i.max(1)) };
        let ((ax, ay), (bx, by)) = (self.snake[from], self.snake[to]);
        // One cell from `from` to `to`, maybe across the edge.
        let unit = |a: u8, b: u8, size: i32| match (b as i32 - a as i32).rem_euclid(size) {
            0 => 0,
            1 => 1,
            _ => -1,
        };
        let (dx, dy) = (unit(ax, bx, GRID_W), unit(ay, by, GRID_H));
        let (cx, cy) = self.snake[i];
        (Point::new(cx as i32 * CELL + dx * px, cy as i32 * CELL + dy * px), dx != 0)
    }

    /// The pieces of body from `from` up to `to` pixels behind the head,
    /// narrowing to the tail at its end.
    fn draw_body(&self, renderer: &mut Renderer, from: i32, to: i32) {
        if self.snake.len() < 2 {
            return;
        }
        // The end of the tail keeps its distance, except when growing.
        let cells = self.snake.len() as i32 - 1;
        let end = if self.grew { (cells - 1) * CELL + self.head_px() } else { cells * CELL };
        let mut piece = |back: i32| {
            if (from..to).contains(&back) && back <= end - CELL {
                let (at, _) = self.body_at(back);
                each_wrapped(at, CELL, CELL, |p| renderer.draw_rect(p, Size::new(CELL as u32, CELL as u32), true));
            }
        };
        piece(BODY_FRONT);
        for i in 1..=cells {
            piece(i * CELL + self.head_px());
        }
        piece(end - CELL);
        if (from..to).contains(&end) {
            let (at, sideways) = self.body_at(end);
            let (at, w, h) = if sideways { (at + Point::new(0, 1), CELL, 2) } else { (at + Point::new(1, 0), 2, CELL) };
            each_wrapped(at, w, h, |p| renderer.draw_rect(p, Size::new(w as u32, h as u32), true));
        }
    }

    /// The head and the body behind it.
    fn draw_cat(&self, renderer: &mut Renderer) {
        let (hx, hy) = self.snake[0];
        let (dx, dy) = self.direction;
        let prog = self.head_px();

        // Per-direction head draw params.
        // (data, w, h, mirror_h, mirror_v, ox, oy)
        let (data, w, h, mh, mv, ox, oy): (&[u8], u16, u16, bool, bool, i32, i32) = match (dx, dy) {
            (0, 1)  => (CAT_THIN_DOWN,  6, 8, false, false, -1, -2), // down
            (0, -1) => (CAT_THIN_DOWN,  6, 8, false, true,  -1, -2), // up
            (1, 0)  => (CAT_THIN_RIGHT, 8, 6, false, false, -2, -1), // right
            _       => (CAT_THIN_RIGHT, 8, 6, true,  false, -2, -1), // left
        };
        let at = Point::new(
            hx as i32 * CELL + dx as i32 * prog + ox,
            hy as i32 * CELL + dy as i32 * prog + oy,
        );

        self.draw_body(renderer, 0, NECK);
        let (gap_w, gap_h) = (w as i32 + 2, h as i32 + 2);
        each_wrapped(at - Point::new(1, 1), gap_w, gap_h, |p| {
            renderer.fill_rect_off(p, Size::new(gap_w as u32, gap_h as u32));
        });
        self.draw_body(renderer, NECK, i32::MAX);
        self.draw_food(renderer);
        let opts = SpriteOpts { transparent: true, mirror_h: mh, mirror_v: mv, ..Default::default() };
        each_wrapped(at, w as i32, h as i32, |p| renderer.draw_sprite_raw(data, w, h, p, opts));
    }

    fn draw_food(&self, renderer: &mut Renderer) {
        if let Some((fx, fy)) = self.food {
            renderer.draw_sprite(
                &SPOT,
                Point::new(fx as i32 * CELL, fy as i32 * CELL),
                SpriteOpts { transparent: true, ..Default::default() },
            );
        }
    }

    fn open_menu(&mut self) {
        self.menu_active = true;
        self.options_menu.reset_to(OPTIONS_ITEMS);
    }

    fn handle_menu(&mut self, ctx: &mut GameContext, buttons: &mut Buttons) -> Option<SceneId> {
        match self.options_menu.handle_input(buttons, false) {
            MenuResult::Continue => {}
            MenuResult::Closed => self.menu_active = false,
            MenuResult::Action(action) => {
                self.menu_active = false;
                let mut rng = ctx.rng;
                match action {
                    // Banks the score of the run being replaced.
                    SnakeAction::NewGame => self.init_game(&mut rng),
                    SnakeAction::Exit => return Some(minigame::exit_scene(ctx)),
                }
                ctx.rng = rng;
            }
        }
        None
    }
}

impl Scene for SnakeScene {
    fn enter(&mut self, ctx: &mut GameContext) {
        self.session_score = 0;
        self.score = 0;
        let mut rng = ctx.rng;
        self.init_game(&mut rng);
        ctx.rng = rng;
    }

    fn exit(&mut self, ctx: &mut GameContext) {
        self.apply_rewards(ctx);
    }

    fn update(
        &mut self,
        ctx: &mut GameContext,
        buttons: &mut Buttons,
        dt: f32,
    ) -> Option<SceneId> {
        if self.menu_active {
            return self.handle_menu(ctx, buttons);
        }
        if buttons.was_just_pressed(Button::Menu2) {
            self.open_menu();
            return None;
        }

        let (dx, dy) = self.direction;
        if buttons.was_just_pressed(Button::Up) && dy == 0 {
            self.next_dir = (0, -1);
        } else if buttons.was_just_pressed(Button::Down) && dy == 0 {
            self.next_dir = (0, 1);
        } else if buttons.was_just_pressed(Button::Left) && dx == 0 {
            self.next_dir = (-1, 0);
        } else if buttons.was_just_pressed(Button::Right) && dx == 0 {
            self.next_dir = (1, 0);
        }

        if buttons.was_just_pressed(Button::A) && self.state != State::Playing {
            let mut rng = ctx.rng;
            self.init_game(&mut rng);
            ctx.rng = rng;
        }

        if self.state != State::Playing {
            return None;
        }

        self.move_progress += SPEED * dt;
        let mut rng = ctx.rng;
        while self.move_progress >= 1.0 {
            self.move_progress -= 1.0;
            self.step(&mut rng);
            if self.score > ctx.snake_high_score {
                ctx.snake_high_score = self.score;
            }
            if self.state != State::Playing {
                let end = if self.state == State::Win { minigame::End::Won } else { minigame::End::Lost };
                minigame::log_end(SceneId::Snake, end, Some(self.score as u32), Some(ctx.snake_high_score as u32));
                break;
            }
        }
        ctx.rng = rng;

        None
    }

    fn draw(&self, _ctx: &GameContext, renderer: &mut Renderer, _dt_ms: u64) {
        if self.menu_active {
            self.options_menu.draw(renderer);
            return;
        }
        match self.state {
            State::Win => {
                renderer.draw_text(t!("YOU WIN!"), Point::new(32, 16));
                let mut s: String<16> = String::new();
                let _ = write!(s, "SCORE:{}", self.score);
                renderer.draw_text(&s, Point::new(28, 30));
                renderer.draw_text(t!("A: RETRY"), Point::new(32, 44));
                return;
            }
            State::Lose => {
                renderer.draw_text(t!("GAME OVER"), Point::new(28, 16));
                let mut s: String<16> = String::new();
                let _ = write!(s, "SCORE:{}", self.score);
                renderer.draw_text(&s, Point::new(28, 30));
                renderer.draw_text(t!("A: RETRY"), Point::new(32, 44));
                return;
            }
            State::Playing => {}
        }

        // Dirt pixels.
        for &(px, py) in &self.dirt {
            renderer.draw_rect(
                Point::new(px as i32, py as i32),
                Size::new(1, 1),
                true,
            );
        }

        if !self.snake.is_empty() {
            self.draw_cat(renderer);
        }
    }
}

/// Draw something `w` by `h` with its top left at `at`, and again wherever it
/// sticks out past an edge of the screen and comes in at the opposite one.
fn each_wrapped(at: Point, w: i32, h: i32, mut draw: impl FnMut(Point)) {
    const SCREEN: (i32, i32) = (GRID_W * CELL, GRID_H * CELL);
    for dx in [-SCREEN.0, 0, SCREEN.0] {
        for dy in [-SCREEN.1, 0, SCREEN.1] {
            let p = at + Point::new(dx, dy);
            if p.x < SCREEN.0 && p.y < SCREEN.1 && p.x + w > 0 && p.y + h > 0 {
                draw(p);
            }
        }
    }
}

/// Reward for a session scoring `score` points.
pub fn rewards(score: i32) -> Reward {
    if score <= 0 {
        return Reward::none();
    }
    let progress = (score as f32 / 50.0).sqrt();
    Reward::new(&[
        (StatId::Focus,       5.0 * progress),
        (StatId::Playfulness, 4.0 * progress),
        (StatId::Fitness,     5.0 * progress),
        (StatId::Sociability, 3.0 * progress + 0.5),
        (StatId::Loyalty,     0.5 * progress),
    ], (5.0 * progress) as i32)
}
