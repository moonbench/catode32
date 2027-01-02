use embedded_graphics::prelude::{Point, Size};

use crate::{
    assets::{
        furniture::{draw_trashcan, CARDBOARD_BOX, TOOLBOX},
        nature::COBWEB,
    },
    context::GameContext,
    entities::{
        dust::DustBeam,
        spider::{self, Spider},
    },
    environment::Layer,
    gardening_ui::PlantSurface,
    location_scene::LocationScene,
    plant_system::PlantLayer,
    render::{Renderer, SpriteOpts},
    scene::SceneId,
    scenes::room::{Room, RoomScene, Window, FRAME},
    sky::sky_light_now,
};

const PLANT_SURFACES: &[PlantSurface] = &[
    PlantSurface { y_snap: 63, layer: PlantLayer::Foreground, x_min: 0, x_max: WORLD_WIDTH - 12 },
    // Workbench top.
    PlantSurface { y_snap: BENCH_TOP_Y, layer: PlantLayer::Background, x_min: BENCH_X_START + 2, x_max: BENCH_X_END - 14 },
];

pub(crate) const WORLD_WIDTH: i32 = 256;
const CHAR_WORLD_X: i32 = 64;
const CHAR_WORLD_Y: i32 = 64;

// Each layer stands on its own floor line, higher up the further back it
// is, so the depth reads as you pan. The window, workbench, toolbox and bins
// are on the back wall (background layer); the boxes stand in front of it on the
// midground, and slide across the bench and bins as you pan right.
const MIDGROUND_FLOOR: i32 = 60;
const BACKGROUND_FLOOR: i32 = 56;

// Window opening above the bench, as wide as the living room's and running
// off the top of the screen the same way, but shorter and with no sill: a
// garage window set high in the wall.
const WINDOW_WORLD_X: i32 = 40;
const WINDOW_Y: i32 = -10;
const WINDOW_W: i32 = 56;
const WINDOW_H: i32 = 30;

/// The workbench: lower than the kitchen counter (top at 24), under the
/// window.
const BENCH_X_START: i32 = 18;
const BENCH_X_END: i32 = 118;
const BENCH_TOP_Y: i32 = 36;
const BENCH_TOP_H: i32 = 3;
const BENCH_SHELF_Y: i32 = 50;
const BENCH_LEG_W: i32 = 2;
const BENCH_LEGS: [i32; 3] = [BENCH_X_START + 3, (BENCH_X_START + BENCH_X_END) / 2, BENCH_X_END - 3 - BENCH_LEG_W];

/// Toolbox against the left end of the back wall, just left of the bench,
/// with a cardboard box on top. The box hangs off the left edge, the right
/// side of its body (column 25 of the sprite) in line with the toolbox's.
const TOOLBOX_X: i32 = 0;
const TOOLBOX_BOX_X: i32 = TOOLBOX_X + 16 - 25;
/// Two bins side by side, just right of the bench. The background only pans
/// across world x 0..165, so they fit with a couple of pixels to spare.
const TRASH_XS: [i32; 2] = [120, 143];
/// Two cardboard boxes on the midground, in front of the bins.
const BOX_XS: [i32; 2] = [122, 156];
/// Cobweb in the top-right corner of the back wall, which only pans into
/// view at the far right of the room.
const COBWEB_WORLD_X: i32 = 180;
/// Where a spider's strand hangs, just left of the cobweb.
const SPIDER_WORLD_X: i32 = COBWEB_WORLD_X - 3;

pub struct Garage {
    dust: DustBeam,
    spider: Option<Spider>,
}

pub type GarageScene = RoomScene<Garage>;

impl Garage {
    fn new_dust(seed: u32) -> DustBeam {
        DustBeam::new(WINDOW_WORLD_X, WINDOW_Y, WINDOW_W, WINDOW_H, BACKGROUND_FLOOR, seed)
    }

