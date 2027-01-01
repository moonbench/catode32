//! The study: a desk with a computer under a wide window, bookshelves at
//! both ends, a chair and footstool to nap on, and a cat bed.

use embedded_graphics::prelude::{Point, Size};

use crate::{
    assets::{
        art::{ART_CAT4, ART_CAT5},
        furniture::{cabinet_h, draw_cat_bed_rim_at, draw_cat_portrait, draw_tall_bookshelf, CABINET_W, CAT_BED_RIM_WIDTH},
        study::{
            draw_chair, draw_chair_armrest, draw_desk, draw_desk_lamp, draw_footstool, draw_monitor,
            draw_small_drawers, CHAIR, CHAIR_H, CHAIR_SEAT_Y, DESK_H, DESK_W, FOOTSTOOL_H, FOOTSTOOL_SEAT_Y,
            MONITOR_H, MONITOR_SCREEN_AT, MONITOR_W, SMALL_DRAWERS_H, SMALL_DRAWERS_W,
        },
    },
    behaviors::climbing::Perch,
    clock::ClockWidget,
    cold::draw_window_cold,
    context::GameContext,
    entities::{monitor::MonitorScreen, window_rain::Glass},
    environment::Layer,
    gardening_ui::{PlantSurface, MAX_SURFACES},
    input::Buttons,
    location_scene::{black_out_wall, LocationScene},
    plant_system::PlantLayer,
    render::{Renderer, Sprite, SpriteOpts},
    scene::{Scene, SceneId},
};

const PLANT_SURFACES: &[PlantSurface] = &[
    PlantSurface { y_snap: SILL_PLANT_Y, layer: PlantLayer::Background, x_min: WINDOW_X - 2, x_max: WINDOW_X + WINDOW_W - 12 },
    // The desk, either side of the monitor (under the lamp on its right).
    PlantSurface { y_snap: DESK_Y, layer: PlantLayer::Background, x_min: DESK_X + 1, x_max: MONITOR_X - 18 },
    PlantSurface { y_snap: DESK_Y, layer: PlantLayer::Background, x_min: MONITOR_X + MONITOR_W + 1, x_max: LAMP_X - 1 },
    PlantSurface { y_snap: DRAWERS_Y, layer: PlantLayer::Background, x_min: DRAWERS_X, x_max: DRAWERS_X + SMALL_DRAWERS_W - 14 },
    // The floor under the pictures, between the bookshelf and the desk.
    PlantSurface { y_snap: BACKGROUND_FLOOR, layer: PlantLayer::Background, x_min: LEFT_SHELF_X + CABINET_W + 2, x_max: DESK_X - 16 },
    // The floor either side of the footstool and chair.
    PlantSurface { y_snap: MIDGROUND_FLOOR, layer: PlantLayer::Midground, x_min: 0, x_max: FOOTSTOOL_X - 20 },
    PlantSurface { y_snap: MIDGROUND_FLOOR, layer: PlantLayer::Midground, x_min: CHAIR_X + CHAIR.width as i32 + 1, x_max: 345 },
    // The floor either side of the cat bed. The bigger part last, so that
    // stranded plants (`rehome_stranded_plants`) go there.
    PlantSurface { y_snap: 63, layer: PlantLayer::Foreground, x_min: 0, x_max: CAT_BED_WORLD_X - 18 },
    PlantSurface { y_snap: 63, layer: PlantLayer::Foreground, x_min: CAT_BED_WORLD_X + CAT_BED_RIM_WIDTH + 2, x_max: WORLD_WIDTH - 12 },
];
const _: () = assert!(PLANT_SURFACES.len() <= MAX_SURFACES);

/// Faster than other rooms' 0.3, so that the desk and the chair in front of
/// it (on the midground, 0.6) stay close together as the room pans.
const BACKGROUND_PARALLAX: f32 = 0.5;
/// Nearly everything is on the background layer, which pans across world x
/// 0..321: the bookshelves run off both ends of it.
pub(crate) const WORLD_WIDTH: i32 = 514;
/// By the footstool.
const CHAR_WORLD_X: i32 = 262;
const CHAR_WORLD_Y: i32 = 64;

// The floor lines, each layer's lower than the one behind it.
const BACKGROUND_FLOOR: i32 = 61;
const MIDGROUND_FLOOR: i32 = 62;

