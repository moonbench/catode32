use embedded_graphics::prelude::Point;

use crate::{
    cold::draw_window_cold,
    entities::window_rain::Glass,
    assets::furniture::{
        draw_bed, draw_cat_bed_rim, draw_dresser, BASKET, BED_H, BED_MATTRESS_Y, CABINET_H, CABINET_W,
        CAT_BED_RIM_WIDTH,
    },
    behaviors::climbing::Perch,
    context::GameContext,
    environment::Layer,
    gardening_ui::PlantSurface,
    input::Buttons,
    location_scene::{draw_window_cutout, LocationScene},
    plant_system::PlantLayer,
    render::Renderer,
    scene::{Scene, SceneId},
};

// The dresser stands on the left in the midground, with the laundry basket
// behind it to the right and a window at the right end of the back wall.
const PLANT_SURFACES: &[PlantSurface] = &[
    PlantSurface { y_snap: 63, layer: PlantLayer::Foreground, x_min: 70,  x_max: WALK_X_MAX },
    // Floor between the dresser and the bed.
    PlantSurface { y_snap: 60, layer: PlantLayer::Midground,  x_min: DRESSER_X + CABINET_W + 3, x_max: BED_WORLD_X - 18 },
    // Top of the headboard.
    PlantSurface { y_snap: BED_Y, layer: PlantLayer::Midground,  x_min: BED_WORLD_X + 76, x_max: BED_WORLD_X + 80 },
    // Top of the dresser.
    PlantSurface { y_snap: DRESSER_Y, layer: PlantLayer::Midground, x_min: 2, x_max: 52 },
    // Right of the basket, under the window.
    PlantSurface { y_snap: BACKGROUND_FLOOR, layer: PlantLayer::Background, x_min: 104, x_max: 160 },
    // Window sill, as in the living room.
    PlantSurface { y_snap: 29, layer: PlantLayer::Background, x_min: WINDOW_WORLD_X - 5, x_max: WINDOW_WORLD_X + 50 },
];

const WORLD_WIDTH: i32 = 384;
const CHAR_WORLD_X: i32 = 164;
const CHAR_WORLD_Y: i32 = 64;
/// The bed stands at the right end of the midground, which pans across
/// world x 0..281, so it ends just inside that.
const BED_WORLD_X: i32 = 184;
// Each layer stands on its own floor line, higher up the further back it
// is (the same lines plants snap to), so the depth reads as you pan.
const MIDGROUND_FLOOR: i32 = 60;
const BACKGROUND_FLOOR: i32 = 56;
const BED_Y: i32 = MIDGROUND_FLOOR - BED_H;
/// The cat's own bed, on the floor at the right end of the walkable strip.
/// Fully panned right it sits in front of the foot of the big bed.
const CAT_BED_WORLD_X: i32 = 218;
/// Right end of the walkable strip (and the floor plants), a little way
/// past the cat bed. The bed fills the rest of the room.
const WALK_X_MAX: i32 = CAT_BED_WORLD_X + 57;
/// Laundry basket at the back of the room, just right of the dresser.
const BASKET_WORLD_X: i32 = 50;
/// Dresser at the left end of the room (midground layer). It stands a
/// little lower than the midground floor (not down on the cat's) so
/// there's more room above it to see plants on its top.
const DRESSER_X: i32 = 0;
const CABINET_FLOOR: i32 = 62;
const DRESSER_Y: i32 = CABINET_FLOOR - CABINET_H;
// Window cutout at the right end of the back wall, the same size and
// height as the living room's. Fully panned right it's above the bed.
const WINDOW_WORLD_X: i32 = 112;
const WINDOW_Y: i32 = -10;
const WINDOW_W: i32 = 56;
const WINDOW_H: i32 = 36;
/// The mattress's top edge, between the footboard and the pillow.
const PERCHES: &[Perch] = &[Perch {
    layer: Layer::Midground,
    x_min: BED_WORLD_X + 26,
    x_max: BED_WORLD_X + 42,
    top_y: BED_Y + BED_MATTRESS_Y + 1,
}];

