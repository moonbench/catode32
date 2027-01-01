use embedded_graphics::prelude::Point;

use crate::{
    assets::{
        furniture::{
            counter_w, draw_counter, draw_fridge, draw_trashcan, FridgeLayout, COUNTER_H, COUNTER_OVERHANG, FRIDGE_H,
            FRIDGE_W,
        },
        items::{CLOCKFACE, FOOD_BOWL},
    },
    clock::ClockWidget,
    context::GameContext,
    environment::Layer,
    gardening_ui::PlantSurface,
    input::Buttons,
    location_scene::LocationScene,
    plant_system::PlantLayer,
    render::{Renderer, SpriteOpts},
    scene::{Scene, SceneId},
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
// is, so the depth reads as you pan. The fridge, counter, bin and clock are
// on the back wall (background layer); the water bowl stands in front of
// them on the midground. The back floor is as low as it goes with the whole
// fridge still on screen.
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
/// Wall clock centred between the fridge's right side and the faucet.
const CLOCK_WORLD_X: i32 = (FRIDGE_X + FRIDGE_W + FAUCET_WORLD_X - CLOCKFACE.width as i32) / 2;
/// The bin stands on the floor just past the end of the counter.
const TRASH_X: i32 = COUNTER_X_END + 5;
/// The water bowl stands on the midground floor, left edge in that layer's
/// world x. It is the empty last frame of the food bowl, same as in Treat
/// Toss.
const WATER_BOWL_X: i32 = 140;
const WATER_BOWL_Y: i32 = MIDGROUND_FLOOR - FOOD_BOWL.height as i32;

pub struct KitchenScene {
    base: LocationScene,
    clock: ClockWidget,
    fridge: FridgeLayout,
}

impl KitchenScene {
    pub fn new() -> Self {
        Self {
            base: LocationScene::new(WORLD_WIDTH, Point::new(CHAR_WORLD_X, CHAR_WORLD_Y)),
            clock: ClockWidget::new(CLOCK_WORLD_X, 0),
            fridge: FridgeLayout::from_seed(0),
        }
    }

    /// The fridge, the counter and the bin.
    fn draw_fittings(&self, renderer: &mut Renderer) {
        let bg_offset = self.base.environment.camera_offset(Layer::Background);
        draw_fridge(renderer, FRIDGE_X - bg_offset, BACKGROUND_FLOOR - FRIDGE_H, &self.fridge);
        let faucet_dx = FAUCET_WORLD_X - COUNTER_X;
        draw_counter(renderer, COUNTER_X - bg_offset, COUNTER_TOP_Y, COUNTER_PAIRS, faucet_dx);
        draw_trashcan(renderer, TRASH_X - bg_offset, BACKGROUND_FLOOR);
    }

    fn draw_water_bowl(&self, renderer: &mut Renderer) {
        let mg_offset = self.base.environment.camera_offset(Layer::Midground);
        let empty = FOOD_BOWL.frames.len() - 1;
        renderer.draw_sprite(
            &FOOD_BOWL,
            Point::new(WATER_BOWL_X - mg_offset, WATER_BOWL_Y),
            SpriteOpts { frame: empty, ..Default::default() },
        );
    }
}

impl Scene for KitchenScene {
    fn enter(&mut self, ctx: &mut GameContext) {
        self.fridge = FridgeLayout::from_seed(crate::visit_world::world_seed(ctx));
        self.base.enter(ctx, SceneId::Kitchen, PLANT_SURFACES);
        ctx.water_bowl = Some((Layer::Midground, WATER_BOWL_X + FOOD_BOWL.width as i32 / 2));
    }

    fn exit(&mut self, ctx: &mut GameContext) {
        self.base.exit(ctx);
        ctx.water_bowl = None;
    }

    fn update(
        &mut self,
        ctx: &mut GameContext,
        buttons: &mut Buttons,
        dt: f32,
    ) -> Option<SceneId> {
        if let Some(id) = self.base.update(ctx, buttons, dt) {
            return Some(id);
        }
        self.clock.set_time(ctx.time_hours, ctx.time_minutes);
        None
    }

    fn tick_background(&mut self, ctx: &mut GameContext, dt: f32) {
        self.base.tick_background(ctx, dt);
        self.clock.set_time(ctx.time_hours, ctx.time_minutes);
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
        // Closed room, no sky.
        self.base.environment.draw_layer(renderer, Layer::Background);
        let bg_offset = self.base.environment.camera_offset(Layer::Background);
        self.clock.draw(renderer, bg_offset);
        // Counter before the back wall's plants, so the ones on top stand
        // on it.
        self.draw_fittings(renderer);
        self.base.draw_plants(ctx, renderer, PlantLayer::Background);
        self.base.environment.draw_layer(renderer, Layer::Midground);
        self.draw_water_bowl(renderer);
        self.base.draw_plants(ctx, renderer, PlantLayer::Midground);
        self.base.environment.draw_layer(renderer, Layer::Foreground);
        self.base.draw_plants(ctx, renderer, PlantLayer::Foreground);
        self.base.draw_character(renderer, ctx);
        self.base.draw_overlay(ctx, renderer);
    }
}
