//! The scene every place the cat can be runs as: the home rooms and the
//! vacation spots. A [`Room`] says only what's its own (its size, its art
//! and whatever moves in it), and [`RoomScene`] does the rest on top of
//! [`LocationScene`].

use embedded_graphics::prelude::{Point, Size};

use super::vacation::{Rewards, Vacation};
use crate::{
    cold::draw_window_cold,
    context::GameContext,
    entities::window_rain::Glass,
    environment::{Layer, PARALLAX},
    gardening_ui::PlantSurface,
    input::Buttons,
    location_scene::{self, black_out_wall, LocationScene},
    render::Renderer,
    scene::{Scene, SceneId},
};

/// What makes a room this one.
pub trait Room {
    const SCENE_ID: SceneId;
    /// In pixels.
    const WORLD_WIDTH: i32;
    /// Where the cat starts, its feet on the floor.
    const START: Point;
    /// Where the player can put plants. Vacation spots have none.
    const PLANT_SURFACES: &'static [PlantSurface] = &[];
    /// Whether there's sky to see, overhead or through a window.
    const HAS_SKY: bool = true;
    /// The window in the back wall it's seen through, if it's a plain one.
    const WINDOW: Option<Window> = None;
    /// Where the two pets meet at the start of a playdate. Rooms with
    /// furniture over the usual spot move it.
    const VISIT_ANCHOR_X: i32 = location_scene::VISIT_ANCHOR_X;
    /// See [`crate::environment::Environment::set_background_parallax`].
    const BACKGROUND_PARALLAX: f32 = PARALLAX[Layer::Background as usize];
    /// For a vacation spot, what a full stay does for the cat.
    const VACATION: Option<Rewards> = None;

    fn new() -> Self;

    /// The cat has come in. `base` is ready, with the whole width to walk.
    fn enter(&mut self, _ctx: &mut GameContext, _base: &mut LocationScene) {}

    /// The cat is leaving: clear what `enter` and `tick` left in `ctx`.
    fn exit(&mut self, _ctx: &mut GameContext) {}

    /// Move on what's the room's own, after `base` has ticked. Every frame,
    /// also behind the big menu and with the screen off.
    fn tick(&mut self, _ctx: &mut GameContext, _base: &LocationScene, _dt: f32) {}

    /// Draw the room and the cat in it, over the sky.
    fn draw(&self, ctx: &GameContext, renderer: &mut Renderer, base: &LocationScene);
}

/// How far a window's outer outline is from its opening.
pub const FRAME: i32 = 4;

/// A window in the back wall: its opening, in the background layer's world.
pub struct Window {
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
    /// [`FRAME`], or less for a thinner frame below the opening.
    pub frame_below: i32,
    /// With a sill below the frame.
    pub sill: bool,
}

impl Window {
    /// Right after the sky, to black out everything outside the opening
    /// (tall sky sprites such as the balloon or plane included). Then the
    /// frame, and what the weather does to the glass.
    fn draw(&self, ctx: &GameContext, renderer: &mut Renderer, base: &LocationScene) {
        let x = self.x - base.environment.camera_offset(Layer::Background);
        let &Window { y, w, h, frame_below, sill, .. } = self;
        black_out_wall(renderer, x, y, w, h);
        // Inner outline, outer outline, and a filled sill.
        renderer.draw_rect(Point::new(x, y), Size::new(w as u32, h as u32), false);
        let outer = Size::new((w + 2 * FRAME) as u32, (h + FRAME + frame_below) as u32);
        renderer.draw_rect(Point::new(x - FRAME, y - FRAME), outer, false);
        if sill {
            renderer.draw_rect(Point::new(x - 6, y + h + frame_below), Size::new(w as u32 + 12, 3), true);
        }
        draw_window_cold(renderer, ctx.temperature, x, y, w, h);
        base.window_rain.draw(renderer, x + 1, y + 1);
    }
}

pub struct RoomScene<R: Room> {
    base: LocationScene,
    vacation: Option<Vacation>,
    room: R,
}

impl<R: Room> RoomScene<R> {
    pub fn new() -> Self {
        Self {
            base: LocationScene::new(R::WORLD_WIDTH, R::START),
            vacation: R::VACATION.map(Vacation::new),
            room: R::new(),
        }
    }

    fn tick(&mut self, ctx: &mut GameContext, dt: f32) {
        self.room.tick(ctx, &self.base, dt);
        if let Some(vacation) = &mut self.vacation {
            vacation.tick(ctx, dt);
        }
    }
}

impl<R: Room> Scene for RoomScene<R> {
    fn enter(&mut self, ctx: &mut GameContext) {
        // First: the base puts the pets and plants in place by these.
        self.base.visit_anchor_x = R::VISIT_ANCHOR_X;
        self.base.environment.set_background_parallax(R::BACKGROUND_PARALLAX);
        self.base.enter(ctx, R::SCENE_ID, R::PLANT_SURFACES);
        if let Some(w) = R::WINDOW {
            self.base.window_rain.set_glass(Glass::of_window(w.y, w.w, w.h));
        }
        self.room.enter(ctx, &mut self.base);
        if let Some(vacation) = &mut self.vacation {
            vacation.start(ctx);
        }
    }

    fn exit(&mut self, ctx: &mut GameContext) {
        self.base.exit(ctx);
        if let Some(vacation) = &self.vacation {
            vacation.end(ctx);
        }
        self.room.exit(ctx);
    }

    fn update(&mut self, ctx: &mut GameContext, buttons: &mut Buttons, dt: f32) -> Option<SceneId> {
        let next = self.base.update(ctx, buttons, dt);
        self.tick(ctx, dt);
        next
    }

    fn tick_background(&mut self, ctx: &mut GameContext, dt: f32) {
        self.base.tick_background(ctx, dt);
        self.tick(ctx, dt);
    }

    fn location_mut(&mut self) -> Option<&mut LocationScene> {
        Some(&mut self.base)
    }

    fn draw(&self, ctx: &GameContext, renderer: &mut Renderer, _dt_ms: u64) {
        if self.base.menu_active() {
            self.base.draw_menu(renderer);
            return;
        }
        if R::HAS_SKY {
            self.base.draw_sky(renderer, ctx);
        }
        if let Some(window) = R::WINDOW {
            window.draw(ctx, renderer, &self.base);
        }
        self.room.draw(ctx, renderer, &self.base);
        self.base.draw_overlay(ctx, renderer);
    }
}