// The back wall, left to right.
const SHELVES: i32 = 3;
/// They're taller than the screen: the tops are out of sight.
const SHELF_Y: i32 = BACKGROUND_FLOOR - cabinet_h(SHELVES);
const LEFT_SHELF_X: i32 = -35;
const RIGHT_SHELF_X: i32 = 285;
/// The two pictures left of the window, in frames the same size.
const PICTURE_XS: [i32; 2] = [42, 71];
const PICTURE_W: i32 = 27;
const PICTURE_H: i32 = 34;
const DESK_X: i32 = 105;
const DESK_Y: i32 = BACKGROUND_FLOOR - DESK_H;
const MONITOR_X: i32 = 153;
const MONITOR_Y: i32 = DESK_Y - MONITOR_H;
const LAMP_X: i32 = 192;
const LAMP_Y: i32 = DESK_Y - 27;
const DRAWERS_X: i32 = 233;
const DRAWERS_Y: i32 = BACKGROUND_FLOOR - SMALL_DRAWERS_H;
const PORTRAIT_X: i32 = 234;
const CLOCK_X: i32 = 262;

/// The window's opening, over the desk, running off the top of the screen.
const WINDOW_X: i32 = 111;
const WINDOW_Y: i32 = -10;
const WINDOW_W: i32 = 112;
const WINDOW_H: i32 = 34;
/// Its three panes, the lines round them included: left edge from the
/// window's, and width.
const PANES: [(i32, i32); 3] = [(0, 37), (38, 36), (75, 37)];
/// Two rows, the frame's bottom line included: thinner than other rooms', so
/// that the monitor's stand shows up against it.
const SILL_Y: i32 = WINDOW_Y + WINDOW_H + 1;
const SILL_PLANT_Y: i32 = SILL_Y;

/// The chair and its footstool, on the midground: in front of the desk when
/// that's in the middle of the screen.
const FOOTSTOOL_X: i32 = 155;
const FOOTSTOOL_Y: i32 = MIDGROUND_FLOOR - FOOTSTOOL_H;
const CHAIR_X: i32 = 186;
const CHAIR_Y: i32 = MIDGROUND_FLOOR - CHAIR_H;

/// The cat bed, under the pictures when those are in the middle. It's level
/// with the chair: further back than where the cat walks.
const CAT_BED_WORLD_X: i32 = 57;
const CAT_BED_Y: i32 = MIDGROUND_FLOOR - 12;
/// How much further up that is than other rooms' beds.
const CAT_BED_RAISE: i32 = 2;
const CAT_BED_X: i32 = CAT_BED_WORLD_X + 29;

const CHAIR_PERCH: u8 = 0;
const PERCHES: &[Perch] = &[
    Perch {
        layer: Layer::Midground,
        x_min: CHAIR_X + 16,
        x_max: CHAIR_X + 19,
        top_y: CHAIR_Y + CHAIR_SEAT_Y + 1,
        snug: true,
        lie_dx: 0,
    },
    Perch {
        layer: Layer::Midground,
        x_min: FOOTSTOOL_X + 14,
        x_max: FOOTSTOOL_X + 18,
        top_y: FOOTSTOOL_Y + FOOTSTOOL_SEAT_Y + 1,
        snug: false,
        // Any overhang goes on the right, across to the chair's seat.
        lie_dx: 11,
    },
];

const _: () = assert!(DESK_X + DESK_W < DRAWERS_X && FOOTSTOOL_X + 30 < CHAIR_X);

pub struct StudyScene {
    base: LocationScene,
    clock: ClockWidget,
    screen: MonitorScreen,
}

impl StudyScene {
    pub fn new() -> Self {
        let mut base = LocationScene::new(WORLD_WIDTH, Point::new(CHAR_WORLD_X, CHAR_WORLD_Y));
        base.environment.set_background_parallax(BACKGROUND_PARALLAX);
        base.visit_anchor_x = CHAR_WORLD_X;
        Self { base, clock: ClockWidget::new(CLOCK_X, 1), screen: MonitorScreen::new() }
    }

    fn draw_window(&self, ctx: &GameContext, renderer: &mut Renderer, bg: i32) {
        let x = WINDOW_X - bg;
        black_out_wall(renderer, x, WINDOW_Y, WINDOW_W, WINDOW_H);
        self.base.window_rain.draw(renderer, x + 1, WINDOW_Y + 1);
        // The uprights between the panes, over the rain on the glass.
        for pane in &PANES[1..] {
            renderer.fill_rect_off(Point::new(x + pane.0 - 2, WINDOW_Y), Size::new(3, WINDOW_H as u32));
        }
        for (px, w) in PANES {
            draw_window_cold(renderer, ctx.temperature, x + px, WINDOW_Y, w, WINDOW_H);
            renderer.draw_rect(Point::new(x + px, WINDOW_Y), Size::new(w as u32, WINDOW_H as u32), false);
        }
        let (w, h) = (WINDOW_W as u32, WINDOW_H as u32);
        renderer.draw_rect(Point::new(x - 2, WINDOW_Y - 2), Size::new(w + 4, h + 4), false);
        renderer.draw_rect(Point::new(x - 3, SILL_Y), Size::new(w + 6, 2), true);
    }

