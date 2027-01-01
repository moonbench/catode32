//! The bathroom: a sink under a mirror, a bath under a curtained window, and
//! the cat's litterbox at the far right (see [`crate::litterbox`]).

use embedded_graphics::prelude::{Point, Size};
#[cfg(not(feature = "desktop"))]
use micromath::F32Ext;

use crate::{
    assets::{
        bathroom::{
            draw_bathtub, draw_wall_shelf, BASIN, BATHROOM_CABINET, BATHTUB_W, CABINET_DOORS, CURTAIN, LITTERBOX,
            SHELF_BOTTLE, SHELF_BOTTLES, SHELF_BOWL, SHELF_JARS, TOWEL_RACK, VANITY_ITEMS,
        },
        effects::SWEAT,
        furniture::{draw_cat_portrait, BASKET, FAUCET, FRIDGE_PHOTO},
        icons::{EXCLAIM, EXCLAIM_H, EXCLAIM_W},
        items::BOX_SMALL_1,
    },
    behavior::BehaviorId,
    cold::draw_window_cold,
    context::GameContext,
    entities::window_rain::Glass,
    environment::Layer,
    gardening_ui::PlantSurface,
    input::Buttons,
    litterbox::FULL_STAGE,
    location_scene::{draw_window_cutout_no_sill, LocationScene},
    plant_system::PlantLayer,
    render::{Renderer, Sprite, SpriteOpts},
    scene::{Scene, SceneId},
    ui::burst::{BurstEffect, DEFAULT_STYLE},
    visit_world::shown_litterbox_stage,
};

const PLANT_SURFACES: &[PlantSurface] = &[
    // The floor right of the litterbox. Before the rest of the floor, so that
    // stranded plants (`rehome_stranded_plants`) go to the bigger part.
    PlantSurface { y_snap: 63, layer: PlantLayer::Foreground, x_min: LITTERBOX_X + LITTERBOX.width as i32 + 2, x_max: WORLD_WIDTH - 12 },
    // The floor, up to the litterbox.
    PlantSurface { y_snap: 63, layer: PlantLayer::Foreground, x_min: 0, x_max: LITTERBOX_X - 18 },
    PlantSurface { y_snap: SHELF_Y, layer: PlantLayer::Background, x_min: LEFT_SHELF_X, x_max: LEFT_SHELF_X + LEFT_SHELF_W - 14 },
    PlantSurface { y_snap: SHELF_Y, layer: PlantLayer::Background, x_min: RIGHT_SHELF_X, x_max: RIGHT_SHELF_X + RIGHT_SHELF_W - 14 },
    // Window sill.
    PlantSurface { y_snap: SILL_Y - 1, layer: PlantLayer::Background, x_min: WINDOW_X - 5, x_max: WINDOW_X + WINDOW_W - 6 },
    // Top of the right cabinet.
    PlantSurface { y_snap: CABINET_Y, layer: PlantLayer::Background, x_min: CABINET_X, x_max: CABINET_X + 32 },
];

/// Faster than other rooms' 0.3, so that the bathmats and the litterbox drift
/// less against the back wall as the room pans.
const BACKGROUND_PARALLAX: f32 = 0.5;
/// Nearly everything is on the background layer, which pans across world x
/// 0..278.
pub(crate) const WORLD_WIDTH: i32 = 428;
/// Just left of the litterbox, which shows at the edge of the screen.
const CHAR_WORLD_X: i32 = LITTERBOX_X - 48;
const CHAR_WORLD_Y: i32 = 64;
/// Pets on a playdate meet in front of the bath, with room on both sides.
const VISIT_ANCHOR_X: i32 = 212;

/// The row where the back wall meets the floor.
const WALL_FOOT_Y: i32 = 59;

