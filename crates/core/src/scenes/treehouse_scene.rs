use embedded_graphics::prelude::{Point, Size};

use crate::{
    cold::{draw_icicles, Icicle},
    assets::{
        furniture::{draw_cat_bed_rim, CAT_BED_RIM_WIDTH},
        holiday::{PUMPKIN_LARGE_LOOK, PUMPKIN_SMALL_LOOK, PUMPKIN_TALL_LOOK},
        nature::COBWEB,
    },
    context::GameContext,
    entities::spider::{self, Spider},
    environment::Layer,
    gardening_ui::PlantSurface,
    holiday_decor::{draw_light_string, Anim, Blocker, DecorSpec, HolidayDecorSet, RoomDecor},
    holidays::Holiday,
    input::Buttons,
    location_scene::LocationScene,
    plant_system::PlantLayer,
    render::{Renderer, SpriteOpts},
    scene::{Scene, SceneId},
};

const PLANT_SURFACES: &[PlantSurface] = &[
    PlantSurface { y_snap: 63, layer: PlantLayer::Foreground, x_min: 0, x_max: 0 },
    PlantSurface { y_snap: 59, layer: PlantLayer::Midground,  x_min: 0, x_max: 0 },
];

const WORLD_WIDTH: i32 = 256;
const CHAR_WORLD_X: i32 = 64;
const CHAR_WORLD_Y: i32 = 64;
const CAT_BED_WORLD_X: i32 = 130;
const COBWEB_WORLD_X: i32 = 156;
/// Where a spider's strand hangs, just left of the cobweb.
const SPIDER_WORLD_X: i32 = COBWEB_WORLD_X - 3;

/// Where holiday decorations stand: on the platform, clear of the trunks
/// at either end.
const DECOR_FLOORS: &[PlantSurface] = &[
    PlantSurface { y_snap: 63, layer: PlantLayer::Foreground, x_min: 22, x_max: 222 },
    PlantSurface { y_snap: 59, layer: PlantLayer::Midground,  x_min: 14, x_max: 190 },
];
/// Midground x of the two tree trunks' inner edges, where the winter
/// lights hang between.
const TRUNK_LEFT_EDGE: i32 = 9;
const TRUNK_RIGHT_EDGE: i32 = 180;
static HOLIDAY_DECOR: RoomDecor = RoomDecor {
    tag: 2,
    world_width: WORLD_WIDTH,
    floors: DECOR_FLOORS,
    blockers: &[
        Blocker { layer: PlantLayer::Foreground, y_snap: DECOR_FLOORS[0].y_snap, x0: CAT_BED_WORLD_X - 2, x1: CAT_BED_WORLD_X + CAT_BED_RIM_WIDTH + 2 },
        Blocker { layer: PlantLayer::Midground, y_snap: DECOR_FLOORS[1].y_snap, x0: TRUNK_RIGHT_EDGE, x1: TRUNK_RIGHT_EDGE + 10 },
    ],
    sets: &[HolidayDecorSet {
        holiday: Holiday::WitchMoon,
        specs: &[
            DecorSpec { looks: &[&PUMPKIN_LARGE_LOOK, &PUMPKIN_TALL_LOOK], floors: &[0, 1], x: 200, jitter: 20, next_to: None, chance: 100, anim: Anim::LitAtNight },
            DecorSpec { looks: &[&PUMPKIN_SMALL_LOOK, &PUMPKIN_TALL_LOOK], floors: &[1, 0], x: 60, jitter: 30, next_to: None, chance: 70, anim: Anim::LitAtNight },
        ],
    }],
};

/// Icicles hanging from the branches overhead, in a few bunches between
/// the trunks (midground x), clear of the cobweb.
const ICICLES: &[Icicle] = &[
    Icicle { x: 28, late: 1 },
    Icicle { x: 33, late: 0 },
    Icicle { x: 38, late: 2 },
    Icicle { x: 92, late: 2 },
    Icicle { x: 97, late: 0 },
    Icicle { x: 103, late: 1 },
    Icicle { x: 108, late: 2 },
    Icicle { x: 138, late: 1 },
    Icicle { x: 144, late: 0 },
];

pub struct TreehouseScene {
    base: LocationScene,
    spider: Option<Spider>,
}

impl TreehouseScene {
    pub fn new() -> Self {
        Self {
            base: LocationScene::new(WORLD_WIDTH, Point::new(CHAR_WORLD_X, CHAR_WORLD_Y)),
            spider: None,
        }
    }

    fn draw_platform_fg(&self, renderer: &mut Renderer) {
        let fg_offset = self.base.environment.camera_offset(Layer::Foreground);
        let sx = (0 - fg_offset).max(0);
        let ex = (WORLD_WIDTH - fg_offset).min(128);
        if sx >= ex {
            return;
        }
        for py in [59, 61] {
            renderer.draw_line(Point::new(sx, py), Point::new(ex, py));
        }
        for &world_x in &[10, 80, 160, 245] {
            let px = world_x - fg_offset;
            if sx <= px && px <= ex {
                renderer.draw_line(Point::new(px, 59), Point::new(px, 63));
            }
        }
    }

