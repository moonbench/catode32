use embedded_graphics::prelude::Point;

use crate::{
    assets::{
        furniture::{
            counter_w, draw_counter, draw_fridge, draw_trashcan, FridgeLayout, COUNTER_H, COUNTER_OVERHANG, FAUCET,
            FRIDGE_H, FRIDGE_W,
        },
        items::{CLOCKFACE, FOOD_BOWL},
    },
    clock::draw_clock,
    context::GameContext,
    environment::Layer,
    gardening_ui::PlantSurface,
    location_scene::LocationScene,
    plant_system::PlantLayer,
    render::{Renderer, SpriteOpts},
    scene::SceneId,
    scenes::room::{Room, RoomScene, Window, FRAME},
};

const PLANT_SURFACES: &[PlantSurface] = &[
    PlantSurface { y_snap: 63, layer: PlantLayer::Foreground, x_min: 0,  x_max: WORLD_WIDTH - 12 },
    PlantSurface { y_snap: COUNTER_TOP_Y, layer: PlantLayer::Background, x_min: COUNTER_X_START, x_max: COUNTER_X_END - 15 },
];

/// Wide enough that the bin past the end of the counter scrolls into view
/// on the background layer, which pans across world x 0..224.
pub(crate) const WORLD_WIDTH: i32 = 448;
const CHAR_WORLD_X: i32 = 64;
const CHAR_WORLD_Y: i32 = 64;

// Each layer stands on its own floor line, higher up the further back it
// is, so the depth reads as you pan. The fridge, counter, bin, window and
// clock are on the back wall (background layer); the water bowl stands in
// front of them on the midground. The back floor is as low as it goes with
// the whole fridge still on screen.
const BACKGROUND_FLOOR: i32 = 58;
const MIDGROUND_FLOOR: i32 = 60;

/// The fridge stands at the far left of the back wall.
const FRIDGE_X: i32 = 4;
/// The counter's cupboards, without the countertop's overhang.
const COUNTER_X_START: i32 = FRIDGE_X + FRIDGE_W + 6;
const COUNTER_X_END: i32 = COUNTER_X + counter_w(COUNTER_PAIRS) - COUNTER_OVERHANG;
const COUNTER_X: i32 = COUNTER_X_START - COUNTER_OVERHANG;
const COUNTER_TOP_Y: i32 = BACKGROUND_FLOOR - COUNTER_H;
const COUNTER_PAIRS: i32 = 4;
const FAUCET_WORLD_X: i32 = 104;
/// The window, centred behind the faucet and running off the top of the
/// screen. It's set high, clear of the sink, with a thin frame below to leave
/// more glass.
const WINDOW_W: i32 = 48;
const WINDOW_H: i32 = 28;
const WINDOW_X: i32 = FAUCET_WORLD_X + (FAUCET.width as i32 - WINDOW_W) / 2;
const WINDOW_Y: i32 = -10;
const WINDOW_FRAME_BELOW: i32 = 2;
/// Wall clock centred between the fridge's right side and the window's frame.
const CLOCK_WORLD_X: i32 = (FRIDGE_X + FRIDGE_W + WINDOW_X - FRAME - CLOCKFACE.width as i32) / 2;
/// The bin stands on the floor just past the end of the counter.
const TRASH_X: i32 = COUNTER_X_END + 5;
/// The water bowl stands on the midground floor, left edge in that layer's
/// world x. It is the empty last frame of the food bowl, same as in Treat
/// Toss.
const WATER_BOWL_X: i32 = 140;
const WATER_BOWL_Y: i32 = MIDGROUND_FLOOR - FOOD_BOWL.height as i32;

pub struct Kitchen {
    fridge: FridgeLayout,
}

pub type KitchenScene = RoomScene<Kitchen>;

impl Kitchen {
    /// The fridge, the counter and the bin.
    fn draw_fittings(&self, renderer: &mut Renderer, base: &LocationScene) {
        let bg_offset = base.environment.camera_offset(Layer::Background);
        draw_fridge(renderer, FRIDGE_X - bg_offset, BACKGROUND_FLOOR - FRIDGE_H, &self.fridge);
        let faucet_dx = FAUCET_WORLD_X - COUNTER_X;
        draw_counter(renderer, COUNTER_X - bg_offset, COUNTER_TOP_Y, COUNTER_PAIRS, faucet_dx);
        draw_trashcan(renderer, TRASH_X - bg_offset, BACKGROUND_FLOOR);
    }

    fn draw_water_bowl(renderer: &mut Renderer, base: &LocationScene) {
        let mg_offset = base.environment.camera_offset(Layer::Midground);
        let empty = FOOD_BOWL.frames.len() - 1;
        renderer.draw_sprite(
            &FOOD_BOWL,
            Point::new(WATER_BOWL_X - mg_offset, WATER_BOWL_Y),
            SpriteOpts { frame: empty, ..Default::default() },
        );
    }
}

impl Room for Kitchen {
    const SCENE_ID: SceneId = SceneId::Kitchen;
    const WORLD_WIDTH: i32 = WORLD_WIDTH;
    const START: Point = Point::new(CHAR_WORLD_X, CHAR_WORLD_Y);
    const PLANT_SURFACES: &'static [PlantSurface] = PLANT_SURFACES;
    const WINDOW: Option<Window> = Some(Window {
        x: WINDOW_X,
        y: WINDOW_Y,
        w: WINDOW_W,
        h: WINDOW_H,
        frame_below: WINDOW_FRAME_BELOW,
        sill: false,
    });

    fn new() -> Self {
        Self { fridge: FridgeLayout::from_seed(0) }
    }

    fn enter(&mut self, ctx: &mut GameContext, _base: &mut LocationScene) {
        self.fridge = FridgeLayout::from_seed(crate::visit_world::world_seed(ctx));
        ctx.water_bowl = Some((Layer::Midground, WATER_BOWL_X + FOOD_BOWL.width as i32 / 2));
    }

    fn exit(&mut self, ctx: &mut GameContext) {
        ctx.water_bowl = None;
    }

    fn draw(&self, ctx: &GameContext, renderer: &mut Renderer, base: &LocationScene) {
        let bg_offset = base.environment.camera_offset(Layer::Background);
        draw_clock(renderer, CLOCK_WORLD_X - bg_offset, 0, ctx.time_hours, ctx.time_minutes);
        // Counter before the back wall's plants, so the ones on top stand
        // on it.
        self.draw_fittings(renderer, base);
        base.draw_layer(ctx, renderer, PlantLayer::Background);
        Self::draw_water_bowl(renderer, base);
        base.draw_layer(ctx, renderer, PlantLayer::Midground);
        base.draw_layer(ctx, renderer, PlantLayer::Foreground);
        base.draw_character(renderer, ctx);
    }
}