// The back wall, left to right.
const SHELF_Y: i32 = 25;
const LEFT_SHELF_X: i32 = 0;
const LEFT_SHELF_W: i32 = 36;
const HAMPER_X: i32 = 14;
const HAMPER_Y: i32 = 41;
const MIRROR_X: i32 = 39;
/// The mirror runs off the top of the screen, like the window.
const MIRROR_Y: i32 = -4;
const MIRROR_W: i32 = 53;
const MIRROR_H: i32 = 21;
const CABINET_Y: i32 = 29;
/// The cabinet under the sink.
const VANITY_X: i32 = 42;
const BATHTUB_X: i32 = 95;
const BATHTUB_Y: i32 = 32;
const WINDOW_W: i32 = 42;
const WINDOW_H: i32 = 34;
const WINDOW_X: i32 = BATHTUB_X + 21;
const WINDOW_Y: i32 = -10;
const SILL_Y: i32 = WINDOW_Y + WINDOW_H + 4;
const CABINET_X: i32 = 183;
const RIGHT_SHELF_X: i32 = 233;
const RIGHT_SHELF_W: i32 = 43;

// Bathmats on the midground, in front of the sink and the bath when those
// are in the middle of the screen.
const MAT_XS: [i32; 2] = [49, 137];
const MAT_W: i32 = 32;
const MAT_Y: i32 = 61;

/// The litterbox stands on the cat's floor, a little way in from the right
/// end of the room.
const LITTERBOX_X: i32 = WORLD_WIDTH - LITTERBOX.width as i32 - 54;
const LITTERBOX_Y: i32 = 64 - LITTERBOX.height as i32;
const LITTERBOX_MID: i32 = LITTERBOX_X + LITTERBOX.width as i32 / 2;

/// Glints on the mirror's glass: where each diagonal starts (its top right,
/// from the glass's top left) and how long it is.
const GLINTS: [(i32, i32, i32); 5] = [(6, 1, 3), (8, 4, 4), (38, 1, 8), (42, 3, 7), (34, 11, 2)];
/// Glints drift around a loop a bit wider than the glass.
const GLINT_LOOP: i32 = 56;

/// Wavy lines over a used litterbox, for none up to three of them: x from
/// its left edge, height above it, and how many frames ahead each is.
const STINK: [&[(i32, i32, usize)]; 4] =
    [&[], &[(20, 9, 2)], &[(10, 9, 0), (30, 9, 4)], &[(5, 9, 0), (20, 13, 2), (35, 9, 4)]];
/// The same speed as over a sick cat.
const STINK_FPS: f32 = 2.0;
/// The `!` over a full one: its foot's height above the litterbox, clear of
/// the lines, and how far it bounces up from there.
const FULL_EXCLAIM_UP: i32 = 15;
const FULL_EXCLAIM_BOUNCE: f32 = 4.0;

pub struct BathroomScene {
    base: LocationScene,
    stink_t: f32,
    /// How used the litterbox was last frame, to sparkle when it's emptied.
    uses: u8,
    sparkle: BurstEffect,
}

impl BathroomScene {
    pub fn new() -> Self {
        let mut base = LocationScene::new(WORLD_WIDTH, Point::new(CHAR_WORLD_X, CHAR_WORLD_Y));
        base.environment.set_background_parallax(BACKGROUND_PARALLAX);
        base.visit_anchor_x = VISIT_ANCHOR_X;
        Self { base, stink_t: 0.0, uses: 0, sparkle: BurstEffect::new() }
    }

    fn tick_litterbox(&mut self, ctx: &mut GameContext, dt: f32) {
        self.stink_t = (self.stink_t + dt * STINK_FPS) % SWEAT.frames.len() as f32;
        self.sparkle.update(dt);
        if ctx.litterbox.uses < self.uses {
            self.sparkle.trigger_with(&mut ctx.rng, 8, DEFAULT_STYLE, -24.0, 24.0, -14.0, 6.0, 0.15);
        }
        self.uses = ctx.litterbox.uses;
    }

    fn draw_window(&self, ctx: &GameContext, renderer: &mut Renderer, bg: i32) {
        let x = WINDOW_X - bg;
        draw_window_cutout_no_sill(renderer, x, WINDOW_Y, WINDOW_W, WINDOW_H);
        draw_window_cold(renderer, ctx.temperature, x, WINDOW_Y, WINDOW_W, WINDOW_H);
        self.base.window_rain.draw(renderer, x + 1, WINDOW_Y + 1);
        renderer.draw_rect(Point::new(x - 6, SILL_Y), Size::new(WINDOW_W as u32 + 12, 2), true);
        let left = SpriteOpts { mirror_h: true, ..SpriteOpts::default() };
        renderer.draw_sprite(&CURTAIN, Point::new(x - 9, 0), left);
        renderer.draw_sprite(&CURTAIN, Point::new(x + 34, 0), SpriteOpts::default());
    }

