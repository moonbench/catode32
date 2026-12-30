use embedded_graphics::prelude::Point;

use crate::{
    cold::draw_window_cold,
    entities::window_rain::Glass,
    assets::{
        art::{draw_framed_art, draw_thin_framed_art, ART_CAT1, ART_CAT2},
        furniture::{
            draw_bookshelf, draw_couch, draw_floor_lamp, draw_rug, CABINET_H, CABINET_W, COUCH_H, COUCH_SEAT_Y,
        },
        holiday::{GIFTS, PUMPKIN_TINY_LOOK, WINTER_TREE_LOOK},
        items::BOX_SMALL_1,
    },
    behavior::NextBehavior,
    behaviors::climbing::Perch,
    clock::ClockWidget,
    context::GameContext,
    environment::Layer,
    gardening_ui::PlantSurface,
    holiday_decor::{draw_light_strand, draw_light_string, Anim, DecorSpec, HolidayDecorSet, Near, RoomDecor},
    holidays::Holiday,
    input::Buttons,
    location_scene::{draw_window_cutout, LocationScene},
    plant_system::PlantLayer,
    render::Renderer,
    scene::{Scene, SceneId},
};

// The window, clock and cat pictures hang on the back wall (background
// layer); the bookshelf, couch and lamp stand in front of it (midground).
const PLANT_SURFACES: &[PlantSurface] = &[
    PlantSurface { y_snap: 63, layer: PlantLayer::Foreground, x_min: 62,  x_max: WORLD_WIDTH - 10 },
    // Top of the bookshelf, right of the box.
    PlantSurface { y_snap: BOOKSHELF_Y, layer: PlantLayer::Midground, x_min: BOX_X + 13, x_max: 52 },
    // Floor between the bookshelf and the couch.
    PlantSurface {
        y_snap: MIDGROUND_FLOOR,
        layer: PlantLayer::Midground,
        x_min: BOOKSHELF_X + CABINET_W + 3,
        x_max: COUCH_WORLD_X - 18,
    },
    // Back wall floor, between the bookshelf and the couch. These plants
    // sit behind both, and the couch slides over them as you pan right:
    // past x 120 the cursor can't pan to a spot where a large pot shows
    // whole, clear of the couch's arm.
    PlantSurface {
        y_snap: BACKGROUND_FLOOR,
        layer: PlantLayer::Background,
        x_min: BOOKSHELF_X + CABINET_W + 3,
        x_max: WINDOW_WORLD_X + 16,
    },
    // Window sill.
    PlantSurface {
        y_snap: 29,
        layer: PlantLayer::Background,
        x_min: WINDOW_WORLD_X - 5,
        x_max: WINDOW_WORLD_X + 50,
    },
];

/// Wide enough that at the far right the picture on the back wall shows
/// clear of the couch, with the lamp just overlapping it.
pub(crate) const WORLD_WIDTH: i32 = 440;
const CHAR_WORLD_X: i32 = 100;
const CHAR_WORLD_Y: i32 = 64;

// Window cutout in the back wall (background layer).
const WINDOW_WORLD_X: i32 = 104;
const WINDOW_Y: i32 = -10;
const WINDOW_W: i32 = 56;
const WINDOW_H: i32 = 36;

/// Wall clock (background layer), between the bookshelf and the window.
/// With the camera all the way left every layer lines up, so it clears the
/// bookshelf's right edge (69) and the window frame (100) by a few pixels;
/// panning right only slides the bookshelf further away.
const CLOCK_WORLD_X: i32 = 75;

/// Framed cat picture (background layer), right of the window and clear of
/// its winter lights. The couch covers its lower part until you pan to the
/// right end of the room.
const ART_WORLD_X: i32 = 170;
const ART_Y: i32 = 2;
/// Framed moon cat picture (background layer), just left of the clock. The
/// bookshelf hides all but its top until you pan right a bit.
const MOON_ART_WORLD_X: i32 = 38;
const MOON_ART_Y: i32 = 2;

// Each layer stands on its own floor line, higher up the further back it
// is (the same lines plants snap to), so the depth reads as you pan.
const MIDGROUND_FLOOR: i32 = 60;
const BACKGROUND_FLOOR: i32 = 56;

/// Bookshelf at the left end of the room (midground layer). It stands a
/// little lower than the midground floor (not down on the cat's) so
/// there's more room above it to see plants on its top.
const BOOKSHELF_X: i32 = 0;
const CABINET_FLOOR: i32 = 62;
const BOOKSHELF_Y: i32 = CABINET_FLOOR - CABINET_H;
/// The cardboard box at the left end of the bookshelf's top.
const BOX_X: i32 = BOOKSHELF_X + 2;

