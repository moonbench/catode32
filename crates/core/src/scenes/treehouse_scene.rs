use embedded_graphics::prelude::{Point, Size};

use crate::{
    board::DISPLAY_H,
    cold::{draw_icicles, Icicle},
    assets::{
        furniture::{draw_cat_bed_rim, CAT_BED_RIM_WIDTH, TELESCOPE, TRIPOD, TRIPOD_UNDER_TUBE},
        holiday::{PUMPKIN_LARGE_LOOK, PUMPKIN_SMALL_LOOK, PUMPKIN_TALL_LOOK},
        nature::COBWEB,
    },
    context::GameContext,
    entities::{
        spider::{self, Spider},
        splash::RainSplashes,
    },
    environment::Layer,
    gardening_ui::PlantSurface,
    holiday_decor::{draw_light_string, Anim, Blocker, DecorSpec, HolidayDecorSet, RoomDecor},
    holidays::Holiday,
    location_scene::LocationScene,
    plant_system::PlantLayer,
    render::{Renderer, SpriteOpts},
    scene::SceneId,
    scenes::room::{Room, RoomScene},
};

const PLANT_SURFACES: &[PlantSurface] = &[
    PlantSurface { y_snap: 63, layer: PlantLayer::Foreground, x_min: 0, x_max: 0 },
    PlantSurface { y_snap: 59, layer: PlantLayer::Midground,  x_min: 0, x_max: 0 },
];

pub(crate) const WORLD_WIDTH: i32 = 256;
const CHAR_WORLD_X: i32 = 64;
const CHAR_WORLD_Y: i32 = 64;
const CAT_BED_WORLD_X: i32 = 130;
const COBWEB_WORLD_X: i32 = 156;
/// Where a spider's strand hangs, just left of the cobweb.
const SPIDER_WORLD_X: i32 = COBWEB_WORLD_X - 3;
/// Midground x of the telescope's tripod's middle: on the back of the
/// platform, in view on arrival but not behind the cat, clear of the bed
/// and the cobweb.
const TELESCOPE_MID_X: i32 = 104;
/// The camera that sets the telescope mid-screen: its eyepiece shows the
/// sky above it there.
pub(crate) fn telescope_camera_x() -> i32 {
    ((TELESCOPE_MID_X - 64) as f32 / crate::environment::PARALLAX[Layer::Midground as usize]) as i32
}
/// Its feet stand just above the back platform's top line (row 57).
const TELESCOPE_FEET_Y: i32 = 56;
/// How far the tube reaches from the tripod's middle, either way.
const TELESCOPE_REACH: i32 = TRIPOD_UNDER_TUBE.0 + TRIPOD.width as i32 / 2;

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
        // The telescope's spot, owned or not, so decorations don't move
        // when one is bought.
        Blocker { layer: PlantLayer::Midground, y_snap: DECOR_FLOORS[1].y_snap, x0: TELESCOPE_MID_X - TELESCOPE_REACH - 2, x1: TELESCOPE_MID_X + TELESCOPE_REACH + 3 },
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

/// The back edge of the platform's boards.
const BOARDS_Y: i32 = 57;

pub struct Treehouse {
    spider: Option<Spider>,
    splashes: RainSplashes,
}

pub type TreehouseScene = RoomScene<Treehouse>;

