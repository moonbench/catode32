use embedded_graphics::prelude::Point;

use crate::{
    assets::art::{draw_thin_framed_art, ART_CAT3},
    assets::furniture::{
        draw_bed, draw_cat_bed_rim, draw_cat_portrait, draw_dresser, BASKET, BED_H, BED_MATTRESS_Y, CABINET_H, CABINET_W,
        CAT_BED_RIM_WIDTH, CRYSTAL_BALL,
    },
    behaviors::climbing::Perch,
    context::GameContext,
    environment::Layer,
    gardening_ui::PlantSurface,
    holidays::Holiday,
    location_scene::LocationScene,
    plant_system::PlantLayer,
    rand::{child_seed, rand_range_f32, rand_range_u32},
    render::{Renderer, SpriteOpts},
    scene::SceneId,
    scenes::room::{Room, RoomScene, Window, FRAME},
    ui::burst::{BurstEffect, DEFAULT_STYLE},
    visit_world::shown_crystal_ball,
};

// The dresser stands on the left in the midground, with the laundry basket
// behind it to the right and a window at the right end of the back wall.
const PLANT_SURFACES: &[PlantSurface] = &[
    PlantSurface { y_snap: 63, layer: PlantLayer::Foreground, x_min: 70,  x_max: WALK_X_MAX },
    // Floor between the dresser and the bed.
    PlantSurface { y_snap: 60, layer: PlantLayer::Midground,  x_min: DRESSER_X + CABINET_W + 3, x_max: BED_WORLD_X - 18 },
    // Top of the headboard.
    PlantSurface { y_snap: BED_Y, layer: PlantLayer::Midground,  x_min: BED_WORLD_X + 76, x_max: BED_WORLD_X + 80 },
    // Top of the dresser (plants may stand in front of the crystal ball).
    PlantSurface { y_snap: DRESSER_Y, layer: PlantLayer::Midground, x_min: 2, x_max: 52 },
    // Right of the basket, under the window.
    PlantSurface { y_snap: BACKGROUND_FLOOR, layer: PlantLayer::Background, x_min: 104, x_max: 160 },
    // Window sill, as in the living room.
    PlantSurface { y_snap: 29, layer: PlantLayer::Background, x_min: WINDOW_WORLD_X - 5, x_max: WINDOW_WORLD_X + 50 },
];

pub(crate) const WORLD_WIDTH: i32 = 384;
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
/// The framed cat portrait, on the wall above the laundry basket. The
/// dresser covers part of it until you pan right a bit.
const PORTRAIT_X: i32 = 52;
const PORTRAIT_Y: i32 = 3;
/// The tall picture of a cat from behind, between the portrait and the
/// window.
const ART_X: i32 = 82;
const ART_Y: i32 = 2;
/// Dresser at the left end of the room (midground layer). It stands a
/// little lower than the midground floor (not down on the cat's) so
/// there's more room above it to see plants on its top.
const DRESSER_X: i32 = 0;
const CABINET_FLOOR: i32 = 62;
const DRESSER_Y: i32 = CABINET_FLOOR - CABINET_H;
/// The crystal ball, once bought, stands in the middle of the dresser's top.
const BALL_CENTER_X: i32 = DRESSER_X + CABINET_W / 2;
// Window cutout at the right end of the back wall, the same size and
// height as the living room's. Fully panned right it's above the bed.
const WINDOW_WORLD_X: i32 = 112;
const WINDOW_Y: i32 = -10;
const WINDOW_W: i32 = 56;

/// The star-field x the crystal ball's night starts from: the sky out of
/// this window, widened to the whole screen. (The window shows the same
/// patch wherever the camera is, as it scrolls with the sky.)
pub(crate) fn ball_sky_left(day: u32) -> i32 {
    crate::sky::star_window_left(day, 0) + WINDOW_WORLD_X + WINDOW_W / 2 - 64
}
const WINDOW_H: i32 = 36;
/// The mattress's top edge, between the footboard and the pillow.
const PERCHES: &[Perch] = &[Perch {
    layer: Layer::Midground,
    x_min: BED_WORLD_X + 26,
    x_max: BED_WORLD_X + 42,
    top_y: BED_Y + BED_MATTRESS_Y + 1,
    snug: false,
    lie_dx: 0,
}];

/// Each frame of the crystal ball's sparkle shows this long.
const BALL_SPARKLE_FRAME_SECS: f32 = 0.15;
/// Between sparkles it rests on its first frame for this long.
const BALL_REST_SECS: (f32, f32) = (6.0, 20.0);

/// On an eclipse day, or with the planets lined up, seconds between bursts
/// of sparkles around the crystal ball.
const AURA_SECS: (f32, f32) = (2.0, 4.0);

/// The crystal ball resting on its first frame, now and then playing
/// through the others (a sparkle) and resting again.
struct BallSparkle {
    rng: u32,
    /// Seconds until it next sparkles, or, below zero, how far into it.
    t: f32,
}

impl BallSparkle {
    fn rest(&mut self) {
        self.t = rand_range_f32(&mut self.rng, BALL_REST_SECS.0, BALL_REST_SECS.1);
    }

    fn update(&mut self, dt: f32) {
        self.t -= dt;
        if self.frame() >= CRYSTAL_BALL.frames.len() {
            self.rest();
        }
    }