    fn draw_platform_mid(&self, renderer: &mut Renderer) {
        let mg_offset = self.base.environment.camera_offset(Layer::Midground);
        let sx = (0 - mg_offset).max(0);
        let ex = (300 - mg_offset).min(128);
        if sx >= ex {
            return;
        }
        renderer.draw_line(Point::new(sx, 57), Point::new(ex, 57));
        for &world_x in &[20, 90, 160, 230] {
            let px = world_x - mg_offset;
            if sx <= px && px <= ex {
                renderer.draw_line(Point::new(px, 57), Point::new(px, 59));
            }
        }
        // Tree trunks framing the platform
        renderer.fill_rect_off(Point::new(0 - mg_offset - 1, -1), Size::new(10, 61));
        renderer.fill_rect_off(Point::new(180 - mg_offset, -1), Size::new(10, 61));
        renderer.draw_rect(Point::new(0 - mg_offset - 1, -1), Size::new(10, 61), false);
        renderer.draw_rect(Point::new(180 - mg_offset, -1), Size::new(10, 61), false);
        // Cobweb tucked in the top-right corner of the platform.
        renderer.draw_sprite(
            &COBWEB,
            Point::new(COBWEB_WORLD_X - mg_offset, 0),
            SpriteOpts::default(),
        );
        if let Some(spider) = &self.spider {
            spider.draw(renderer, mg_offset);
        }
    }

    fn tick_spider(&mut self, dt: f32) {
        if let Some(spider) = &mut self.spider {
            spider.update(dt);
        }
    }
}

// Foreground world-x of the cat bed interior; sleep/nap behaviors read this
// so the cat can walk to the bed and get the in-bed comfort bonus.
const CAT_BED_X: i32 = 150;

impl Scene for TreehouseScene {
    fn enter(&mut self, ctx: &mut GameContext) {
        self.base.enter(ctx, SceneId::Treehouse, PLANT_SURFACES);
        self.base.set_holiday_decor(ctx, &HOLIDAY_DECOR);
        // Walkable strip is inset from the tree-trunk frames.
        ctx.scene_x_min = 20;
        ctx.scene_x_max = 236;
        ctx.cat_bed_x = Some(CAT_BED_X);
        ctx.cat_bed_span = Some((CAT_BED_WORLD_X, CAT_BED_WORLD_X + CAT_BED_RIM_WIDTH));
        self.spider = spider::maybe_spawn(ctx, SPIDER_WORLD_X);
        // Listen for other pets nearby.
        #[cfg(feature = "ble")]
        crate::social_link::start_session(ctx, crate::social_link::Listen::Passive);
    }

    fn exit(&mut self, ctx: &mut GameContext) {
        self.base.exit(ctx);
        ctx.cat_bed_x = None;
        ctx.cat_bed_span = None;
        #[cfg(feature = "ble")]
        crate::social_link::stop_session(ctx, crate::social_link::Listen::Passive);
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
        self.tick_spider(dt);
        None
    }

    fn tick_background(&mut self, ctx: &mut GameContext, dt: f32) {
        self.base.tick_background(ctx, dt);
        self.tick_spider(dt);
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
        // Open-air, sky visible.
        self.base.draw_sky(renderer, ctx);
        self.base.environment.draw_layer(renderer, Layer::Background);
        self.base.environment.draw_layer(renderer, Layer::Midground);
        self.draw_platform_mid(renderer);
        let mg = self.base.environment.camera_offset(Layer::Midground);
        draw_icicles(renderer, ctx.temperature, -mg, 0, ICICLES);
        if ctx.holidays().has(Holiday::WinterFest) {
            // Two swags of lights between the trunks, up in the branches.
            let mid = (TRUNK_LEFT_EDGE + TRUNK_RIGHT_EDGE) / 2;
            let t = self.base.decor_ms();
            draw_light_string(renderer, TRUNK_LEFT_EDGE - mg, mid - mg, 0, 7, t);
            draw_light_string(renderer, mid - mg, TRUNK_RIGHT_EDGE - mg, 0, 7, t);
        }
        self.base.draw_plants(ctx, renderer, PlantLayer::Midground);
        self.base.draw_decor(ctx, renderer, PlantLayer::Midground);
        self.base.environment.draw_layer(renderer, Layer::Foreground);
        self.draw_platform_fg(renderer);
        self.base.draw_plants(ctx, renderer, PlantLayer::Foreground);
        self.base.draw_decor(ctx, renderer, PlantLayer::Foreground);
        self.base.draw_character(renderer, ctx);
        let fg_offset = self.base.environment.camera_offset(Layer::Foreground);
        draw_cat_bed_rim(renderer, CAT_BED_WORLD_X - fg_offset);
        self.base.draw_overlay(ctx, renderer);
    }
}