pub struct BedroomScene {
    base: LocationScene,
}

impl BedroomScene {
    pub fn new() -> Self {
        let mut base = LocationScene::new(WORLD_WIDTH, Point::new(CHAR_WORLD_X, CHAR_WORLD_Y));
        base.visit_anchor_x = CHAR_WORLD_X;
        Self { base }
    }

    fn draw_bed(&self, renderer: &mut Renderer) {
        let mg_offset = self.base.environment.camera_offset(Layer::Midground);
        draw_bed(renderer, BED_WORLD_X - mg_offset, BED_Y, false);
    }

    fn draw_window(&self, ctx: &GameContext, renderer: &mut Renderer) {
        let bg_offset = self.base.environment.camera_offset(Layer::Background);
        draw_window_cutout(renderer, WINDOW_WORLD_X - bg_offset, WINDOW_Y, WINDOW_W, WINDOW_H);
        draw_window_cold(renderer, ctx.temperature, WINDOW_WORLD_X - bg_offset, WINDOW_Y, WINDOW_W, WINDOW_H);
        self.base.window_rain.draw(renderer, WINDOW_WORLD_X - bg_offset + 1, WINDOW_Y + 1);
    }
}

// Approx foreground world-x of the bed interior; sleep/nap behaviors read
// this so the cat can walk to the bed and get the in-bed comfort bonus.
const CAT_BED_X: i32 = CAT_BED_WORLD_X + 29;

impl Scene for BedroomScene {
    fn enter(&mut self, ctx: &mut GameContext) {
        self.base.enter(ctx, SceneId::Bedroom, PLANT_SURFACES);
        self.base.window_rain.set_glass(Glass::of_window(WINDOW_Y, WINDOW_W, WINDOW_H));
        // Walkable strip stops well short of the world_width because the
        // bed occupies the right side of the room.
        ctx.scene_x_min = 10;
        ctx.scene_x_max = WALK_X_MAX;
        ctx.cat_bed_x = Some(CAT_BED_X);
        ctx.cat_bed_span = Some((CAT_BED_WORLD_X, CAT_BED_WORLD_X + CAT_BED_RIM_WIDTH));
        ctx.perches = PERCHES;
        self.base.environment.add_object(
            Layer::Background,
            &BASKET,
            BASKET_WORLD_X,
            BACKGROUND_FLOOR - BASKET.height as i32,
            false,
        );
    }

    fn exit(&mut self, ctx: &mut GameContext) {
        self.base.exit(ctx);
        ctx.cat_bed_x = None;
        ctx.cat_bed_span = None;
    }

    fn update(
        &mut self,
        ctx: &mut GameContext,
        buttons: &mut Buttons,
        dt: f32,
    ) -> Option<SceneId> {
        self.base.update(ctx, buttons, dt)
    }

    fn tick_background(&mut self, ctx: &mut GameContext, dt: f32) {
        self.base.tick_background(ctx, dt);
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
        self.base.draw_sky(renderer, ctx);
        self.draw_window(ctx, renderer);
        self.base.environment.draw_layer(renderer, Layer::Background);
        self.base.draw_plants(ctx, renderer, PlantLayer::Background);
        // Dresser and bed before the midground layer so their masks don't
        // wipe anything placed on it.
        let mg_offset = self.base.environment.camera_offset(Layer::Midground);
        draw_dresser(renderer, DRESSER_X - mg_offset, DRESSER_Y);
        self.draw_bed(renderer);
        self.base.environment.draw_layer(renderer, Layer::Midground);
        self.base.draw_plants(ctx, renderer, PlantLayer::Midground);
        let fg_offset = self.base.environment.camera_offset(Layer::Foreground);
        self.base.environment.draw_layer(renderer, Layer::Foreground);
        self.base.draw_plants(ctx, renderer, PlantLayer::Foreground);
        self.base.draw_character(renderer, ctx);
        // Cat bed rim drawn AFTER the character so the cat appears nestled inside.
        draw_cat_bed_rim(renderer, CAT_BED_WORLD_X - fg_offset);
        self.base.draw_overlay(ctx, renderer);
    }
}