    fn draw_mirror(renderer: &mut Renderer, bg: i32) {
        let x = MIRROR_X - bg;
        let (w, h) = (MIRROR_W as u32, MIRROR_H as u32);
        renderer.draw_rect(Point::new(x, MIRROR_Y), Size::new(w, h), false);
        renderer.draw_rect(Point::new(x + 2, MIRROR_Y + 2), Size::new(w - 4, h - 4), false);
        // Faster than the wall scrolls, so that on screen the glints slide the
        // other way to everything else as you pan.
        let drift = bg * 7 / 5;
        for (gx, gy, len) in GLINTS {
            for i in 0..len {
                let dx = (gx - i + drift).rem_euclid(GLINT_LOOP);
                if dx < MIRROR_W - 6 {
                    renderer.draw_pixel(Point::new(x + 3 + dx, gy + i), true);
                }
            }
        }
    }

    fn draw_back_wall(&self, renderer: &mut Renderer, bg: i32) {
        let mut put = |s: &'static Sprite, x: i32, y: i32| {
            renderer.draw_sprite(s, Point::new(x - bg, y), SpriteOpts::default());
        };
        put(&BASKET, HAMPER_X, HAMPER_Y);
        // The sink: the basin hides the foot of its tap.
        put(&BATHROOM_CABINET, VANITY_X, CABINET_Y);
        put(&VANITY_ITEMS, VANITY_X + 7, CABINET_Y + 16);
        put(&TOWEL_RACK, VANITY_X + 44, CABINET_Y + 8);
        put(&FAUCET, VANITY_X + 14, 6);
        put(&BASIN, VANITY_X + 5, CABINET_Y - BASIN.height as i32);
        // The cupboard, with a box on top.
        put(&BATHROOM_CABINET, CABINET_X, CABINET_Y);
        put(&CABINET_DOORS, CABINET_X + 16, CABINET_Y + 15);
        put(&BOX_SMALL_1, CABINET_X + 32, CABINET_Y - BOX_SMALL_1.height as i32);
        // Things on the shelves.
        let mut on_shelf = |s: &'static Sprite, x: i32| put(s, x, SHELF_Y - s.height as i32);
        on_shelf(&SHELF_BOWL, LEFT_SHELF_X + 6);
        on_shelf(&SHELF_BOTTLES, LEFT_SHELF_X + 22);
        on_shelf(&SHELF_JARS, RIGHT_SHELF_X + 5);
        on_shelf(&SHELF_BOTTLE, RIGHT_SHELF_X + 35);

        draw_wall_shelf(renderer, LEFT_SHELF_X - bg, SHELF_Y, LEFT_SHELF_W);
        draw_wall_shelf(renderer, RIGHT_SHELF_X - bg, SHELF_Y, RIGHT_SHELF_W);
        draw_bathtub(renderer, BATHTUB_X - bg, BATHTUB_Y);

        // Cat pictures over the cupboard: the big one framed, the small one
        // the fridge's, without its magnets (its top row).
        let x = CABINET_X + 3 - bg;
        draw_cat_portrait(renderer, x, 0);
        let (photo, w, h) = (&FRIDGE_PHOTO.frames[0][2..], FRIDGE_PHOTO.width, FRIDGE_PHOTO.height - 1);
        renderer.draw_sprite_raw(photo, w, h, Point::new(x + 25, 2), SpriteOpts::default());
    }

    fn draw_litterbox(&self, renderer: &mut Renderer) {
        let x = LITTERBOX_X - self.base.environment.camera_offset(Layer::Foreground);
        renderer.draw_sprite(&LITTERBOX, Point::new(x, LITTERBOX_Y), SpriteOpts::default());
    }

    fn draw_stink(&self, ctx: &GameContext, renderer: &mut Renderer) {
        let x = LITTERBOX_X - self.base.environment.camera_offset(Layer::Foreground);
        let stage = shown_litterbox_stage(ctx);
        for &(dx, up, ahead) in STINK[(stage as usize).min(STINK.len() - 1)] {
            let frame = (self.stink_t as usize + ahead) % SWEAT.frames.len();
            let opts = SpriteOpts { frame, ..SpriteOpts::default() };
            renderer.draw_sprite(&SWEAT, Point::new(x + dx, LITTERBOX_Y - up), opts);
        }
        if stage >= FULL_STAGE {
            // A bounce every two frames of the lines, which loop after six.
            let hop = (self.stink_t * core::f32::consts::FRAC_PI_2).sin().abs() * FULL_EXCLAIM_BOUNCE;
            let at = Point::new(
                x + (LITTERBOX.width as i32 - EXCLAIM_W as i32) / 2,
                LITTERBOX_Y - FULL_EXCLAIM_UP - EXCLAIM_H as i32 - hop as i32,
            );
            // Blacked out all round, to stand out from the cupboard.
            let mask = SpriteOpts { transparent_color: true, invert: true, ..SpriteOpts::default() };
            for (dx, dy) in [(-1, 0), (1, 0), (0, -1), (0, 1)] {
                renderer.draw_sprite_raw(EXCLAIM, EXCLAIM_W, EXCLAIM_H, at + Point::new(dx, dy), mask);
            }
            renderer.draw_sprite_raw(EXCLAIM, EXCLAIM_W, EXCLAIM_H, at, SpriteOpts::default());
        }
    }
}