/// Couch against the back wall, in front of the window as you pan right.
const COUCH_WORLD_X: i32 = 170;
const COUCH_Y: i32 = MIDGROUND_FLOOR - COUCH_H;
/// Floor lamp beside the couch, at the right end of the room.
const LAMP_WORLD_X: i32 = 290;
/// Rug on the cat's floor, just right of where the room opens. Wider and
/// flatter than Treat Toss's: its two rows fill the screen's bottom two,
/// where the cat's feet are, and the fringe that would hang below the
/// floor line falls off the bottom edge.
const RUG_WORLD_X: i32 = 140;
const RUG_FLOOR: i32 = 64;
const RUG_WIDTH: i32 = 64;
/// The middle of the seat cushions.
const PERCHES: &[Perch] = &[Perch {
    layer: Layer::Midground,
    x_min: COUCH_WORLD_X + 24,
    x_max: COUCH_WORLD_X + 60,
    top_y: COUCH_Y + COUCH_SEAT_Y + 1,
    snug: false,
    lie_dx: 0,
}];

/// Floors holiday decorations stand on: the back wall's floor between the
/// bookshelf and the window, the floors in front, and the window sill. The
/// same spans plants use, so they keep clear of the furniture, except the
/// back floor runs further each way: plants there stop short of the
/// bookshelf and the couch so they show whole wherever the camera is, but
/// those scroll away faster, and once you pan to the tree there's room
/// either side of it for its gifts.
const DECOR_FLOORS: &[PlantSurface] = &[
    PlantSurface { x_min: 30, x_max: WINDOW_WORLD_X + 30, ..PLANT_SURFACES[3] },
    PLANT_SURFACES[2],
    PLANT_SURFACES[0],
    PLANT_SURFACES[4],
];
const BACK_FLOOR: u8 = 0;
const MID_FLOOR: u8 = 1;
const FRONT_FLOOR: u8 = 2;
const SILL: u8 = 3;
/// A gift by the winter tree (decoration 0), placed `near` it.
const fn gift(near: Near, chance: u8) -> DecorSpec {
    DecorSpec { looks: &GIFTS, floors: &[], x: 0, jitter: 2, next_to: Some(near), chance, anim: Anim::Still }
}
static HOLIDAY_DECOR: RoomDecor = RoomDecor {
    tag: 3,
    world_width: WORLD_WIDTH,
    floors: DECOR_FLOORS,
    blockers: &[],
    sets: &[HolidayDecorSet {
        holiday: Holiday::WinterFest,
        specs: &[
            DecorSpec {
                looks: &[&WINTER_TREE_LOOK],
                floors: &[BACK_FLOOR, MID_FLOOR, FRONT_FLOOR],
                // Its top clear of the window frame.
                x: 86,
                jitter: 2,
                next_to: None,
                chance: 100,
                anim: Anim::Cycle { period_ms: 700 },
            },
            // Spread out either side of it, at different heights so they
            // read apart: `dy` lower than its base, or higher (further back)
            // if negative.
            gift(Near::Against { of: 0, dx: -42, dy: 1 }, 60),
            gift(Near::Against { of: 0, dx: -28, dy: -1 }, 100),
            gift(Near::Against { of: 0, dx: -13, dy: 2 }, 80),
            gift(Near::Against { of: 0, dx: 12, dy: 1 }, 100),
            gift(Near::Against { of: 0, dx: 27, dy: -1 }, 80),
            gift(Near::Against { of: 0, dx: 40, dy: 0 }, 60),
        ],
    }, HolidayDecorSet {
        holiday: Holiday::WitchMoon,
        // A tiny pumpkin on the window sill, if the plants leave room.
        specs: &[DecorSpec {
            looks: &[&PUMPKIN_TINY_LOOK],
            floors: &[SILL],
            x: WINDOW_WORLD_X + WINDOW_W / 2,
            jitter: 22,
            next_to: None,
            chance: 100,
            anim: Anim::Still,
        }],
    }],
};

pub struct InsideScene {
    base: LocationScene,
    clock: ClockWidget,
}

impl InsideScene {
    pub fn new() -> Self {
        let mut base = LocationScene::new(WORLD_WIDTH, Point::new(CHAR_WORLD_X, CHAR_WORLD_Y));
        base.visit_anchor_x = CHAR_WORLD_X;
        Self {
            base,
            clock: ClockWidget::new(CLOCK_WORLD_X, 0),
        }
    }