    fn draw_picture(renderer: &mut Renderer, art: &Sprite, x: i32) {
        renderer.draw_rect(Point::new(x, 0), Size::new(PICTURE_W as u32, PICTURE_H as u32), false);
        let inset = (PICTURE_W - art.width as i32) / 2;
        renderer.draw_sprite(art, Point::new(x + inset, 2), SpriteOpts::default());
    }

    fn draw_background(&self, ctx: &GameContext, renderer: &mut Renderer) {
        let bg = self.base.environment.camera_offset(Layer::Background);
        self.draw_window(ctx, renderer, bg);
        self.clock.draw(renderer, bg);
        for (art, x) in [&ART_CAT5, &ART_CAT4].into_iter().zip(PICTURE_XS) {
            Self::draw_picture(renderer, art, x - bg);
        }
        draw_cat_portrait(renderer, PORTRAIT_X - bg, 1);
        for x in [LEFT_SHELF_X, RIGHT_SHELF_X] {
            draw_tall_bookshelf(renderer, x - bg, SHELF_Y, SHELVES);
        }
        draw_small_drawers(renderer, DRAWERS_X - bg, DRAWERS_Y);
        // The sill is behind everything on the desk.
        self.base.draw_plants_where(ctx, renderer, PlantLayer::Background, |y| y == SILL_PLANT_Y);
        draw_desk(renderer, DESK_X - bg, DESK_Y, self.screen.lights());
        draw_monitor(renderer, MONITOR_X - bg, MONITOR_Y);
        let (sx, sy) = MONITOR_SCREEN_AT;
        self.screen.draw(renderer, MONITOR_X + sx - bg, MONITOR_Y + sy);
        draw_desk_lamp(renderer, LAMP_X - bg, LAMP_Y);
        self.base.draw_plants_where(ctx, renderer, PlantLayer::Background, |y| y != SILL_PLANT_Y);
    }
}

impl Scene for StudyScene {
    fn enter(&mut self, ctx: &mut GameContext) {
        self.base.enter(ctx, SceneId::Study, PLANT_SURFACES);
        self.base.window_rain.set_glass(Glass::of_window(WINDOW_Y, WINDOW_W, WINDOW_H));
        ctx.cat_bed_x = Some(CAT_BED_X);
        ctx.cat_bed_span = Some((CAT_BED_WORLD_X, CAT_BED_WORLD_X + CAT_BED_RIM_WIDTH));
        ctx.cat_bed_raise = CAT_BED_RAISE;
        ctx.perches = PERCHES;
        self.clock.set_time(ctx.time_hours, ctx.time_minutes);
        self.screen.start(ctx);
    }

    fn exit(&mut self, ctx: &mut GameContext) {
        self.base.exit(ctx);
        ctx.cat_bed_x = None;
        ctx.cat_bed_span = None;
        ctx.cat_bed_raise = 0;
    }

    fn update(&mut self, ctx: &mut GameContext, buttons: &mut Buttons, dt: f32) -> Option<SceneId> {
        let next = self.base.update(ctx, buttons, dt);
        self.clock.set_time(ctx.time_hours, ctx.time_minutes);
        self.screen.update(ctx, dt);
        next
    }

    fn tick_background(&mut self, ctx: &mut GameContext, dt: f32) {
        self.base.tick_background(ctx, dt);
        self.clock.set_time(ctx.time_hours, ctx.time_minutes);
        self.screen.update(ctx, dt);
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
        self.draw_background(ctx, renderer);

        let mg = self.base.environment.camera_offset(Layer::Midground);
        draw_footstool(renderer, FOOTSTOOL_X - mg, FOOTSTOOL_Y);
        draw_chair(renderer, CHAIR_X - mg, CHAIR_Y);
        self.base.draw_plants(ctx, renderer, PlantLayer::Midground);
        // Up on the furniture the cat is behind the front plants, and in the
        // chair behind its armrest too.
        if let Some(at) = ctx.perch {
            self.base.draw_character(renderer, ctx);
            if at.idx == CHAIR_PERCH {
                draw_chair_armrest(renderer, CHAIR_X - mg, CHAIR_Y);
            }
        }

        // The bed is behind the front plants and a passing cat, but over a cat
        // asleep in it.
        let bed_x = CAT_BED_WORLD_X - self.base.environment.camera_offset(Layer::Foreground);
        let in_bed = self.base.cat_bed_taken(ctx);
        if in_bed && ctx.perch.is_none() {
            self.base.draw_character(renderer, ctx);
        }
        draw_cat_bed_rim_at(renderer, bed_x, CAT_BED_Y);
        self.base.draw_plants(ctx, renderer, PlantLayer::Foreground);
        if !in_bed && ctx.perch.is_none() {
            self.base.draw_character(renderer, ctx);
        }
        self.base.draw_overlay(ctx, renderer);
    }
}