impl Treehouse {
    fn draw_platform_fg(renderer: &mut Renderer, base: &LocationScene) {
        let fg_offset = base.environment.camera_offset(Layer::Foreground);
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

    fn draw_platform_mid(&self, renderer: &mut Renderer, base: &LocationScene) {
        let mg_offset = base.environment.camera_offset(Layer::Midground);
        let sx = (0 - mg_offset).max(0);
        let ex = (300 - mg_offset).min(128);
        if sx >= ex {
            return;
        }
        // The boards hide the sky, and the rain and snow falling in it, from
        // their back edge down.
        renderer.fill_rect_off(Point::new(sx, BOARDS_Y), Size::new((ex - sx) as u32, (DISPLAY_H - BOARDS_Y) as u32));
        renderer.draw_line(Point::new(sx, BOARDS_Y), Point::new(ex, BOARDS_Y));
        // The branches keep the rain off all but the back edge.
        self.splashes.draw(renderer, Layer::Midground, BOARDS_Y - 1, &base.environment);
        for &world_x in &[20, 90, 160, 230] {
            let px = world_x - mg_offset;
            if sx <= px && px <= ex {
                renderer.draw_line(Point::new(px, BOARDS_Y), Point::new(px, 59));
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
}

// Foreground world-x of the cat bed interior; sleep/nap behaviors read this
// so the cat can walk to the bed and get the in-bed comfort bonus.
const CAT_BED_X: i32 = 150;

impl Room for Treehouse {
    const SCENE_ID: SceneId = SceneId::Treehouse;
    const WORLD_WIDTH: i32 = WORLD_WIDTH;
    const START: Point = Point::new(CHAR_WORLD_X, CHAR_WORLD_Y);
    const PLANT_SURFACES: &'static [PlantSurface] = PLANT_SURFACES;

    fn new() -> Self {
        Self { spider: None, splashes: RainSplashes::new() }
    }

    fn enter(&mut self, ctx: &mut GameContext, base: &mut LocationScene) {
        base.set_holiday_decor(ctx, &HOLIDAY_DECOR);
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
        ctx.cat_bed_x = None;
        ctx.cat_bed_span = None;
        #[cfg(feature = "ble")]
        crate::social_link::stop_session(ctx, crate::social_link::Listen::Passive);
    }

    fn tick(&mut self, _ctx: &mut GameContext, base: &LocationScene, dt: f32) {
        if let Some(spider) = &mut self.spider {
            spider.update(dt);
        }
        self.splashes.update(dt, base.sky.rain_heaviness(), &[Layer::Midground], &base.environment);
    }

    fn draw(&self, ctx: &GameContext, renderer: &mut Renderer, base: &LocationScene) {
        self.draw_platform_mid(renderer, base);
        let mg = base.environment.camera_offset(Layer::Midground);
        if crate::visit_world::shown_telescope(ctx) {
            let hours = ctx.time_hours as f32 + ctx.time_minutes as f32 / 60.0;
            draw_telescope(renderer, TELESCOPE_MID_X - mg, hours, ctx.moon_age());
        }
        draw_icicles(renderer, ctx.temperature, -mg, 0, ICICLES);
        if ctx.holidays().has(Holiday::WinterFest) {
            // Two swags of lights between the trunks, up in the branches.
            let mid = (TRUNK_LEFT_EDGE + TRUNK_RIGHT_EDGE) / 2;
            let t = base.decor_ms();
            draw_light_string(renderer, TRUNK_LEFT_EDGE - mg, mid - mg, 0, 7, t);
            draw_light_string(renderer, mid - mg, TRUNK_RIGHT_EDGE - mg, 0, 7, t);
        }
        base.draw_layer(ctx, renderer, PlantLayer::Midground);
        Self::draw_platform_fg(renderer, base);
        base.draw_layer(ctx, renderer, PlantLayer::Foreground);
        base.draw_character(renderer, ctx);
        let fg_offset = base.environment.camera_offset(Layer::Foreground);
        draw_cat_bed_rim(renderer, CAT_BED_WORLD_X - fg_offset);
    }
}

/// The telescope on its tripod, the tripod's middle at screen x `mid`.
/// While the moon (`moon_age` through its cycle) is rising on the left (the
/// first half of its arc) the tube points up that way; the rest of the
/// time, up to the right.
fn draw_telescope(renderer: &mut Renderer, mid: i32, hours: f32, moon_age: f32) {
    let left = (0.0..0.5).contains(&crate::sky::moon_arc(hours, moon_age));
    let tripod_x = mid - TRIPOD.width as i32 / 2;
    let top = TELESCOPE_FEET_Y + 1 - TRIPOD.height as i32 - TRIPOD_UNDER_TUBE.1;
    let tube_x = if left {
        // Mirrored about the tripod's middle column.
        tripod_x + TRIPOD.width as i32 + TRIPOD_UNDER_TUBE.0 - TELESCOPE.width as i32
    } else {
        tripod_x - TRIPOD_UNDER_TUBE.0
    };
    renderer.draw_sprite(&TELESCOPE, Point::new(tube_x, top), SpriteOpts { mirror_h: left, ..Default::default() });
    renderer.draw_sprite(&TRIPOD, Point::new(tripod_x, top + TRIPOD_UNDER_TUBE.1), SpriteOpts::default());
}