    fn draw_window(&self, ctx: &GameContext, renderer: &mut Renderer) {
        let bg_offset = self.base.environment.camera_offset(Layer::Background);
        draw_window_cutout(renderer, WINDOW_WORLD_X - bg_offset, WINDOW_Y, WINDOW_W, WINDOW_H);
        draw_window_cold(renderer, ctx.temperature, WINDOW_WORLD_X - bg_offset, WINDOW_Y, WINDOW_W, WINDOW_H);
        self.base.window_rain.draw(renderer, WINDOW_WORLD_X - bg_offset + 1, WINDOW_Y + 1);
    }
}

impl Scene for InsideScene {
    fn exit(&mut self, ctx: &mut GameContext) {
        self.base.exit(ctx);
    }

    fn enter(&mut self, ctx: &mut GameContext) {
        self.base.enter(ctx, SceneId::Inside, PLANT_SURFACES);
        self.base.window_rain.set_glass(Glass::of_window(WINDOW_Y, WINDOW_W, WINDOW_H));
        self.base.set_holiday_decor(ctx, &HOLIDAY_DECOR);
        ctx.perches = PERCHES;
        let box_y = BOOKSHELF_Y - BOX_SMALL_1.height as i32;
        self.base.environment.add_object(
            Layer::Midground,
            &BOX_SMALL_1,
            BOX_X,
            box_y,
            false,
        );
        if ctx.first_impressions {
            ctx.first_impressions = false;
            let mis = 50.0 - ctx.manners;
            let cour = ctx.courage - 50.0;
            let cur = ctx.curiosity - 50.0;
            let next = if mis >= 5.0 && mis > cur && mis > cour {
                NextBehavior::Zoomies
            } else if cour <= -5.0 && cour <= mis && cour <= cur {
                NextBehavior::Sulking
            } else {
                NextBehavior::Investigating
            };
            self.base
                .behaviors
                .trigger(next, ctx, &mut self.base.character);
        }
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
        self.base.draw_sky(renderer, ctx);
        self.draw_window(ctx, renderer);
        // Clock and pictures before the back floor's plants, so a tall one
        // stands in front of them.
        let bg_offset = self.base.environment.camera_offset(Layer::Background);
        self.clock.draw(renderer, bg_offset);
        draw_thin_framed_art(renderer, &ART_CAT2, MOON_ART_WORLD_X - bg_offset, MOON_ART_Y);
        draw_framed_art(renderer, &ART_CAT1, ART_WORLD_X - bg_offset, ART_Y);
        if ctx.holidays().has(Holiday::WinterFest) {
            // Lights around the window: down both sides of its frame, and
            // swagged across the top.
            let left = WINDOW_WORLD_X - 7 - bg_offset;
            let right = WINDOW_WORLD_X + WINDOW_W + 6 - bg_offset;
            let mid = (left + right) / 2;
            let t = self.base.decor_ms();
            let sill = WINDOW_Y + WINDOW_H + 2;
            draw_light_strand(renderer, left, 0, sill, t);
            draw_light_strand(renderer, right, 0, sill, t);
            draw_light_string(renderer, left, mid, 0, 4, t);
            draw_light_string(renderer, mid, right, 0, 4, t);
        }
        self.base.environment.draw_layer(renderer, Layer::Background);
        self.base.draw_plants(ctx, renderer, PlantLayer::Background);
        self.base.draw_decor(ctx, renderer, PlantLayer::Background);
        // Midground furniture before the midground layer so the box on the
        // bookshelf draws on top.
        let mg_offset = self.base.environment.camera_offset(Layer::Midground);
        draw_bookshelf(renderer, BOOKSHELF_X - mg_offset, BOOKSHELF_Y);
        draw_couch(renderer, COUCH_WORLD_X - mg_offset, COUCH_Y);
        draw_floor_lamp(renderer, LAMP_WORLD_X - mg_offset, MIDGROUND_FLOOR - 1);
        self.base.environment.draw_layer(renderer, Layer::Midground);
        self.base.draw_plants(ctx, renderer, PlantLayer::Midground);
        self.base.draw_decor(ctx, renderer, PlantLayer::Midground);
        let fg_offset = self.base.environment.camera_offset(Layer::Foreground);
        // Rug before the foreground layer so floor plants and the cat stand on it.
        draw_rug(renderer, RUG_WORLD_X - fg_offset, RUG_FLOOR, RUG_WIDTH, true);
        self.base.environment.draw_layer(renderer, Layer::Foreground);
        self.base.draw_plants(ctx, renderer, PlantLayer::Foreground);
        self.base.draw_decor(ctx, renderer, PlantLayer::Foreground);
        self.base.draw_character(renderer, ctx);
        self.base.draw_overlay(ctx, renderer);
    }
}