    fn frame(&self) -> usize {
        if self.t > 0.0 {
            0
        } else {
            1 + (-self.t / BALL_SPARKLE_FRAME_SECS) as usize
        }
    }
}

pub struct Bedroom {
    ball: BallSparkle,
    /// Sparkles around the crystal ball on an eclipse day, or with the
    /// planets lined up.
    aura: BurstEffect,
    /// Seconds until the next burst of them.
    aura_in: f32,
}

pub type BedroomScene = RoomScene<Bedroom>;

// Approx foreground world-x of the bed interior; sleep/nap behaviors read
// this so the cat can walk to the bed and get the in-bed comfort bonus.
const CAT_BED_X: i32 = CAT_BED_WORLD_X + 29;

impl Room for Bedroom {
    const SCENE_ID: SceneId = SceneId::Bedroom;
    const WORLD_WIDTH: i32 = WORLD_WIDTH;
    const START: Point = Point::new(CHAR_WORLD_X, CHAR_WORLD_Y);
    const PLANT_SURFACES: &'static [PlantSurface] = PLANT_SURFACES;
    const WINDOW: Option<Window> =
        Some(Window { x: WINDOW_WORLD_X, y: WINDOW_Y, w: WINDOW_W, h: WINDOW_H, frame_below: FRAME, sill: true });
    const VISIT_ANCHOR_X: i32 = CHAR_WORLD_X;

    fn new() -> Self {
        Self {
            ball: BallSparkle { rng: 1, t: BALL_REST_SECS.0 },
            aura: BurstEffect::new(),
            aura_in: 0.0,
        }
    }

    fn enter(&mut self, ctx: &mut GameContext, base: &mut LocationScene) {
        // Walkable strip stops well short of the world_width because the
        // bed occupies the right side of the room.
        ctx.scene_x_min = 10;
        ctx.scene_x_max = WALK_X_MAX;
        ctx.cat_bed_x = Some(CAT_BED_X);
        ctx.cat_bed_span = Some((CAT_BED_WORLD_X, CAT_BED_WORLD_X + CAT_BED_RIM_WIDTH));
        ctx.perches = PERCHES;
        base.environment.add_object(
            Layer::Background,
            &BASKET,
            BASKET_WORLD_X,
            BACKGROUND_FLOOR - BASKET.height as i32,
            false,
        );
        // From a copy of the game's dice, so the ball doesn't shift them.
        let mut peek = ctx.rng;
        self.ball.rng = child_seed(&mut peek);
        self.ball.rest();
    }

    fn exit(&mut self, ctx: &mut GameContext) {
        ctx.cat_bed_x = None;
        ctx.cat_bed_span = None;
    }

    fn tick(&mut self, ctx: &mut GameContext, _base: &LocationScene, dt: f32) {
        self.ball.update(dt);
        self.aura.update(dt);
        if shown_crystal_ball(ctx) && (ctx.holidays().has(Holiday::Eclipse) || ctx.alignment().is_some()) {
            self.aura_in -= dt;
            if self.aura_in <= 0.0 {
                let rng = &mut self.ball.rng;
                self.aura_in = rand_range_f32(rng, AURA_SECS.0, AURA_SECS.1);
                let n = rand_range_u32(rng, 3, 4) as usize;
                // Around the ball and over it, not down into the dresser.
                self.aura.trigger_with(rng, n, DEFAULT_STYLE, -14.0, 14.0, -16.0, 2.0, 0.3);
            }
        }
    }

    fn draw(&self, ctx: &GameContext, renderer: &mut Renderer, base: &LocationScene) {
        let bg_offset = base.environment.camera_offset(Layer::Background);
        draw_cat_portrait(renderer, PORTRAIT_X - bg_offset, PORTRAIT_Y);
        draw_thin_framed_art(renderer, &ART_CAT3, ART_X - bg_offset, ART_Y);
        base.draw_layer(ctx, renderer, PlantLayer::Background);
        // Dresser and bed before the midground layer so their masks don't
        // wipe anything placed on it.
        let mg_offset = base.environment.camera_offset(Layer::Midground);
        draw_dresser(renderer, DRESSER_X - mg_offset, DRESSER_Y);
        if shown_crystal_ball(ctx) {
            let x = BALL_CENTER_X - CRYSTAL_BALL.width as i32 / 2 - mg_offset;
            let y = DRESSER_Y - CRYSTAL_BALL.height as i32;
            let opts = SpriteOpts { frame: self.ball.frame(), ..SpriteOpts::default() };
            renderer.draw_sprite(&CRYSTAL_BALL, Point::new(x, y), opts);
            let middle = Point::new(BALL_CENTER_X - mg_offset, DRESSER_Y - CRYSTAL_BALL.height as i32 / 2);
            self.aura.draw(renderer, middle);
        }
        draw_bed(renderer, BED_WORLD_X - mg_offset, BED_Y, false);
        base.draw_layer(ctx, renderer, PlantLayer::Midground);
        let fg_offset = base.environment.camera_offset(Layer::Foreground);
        base.draw_layer(ctx, renderer, PlantLayer::Foreground);
        base.draw_character(renderer, ctx);
        // Cat bed rim drawn AFTER the character so the cat appears nestled inside.
        draw_cat_bed_rim(renderer, CAT_BED_WORLD_X - fg_offset);
    }
}