    fn draw_bench(renderer: &mut Renderer, base: &LocationScene) {
        let bg = base.environment.camera_offset(Layer::Background);
        let sx = BENCH_X_START - bg;
        let ex = BENCH_X_END - bg;
        if ex < 0 || sx >= 128 {
            return;
        }
        let w = (BENCH_X_END - BENCH_X_START) as u32;

        // Top slab.
        renderer.draw_rect(Point::new(sx, BENCH_TOP_Y), Size::new(w, BENCH_TOP_H as u32), true);
        // Apron board just under the top.
        renderer.draw_line(
            Point::new(sx + 3, BENCH_TOP_Y + BENCH_TOP_H + 1),
            Point::new(ex - 4, BENCH_TOP_Y + BENCH_TOP_H + 1),
        );
        // Legs down to the floor.
        let leg_top = BENCH_TOP_Y + BENCH_TOP_H;
        for &lx in &BENCH_LEGS {
            renderer.draw_rect(
                Point::new(lx - bg, leg_top),
                Size::new(BENCH_LEG_W as u32, (BACKGROUND_FLOOR - leg_top) as u32),
                true,
            );
        }
        // Lower shelf between the outer legs.
        renderer.draw_line(
            Point::new(BENCH_LEGS[0] - bg, BENCH_SHELF_Y),
            Point::new(BENCH_LEGS[2] + BENCH_LEG_W - 1 - bg, BENCH_SHELF_Y),
        );

        // Odds and ends on the shelf: a box and a paint can.
        let box_x = BENCH_LEGS[0] + BENCH_LEG_W + 4 - bg;
        renderer.draw_rect(Point::new(box_x, BENCH_SHELF_Y - 7), Size::new(12, 7), false);
        renderer.draw_line(
            Point::new(box_x + 4, BENCH_SHELF_Y - 7),
            Point::new(box_x + 7, BENCH_SHELF_Y - 7),
        );
        let can_x = BENCH_LEGS[1] + BENCH_LEG_W + 10 - bg;
        renderer.draw_rect(Point::new(can_x, BENCH_SHELF_Y - 8), Size::new(8, 8), false);
        renderer.draw_line(
            Point::new(can_x, BENCH_SHELF_Y - 6),
            Point::new(can_x + 7, BENCH_SHELF_Y - 6),
        );
        // Can handle.
        renderer.draw_line(
            Point::new(can_x + 2, BENCH_SHELF_Y - 10),
            Point::new(can_x + 5, BENCH_SHELF_Y - 10),
        );
        renderer.draw_pixel(Point::new(can_x + 1, BENCH_SHELF_Y - 9), true);
        renderer.draw_pixel(Point::new(can_x + 6, BENCH_SHELF_Y - 9), true);
    }

    fn draw_toolbox(renderer: &mut Renderer, base: &LocationScene) {
        let bg = base.environment.camera_offset(Layer::Background);
        let top = BACKGROUND_FLOOR - TOOLBOX.height as i32;
        renderer.draw_sprite(&TOOLBOX, Point::new(TOOLBOX_X - bg, top), SpriteOpts::default());
        renderer.draw_sprite(
            &CARDBOARD_BOX,
            Point::new(TOOLBOX_BOX_X - bg, top - CARDBOARD_BOX.height as i32),
            SpriteOpts::default(),
        );
    }

    fn draw_bins(renderer: &mut Renderer, base: &LocationScene) {
        let bg = base.environment.camera_offset(Layer::Background);
        for &tx in &TRASH_XS {
            draw_trashcan(renderer, tx - bg, BACKGROUND_FLOOR);
        }
    }

    fn draw_boxes(renderer: &mut Renderer, base: &LocationScene) {
        let mg = base.environment.camera_offset(Layer::Midground);
        for &bx in &BOX_XS {
            renderer.draw_sprite(
                &CARDBOARD_BOX,
                Point::new(bx - mg, MIDGROUND_FLOOR - CARDBOARD_BOX.height as i32),
                SpriteOpts::default(),
            );
        }
    }

    fn draw_cobweb(&self, renderer: &mut Renderer, base: &LocationScene) {
        let mg = base.environment.camera_offset(Layer::Midground);
        renderer.draw_sprite(
            &COBWEB,
            Point::new(COBWEB_WORLD_X - mg, 0),
            SpriteOpts::default(),
        );
        if let Some(spider) = &self.spider {
            spider.draw(renderer, mg);
        }
    }
}

impl Room for Garage {
    const SCENE_ID: SceneId = SceneId::Garage;
    const WORLD_WIDTH: i32 = WORLD_WIDTH;
    const START: Point = Point::new(CHAR_WORLD_X, CHAR_WORLD_Y);
    const PLANT_SURFACES: &'static [PlantSurface] = PLANT_SURFACES;
    const WINDOW: Option<Window> =
        Some(Window { x: WINDOW_WORLD_X, y: WINDOW_Y, w: WINDOW_W, h: WINDOW_H, frame_below: FRAME, sill: false });

    fn new() -> Self {
        Self { dust: Self::new_dust(0), spider: None }
    }

    fn enter(&mut self, ctx: &mut GameContext, _base: &mut LocationScene) {
        self.dust = Self::new_dust(ctx.rng ^ 0x6A5_D057);
        self.dust.set_light(sky_light_now(ctx));
        self.dust.fill();
        self.spider = spider::maybe_spawn(ctx, SPIDER_WORLD_X);
    }

    fn tick(&mut self, ctx: &mut GameContext, _base: &LocationScene, dt: f32) {
        self.dust.set_light(sky_light_now(ctx));
        self.dust.update(dt);
        if let Some(spider) = &mut self.spider {
            spider.update(dt);
        }
    }

    fn draw(&self, ctx: &GameContext, renderer: &mut Renderer, base: &LocationScene) {
        // Bench before the back wall's plants, so the ones on top stand on it.
        Self::draw_bench(renderer, base);
        Self::draw_toolbox(renderer, base);
        Self::draw_bins(renderer, base);
        base.draw_layer(ctx, renderer, PlantLayer::Background);
        let bg_offset = base.environment.camera_offset(Layer::Background);
        self.dust.draw(renderer, bg_offset);
        // The boxes mask whatever of the bench and bins is behind them.
        Self::draw_boxes(renderer, base);
        self.draw_cobweb(renderer, base);
        base.draw_layer(ctx, renderer, PlantLayer::Midground);
        base.draw_layer(ctx, renderer, PlantLayer::Foreground);
        base.draw_character(renderer, ctx);
    }
}