const _: () = assert!(BATHTUB_X + BATHTUB_W < CABINET_X);

impl Scene for BathroomScene {
    fn enter(&mut self, ctx: &mut GameContext) {
        self.base.enter(ctx, SceneId::Bathroom, PLANT_SURFACES);
        self.base.window_rain.set_glass(Glass::of_window(WINDOW_Y, WINDOW_W, WINDOW_H));
        ctx.litterbox_x = Some(LITTERBOX_MID);
        self.uses = ctx.litterbox.uses;
    }

    fn exit(&mut self, ctx: &mut GameContext) {
        self.base.exit(ctx);
        ctx.litterbox_x = None;
        ctx.in_litterbox = false;
    }

    fn update(&mut self, ctx: &mut GameContext, buttons: &mut Buttons, dt: f32) -> Option<SceneId> {
        let next = self.base.update(ctx, buttons, dt);
        self.tick_litterbox(ctx, dt);
        next
    }

    fn tick_background(&mut self, ctx: &mut GameContext, dt: f32) {
        self.base.tick_background(ctx, dt);
        self.tick_litterbox(ctx, dt);
    }

    fn mark_behavior_almost_done(&mut self, ctx: &mut GameContext) {
        self.base.mark_behavior_almost_done(ctx);
    }

    fn location_mut(&mut self) -> Option<&mut LocationScene> {
        Some(&mut self.base)
    }

    fn draw(&self, ctx: &GameContext, renderer: &mut Renderer, _dt_ms: u64) {
        if self.base.menu_active() {
            self.base.draw_menu(renderer);
            return;
        }
        let bg = self.base.environment.camera_offset(Layer::Background);
        self.base.draw_sky(renderer, ctx);
        self.draw_window(ctx, renderer, bg);
        for x in (bg % 2..128).step_by(2) {
            renderer.draw_pixel(Point::new(x, WALL_FOOT_Y), true);
        }
        Self::draw_mirror(renderer, bg);
        self.draw_back_wall(renderer, bg);
        self.base.draw_plants(ctx, renderer, PlantLayer::Background);

        let mg = self.base.environment.camera_offset(Layer::Midground);
        for mat in MAT_XS {
            for i in 0..MAT_W {
                renderer.draw_pixel(Point::new(mat - mg + i, MAT_Y + 1 - i % 2), true);
            }
        }
        self.base.draw_plants(ctx, renderer, PlantLayer::Midground);

        // The cat walks in front of the litterbox, and sits down in it.
        let inside = ctx.in_litterbox && self.base.current_behavior_id() == BehaviorId::Litterbox;
        self.draw_stink(ctx, renderer);
        if !inside {
            self.draw_litterbox(renderer);
        }
        self.base.draw_plants(ctx, renderer, PlantLayer::Foreground);
        self.base.draw_character(renderer, ctx);
        if inside {
            self.draw_litterbox(renderer);
        }
        let fg = self.base.environment.camera_offset(Layer::Foreground);
        self.sparkle.draw(renderer, Point::new(LITTERBOX_MID - fg, LITTERBOX_Y));
        self.base.draw_overlay(ctx, renderer);
    }
}
