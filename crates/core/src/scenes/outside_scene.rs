use embedded_graphics::prelude::Point;
use crate::assets::holiday::{
    BLOOM_FLOWER_1, BLOOM_FLOWERS_NEAR, LEAF_PILE_LOOK, LEAF_PILE_SIZES, PUMPKIN_LARGE_LOOK, PUMPKIN_SMALL_LOOK,
    PUMPKIN_TALL_LOOK, PUMPKIN_TINY_LOOK,
};
use crate::assets::nature::{ANEMOMETER, WEATHER_STATION, WEATHER_STATION_BROKEN, WIND_VANE};
use heapless::Vec;

use crate::{
    context::GameContext,
    entities::{
        critters::{self, CritterKind, CritterScene, Critters},
        flyer::FlyerKind,
        jumper::JumperKind,
        leaf_pile::LeafPile,
        leaves::Leaves,
        snow::Snow,
        splash::RainSplashes,
    },
    environment::Layer,
    gardening_ui::PlantSurface,
    holiday_decor::{Anim, Blocker, DecorSpec, HolidayDecorSet, Look, Near, RoomDecor},
    holidays::{self, Holiday},
    location_scene::LocationScene,
    plant_system::PlantLayer,
    rand::{rand_bool, rand_range_f32, rand_range_u32},
    render::{Renderer, SpriteOpts},
    scene::SceneId,
    scenes::room::{Room, RoomScene},
    time_system::{Season, Weather},
};

const MAX_RESPAWN_TIMERS: usize = critters::MAX_CRITTERS;
/// Seconds until each critter that a change of weather or the time of day
/// brings out turns up.
const ARRIVE_MIN_S: f32 = 10.0;
const ARRIVE_MAX_S: f32 = 90.0;
const JUMPER_RESPAWN_CHANCE: f32 = 0.6;
const JUMPER_RESPAWN_MIN_S: f32 = 5.0;
const JUMPER_RESPAWN_MAX_S: f32 = 90.0;

/// `x_max: 0` runs each surface as far as its layer pans, so these grow with
/// `WORLD_WIDTH`.
const PLANT_SURFACES: &[PlantSurface] = &[
    PlantSurface { y_snap: 63, layer: PlantLayer::Foreground, x_min: 0, x_max: 0 },
    PlantSurface { y_snap: 61, layer: PlantLayer::Midground,  x_min: 0, x_max: 0 },
    PlantSurface { y_snap: 56, layer: PlantLayer::Background, x_min: 0, x_max: 0 },
];

pub(crate) const WORLD_WIDTH: i32 = 384;
const CHAR_WORLD_X: i32 = 64;
const CHAR_WORLD_Y: i32 = 64;

/// A grass tuft as pixel offsets from its anchor on the ground row.
type Tuft = &'static [(i32, i32)];

const TUFT_FULL: Tuft = &[(0, 0), (0, -1), (0, -2), (-2, 0), (2, 0), (-3, -1), (3, -1)];
const TUFT_HALF: Tuft = &[(0, 0), (0, -1), (0, -2), (-2, 0), (-3, -1)];
/// `TUFT_HALF` mirrored, leaning right, so the half tufts don't all match.
const TUFT_HALF_FLIP: Tuft = &[(0, 0), (0, -1), (0, -2), (2, 0), (3, -1)];
const TUFT_SMALL: Tuft = &[(0, 0), (0, -1), (2, 0)];
/// At the foot of the weather station, either side of its pole.
const TUFT_STATION: Tuft = &[(-2, 0), (-2, -1), (-2, -2), (2, 0)];

/// Draw `tuft` at screen `x`, standing on row `y` and bent by the wind.
fn draw_tuft(renderer: &mut Renderer, tuft: Tuft, x: i32, y: i32, bend: f32) {
    let height = 1 - tuft.iter().map(|&(_, dy)| dy).min().unwrap_or(0);
    for &(dx, dy) in tuft {
        let shift = crate::wind::row_shift(bend, -dy, height);
        renderer.draw_pixel(Point::new(x + dx + shift, y + dy), true);
    }
}

struct GrassLayer {
    /// Ground row the tufts stand on.
    ground_y: i32,
    /// World x and shape of each tuft.
    tufts: &'static [(i32, Tuft)],
}

/// Grass tufts per layer, indexed by `Layer`. Each layer only scrolls part of
/// the world (parallax), so its x's stay within what that layer can show:
/// fg 0..384, mg 0..281, bg 0..204. Ground rows match the bottom of plant
/// pots on each `PLANT_SURFACES` entry (fg sits on the screen's bottom row).
/// Smaller tufts go farther back.
const GRASS: [GrassLayer; 3] = [
    GrassLayer {
        ground_y: 55,
        // Kept clear of the weather station, which has its own grass.
        tufts: &[
            (11, TUFT_HALF), (28, TUFT_SMALL), (70, TUFT_HALF_FLIP), (109, TUFT_SMALL),
            (128, TUFT_HALF), (151, TUFT_SMALL), (166, TUFT_HALF_FLIP), (199, TUFT_SMALL),
        ],
    },
    GrassLayer {
        ground_y: 60,
        tufts: &[
            (15, TUFT_FULL), (49, TUFT_SMALL), (96, TUFT_HALF_FLIP),
            (118, TUFT_FULL), (163, TUFT_SMALL), (197, TUFT_HALF),
            (229, TUFT_SMALL), (254, TUFT_FULL), (276, TUFT_HALF_FLIP),
        ],
    },
    GrassLayer {
        ground_y: 63,
        tufts: &[
            (4, TUFT_FULL), (37, TUFT_HALF), (58, TUFT_FULL), (103, TUFT_HALF_FLIP),
            (149, TUFT_FULL), (171, TUFT_HALF), (226, TUFT_FULL),
            (262, TUFT_HALF_FLIP), (291, TUFT_FULL), (318, TUFT_SMALL),
            (342, TUFT_HALF), (371, TUFT_FULL),
        ],
    },
];

/// The horizon: a sparse scatter of single pixels where the far-off ground
/// meets the sky, just above the tops of the background grass (its tufts
/// stand on row 55 and reach row 53). Scrolls with the background layer,
/// like the stars, and leaves a gap around the weather station's pole.
const HORIZON_Y: i32 = 51;
/// Out of 256: roughly one column in nine gets a dot.
const HORIZON_DENSITY: u32 = 28;

/// Whether background-layer column `x` has a horizon dot. A hash rather than
/// a pattern so the spacing looks scattered, and never two side by side.
fn horizon_dot(x: i32) -> bool {
    fn hit(x: i32) -> bool {
        let mut h = x as u32;
        h ^= h >> 16;
        h = h.wrapping_mul(0x7feb_352d);
        h ^= h >> 15;
        h = h.wrapping_mul(0x846c_a68b);
        h ^= h >> 16;
        (h >> 24) < HORIZON_DENSITY
    }
    hit(x) && !hit(x - 1)
}

/// Weather station's ground point (foot of the pole), in background-layer
/// coordinates. Background parallax is 0.3, so with the camera at 0 the
/// layer shows x 0..127 and fully scrolled it shows 76..203: the station is
/// off screen on arrival and comes into view near the right end of the yard.
const STATION_X: i32 = 184;
/// The background plant surface.
const STATION_GROUND_Y: i32 = 56;
/// Extra pole length lifting the station head (and the broken one's bend)
/// above the ground point.
const STATION_RISE: i32 = 10;
/// How far the station reaches either side of `STATION_X`.
const STATION_LEFT: i32 = 10;
const STATION_RIGHT: i32 = 8;
/// Jack-o'-lanterns for the witch moon: three to six about the yard, tiny
/// ones out back.
const PUMPKINS: &[&Look] = &[&PUMPKIN_LARGE_LOOK, &PUMPKIN_TALL_LOOK];
const LITTLE_PUMPKIN: &[&Look] = &[&PUMPKIN_SMALL_LOOK];
const TINY_PUMPKIN: &[&Look] = &[&PUMPKIN_TINY_LOOK];
const LEAF_PILE: &[&Look] = &[&LEAF_PILE_LOOK];
/// `PLANT_SURFACES` indices, for the decorations' floors.
const FG: u8 = 0;
const MG: u8 = 1;
const BG: u8 = 2;
static HOLIDAY_DECOR: RoomDecor = RoomDecor {
    tag: 1,
    world_width: WORLD_WIDTH,
    floors: PLANT_SURFACES,
    blockers: &[Blocker {
        layer: PlantLayer::Background,
        y_snap: PLANT_SURFACES[BG as usize].y_snap,
        x0: STATION_X - STATION_LEFT,
        x1: STATION_X + STATION_RIGHT + 1,
    }],
    sets: &[HolidayDecorSet {
        holiday: Holiday::WitchMoon,
        specs: &[
            DecorSpec { looks: TINY_PUMPKIN, floors: &[BG], x: 50, jitter: 35, next_to: None, chance: 100, anim: Anim::Still },
            DecorSpec { looks: TINY_PUMPKIN, floors: &[BG], x: 125, jitter: 25, next_to: None, chance: 50, anim: Anim::Still },
            DecorSpec { looks: PUMPKINS, floors: &[FG, MG], x: 36, jitter: 24, next_to: None, chance: 100, anim: Anim::LitAtNight },
            DecorSpec { looks: PUMPKINS, floors: &[MG, FG], x: 120, jitter: 40, next_to: None, chance: 100, anim: Anim::LitAtNight },
            DecorSpec { looks: PUMPKINS, floors: &[FG, MG], x: 250, jitter: 45, next_to: None, chance: 60, anim: Anim::LitAtNight },
            DecorSpec { looks: PUMPKINS, floors: &[MG, FG], x: 225, jitter: 35, next_to: None, chance: 50, anim: Anim::LitAtNight },
            // A little one keeping the front pumpkin company.
            DecorSpec { looks: LITTLE_PUMPKIN, floors: &[], x: 0, jitter: 2, next_to: Some(Near::Beside(2, 26)), chance: 40, anim: Anim::LitAtNight },
        ],
    }, HolidayDecorSet {
        holiday: Holiday::FallLeaves,
        specs: &[
            // Out front, where the cat can get at it (the room draws it).
            DecorSpec { looks: LEAF_PILE, floors: &[FG], x: 170, jitter: 70, next_to: None, chance: 100, anim: Anim::Room },
        ],
    }],
};

/// How quickly the cups' speed follows the weather, per second.
const SPIN_EASE: f32 = 0.5;

/// When in the day a critter is about.
#[derive(Clone, Copy, PartialEq, Eq)]
enum When {
    Day,
    Night,
    Any,
}

/// The weather a critter comes out in.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Likes {
    AnyWeather,
    /// Not rain, storms or snow.
    Dry,
    /// Rain and storms.
    Wet,
}

struct CritterSpec {
    kind: CritterKind,
    seasons: &'static [Season],
    spawn_weight: f32,
    max_spawn: u32,
    when: When,
    likes: Likes,
    /// Chance each one is on the midground rather than the foreground.
    midground: f32,
}

impl CritterSpec {
    fn about(&self, ctx: &GameContext) -> bool {
        let time_ok = match self.when {
            When::Day => ctx.is_daytime(),
            When::Night => !ctx.is_daytime(),
            When::Any => true,
        };
        let weather_ok = match self.likes {
            Likes::AnyWeather => true,
            Likes::Dry => !ctx.weather.is_bad(),
            Likes::Wet => matches!(ctx.weather, Weather::Rain | Weather::Storm),
        };
        time_ok && weather_ok && self.seasons.contains(&ctx.season)
    }

    fn layer(&self, rng: &mut u32) -> Layer {
        if rand_bool(rng, self.midground) {
            Layer::Midground
        } else {
            Layer::Foreground
        }
    }
}

const CRITTER_SPECS: &[CritterSpec] = &[
    CritterSpec {
        kind: CritterKind::Flyer(FlyerKind::Butterfly),
        seasons: &[Season::Spring, Season::Summer],
        spawn_weight: 0.65,
        max_spawn: 5,
        when: When::Day,
        likes: Likes::Dry,
        midground: 0.5,
    },
    CritterSpec {
        kind: CritterKind::Flyer(FlyerKind::Moth),
        seasons: &[Season::Spring, Season::Summer, Season::Fall],
        spawn_weight: 0.55,
        max_spawn: 4,
        when: When::Night,
        likes: Likes::Dry,
        midground: 0.5,
    },
    CritterSpec {
        kind: CritterKind::Flyer(FlyerKind::Firefly),
        seasons: &[Season::Spring, Season::Summer, Season::Fall],
        spawn_weight: 0.50,
        max_spawn: 5,
        when: When::Night,
        likes: Likes::Dry,
        midground: 0.5,
    },
    CritterSpec {
        kind: CritterKind::Jumper(JumperKind::Frog),
        seasons: &[Season::Spring, Season::Summer],
        spawn_weight: 0.30,
        max_spawn: 1,
        when: When::Day,
        likes: Likes::AnyWeather,
        midground: 0.33,
    },
    CritterSpec {
        kind: CritterKind::Jumper(JumperKind::Grasshopper),
        seasons: &[Season::Summer, Season::Fall],
        spawn_weight: 0.25,
        max_spawn: 1,
        when: When::Day,
        likes: Likes::AnyWeather,
        midground: 0.33,
    },
    CritterSpec {
        kind: CritterKind::Worm,
        seasons: &[Season::Spring, Season::Summer, Season::Fall],
        spawn_weight: 0.8,
        max_spawn: 3,
        when: When::Any,
        likes: Likes::Wet,
        midground: 0.5,
    },
];

/// Where the backyard's critters live: flyers up in the air, everything
/// else on the grass rows.
const CRITTER_SCENE: CritterScene = CritterScene {
    world_width: WORLD_WIDTH,
    floors: [GRASS[0].ground_y, GRASS[1].ground_y, GRASS[2].ground_y],
    flyer_y: (10.0, 35.0),
    firefly_y: (10.0, 35.0),
};

/// The spring bloom: which grass tufts flower this year and when. Each
/// chosen tuft buds, opens on a day of its own early in the bloom, and
/// closes again on one near its end.
#[derive(Clone, Copy)]
struct Bloom {
    seed: u64,
    /// Day of the bloom (0 is its first).
    day: u32,
}

/// Percent of tufts that flower.
const BLOOM_SHARE: u64 = 40;
/// Days a flower spends in bud before it opens and after it closes.
const BUD_DAYS: u32 = 2;
/// Tufts open over the bloom's first this-many days, and close over its
/// last this-many.
const OPEN_SPREAD_DAYS: u64 = 8;
const CLOSE_SPREAD_DAYS: u64 = 6;

impl Bloom {
    fn now(ctx: &GameContext) -> Option<Bloom> {
        if !ctx.holidays().has(Holiday::SpringBloom) {
            return None;
        }
        let len = holidays::SPRING_BLOOM_DAYS.end - holidays::SPRING_BLOOM_DAYS.start;
        // Forced on, or the host's (whose day we don't know): in full bloom.
        let own = crate::visit_world::guest(ctx).is_none()
            && ctx.holiday_override == holidays::HolidayOverride::Auto;
        let day = own
            .then(|| holidays::day_in(holidays::SPRING_BLOOM_DAYS, ctx.day_number, ctx.season_offset))
            .flatten()
            .unwrap_or(len / 2);
        let seed = holidays::year_seed(crate::visit_world::world_seed(ctx), ctx.holiday_year(), Holiday::SpringBloom as u32);
        Some(Bloom { seed, day })
    }

    /// The flower tuft `i` on `layer` shows today, and its frame (bud or
    /// open), if it's flowering.
    fn flower(self, layer: Layer, i: usize) -> Option<(&'static crate::render::Sprite, usize)> {
        let mut state = self.seed ^ ((layer as u64) << 16 | i as u64);
        let mut roll = || crate::pet_seed::next_expanded(&mut state);
        if roll() % 100 >= BLOOM_SHARE {
            return None;
        }
        let len = holidays::SPRING_BLOOM_DAYS.end - holidays::SPRING_BLOOM_DAYS.start;
        let open = BUD_DAYS + (roll() % OPEN_SPREAD_DAYS) as u32;
        let close = len - BUD_DAYS - (roll() % CLOSE_SPREAD_DAYS) as u32;
        let flower: &'static crate::render::Sprite = match layer {
            Layer::Background => &BLOOM_FLOWER_1,
            _ => BLOOM_FLOWERS_NEAR[(roll() % BLOOM_FLOWERS_NEAR.len() as u64) as usize],
        };
        let d = self.day;
        if d + BUD_DAYS < open || d >= close + BUD_DAYS {
            None
        } else if d < open || d >= close {
            Some((flower, 0))
        } else {
            Some((flower, 1))
        }
    }
}

pub struct Outside {
    critters: Critters,
    /// Critters on their way, and the seconds until each turns up.
    respawn_timers: Vec<(f32, &'static CritterSpec), MAX_RESPAWN_TIMERS>,
    rng: u32,
    /// The weather, and whether it was day, when critters were last rolled
    /// for.
    rolled_for: Option<(Weather, bool)>,
    /// Anemometer frame position, 0..8.
    spin_phase: f32,
    /// Anemometer speed in frames per second, easing toward the weather's.
    spin_speed: f32,
    vane: crate::weather_station::WindVane,
    /// Fall leaves blowing about on windy days.
    leaves: Leaves,
    /// The leaf pile through the fall-leaves days.
    pile: LeafPile,
    /// Snow on the ground, and the cat's tracks in it.
    snow: Snow,
    splashes: RainSplashes,
}

pub type OutsideScene = RoomScene<Outside>;

impl Outside {
    fn update_station(&mut self, ctx: &GameContext, dt: f32) {
        let target = crate::weather_station::spin_fps(ctx.weather);
        self.spin_speed += (target - self.spin_speed) * (dt * SPIN_EASE).min(1.0);
        let frames = ANEMOMETER.frames.len() as f32;
        self.spin_phase = (self.spin_phase + self.spin_speed * dt) % frames;
        self.vane.update(ctx.weather, dt, &mut self.rng);
    }

    /// The station head, cups and vane are sprites; the pole and grass are
    /// lines, all placed relative to the foot of the pole.
    fn draw_station(&self, ctx: &GameContext, renderer: &mut Renderer, base: &LocationScene) {
        // A guest on a visit sees the host's station.
        let station = &crate::visit_world::shown_station(ctx);
        if !station.owned {
            return;
        }
        let x = STATION_X - base.environment.camera_offset(Layer::Background);
        if x + STATION_RIGHT < 0 || x - STATION_LEFT > 127 {
            return;
        }
        let y = STATION_GROUND_Y;
        // Everything above the straight part of the pole is placed from here.
        let top = y - STATION_RISE;
        let line = |r: &mut Renderer, x0: i32, y0: i32, x1: i32, y1: i32| {
            r.draw_line(Point::new(x0, y0), Point::new(x1, y1));
        };

        if station.damaged {
            renderer.draw_sprite(
                &WEATHER_STATION_BROKEN,
                Point::new(x - 10, top - 34),
                SpriteOpts::default(),
            );
            // Bent pole: straight up from the ground, leaning left near the top.
            line(renderer, x, top - 15, x, y);
            line(renderer, x - 1, top - 22, x - 1, top - 16);
            line(renderer, x - 2, top - 24, x - 2, top - 23);
        } else {
            renderer.draw_sprite(
                &ANEMOMETER,
                Point::new(x - 1, top - 36),
                SpriteOpts { frame: self.spin_phase as usize, ..Default::default() },
            );
            renderer.draw_sprite(&WEATHER_STATION, Point::new(x - 7, top - 33), SpriteOpts::default());
            line(renderer, x, top - 28, x, y);
            renderer.draw_sprite(
                &WIND_VANE,
                Point::new(x - 8, top - 28),
                SpriteOpts { frame: self.vane.frame(), ..Default::default() },
            );
        }

        // Grass at the foot.
        draw_tuft(renderer, TUFT_STATION, x, y, base.wind().bend_at(STATION_X));
    }

    fn draw_horizon(ctx: &GameContext, renderer: &mut Renderer, base: &LocationScene) {
        let offset = base.environment.camera_offset(Layer::Background);
        let station = crate::visit_world::shown_station(ctx).owned;
        for sx in 0..128 {
            let x = sx + offset;
            if station && (STATION_X - STATION_LEFT - 1..=STATION_X + STATION_RIGHT + 1).contains(&x) {
                continue;
            }
            if horizon_dot(x) {
                renderer.draw_pixel(Point::new(sx, HORIZON_Y), true);
            }
        }
    }

    fn find_jumper_spec(kind: JumperKind) -> Option<&'static CritterSpec> {
        CRITTER_SPECS
            .iter()
            .find(|s| matches!(s.kind, CritterKind::Jumper(k) if k == kind))
    }

    fn update_leaves(&mut self, ctx: &GameContext, base: &LocationScene, dt: f32) {
        let blowing = ctx.holidays().has(Holiday::FallLeaves) && ctx.weather == Weather::Windy;
        let env = &base.environment;
        let offsets = [
            env.camera_offset(Layer::Background),
            env.camera_offset(Layer::Midground),
            env.camera_offset(Layer::Foreground),
        ];
        let ground = [GRASS[0].ground_y, GRASS[1].ground_y, GRASS[2].ground_y];
        self.leaves.update(dt, blowing, offsets, ground, &mut self.rng);
    }

    /// How big the leaf pile has grown: bigger as the fall-leaves days go
    /// by. Forced on, or the host's (whose day we don't know): middling.
    fn pile_size(ctx: &GameContext) -> usize {
        let len = holidays::FALL_LEAVES_DAYS.end - holidays::FALL_LEAVES_DAYS.start;
        let own = crate::visit_world::guest(ctx).is_none() && ctx.holiday_override == holidays::HolidayOverride::Auto;
        own.then(|| holidays::day_in(holidays::FALL_LEAVES_DAYS, ctx.day_number, ctx.season_offset))
            .flatten()
            .map_or(1, |day| (day as usize * LEAF_PILE_SIZES.len()) / len as usize)
    }

    /// Keep the leaf pile where the decorations put it, scatter it when
    /// the cat dives in, and tell the cat where it is.
    fn update_pile(&mut self, ctx: &mut GameContext, base: &LocationScene, dt: f32) {
        let spot = base
            .holiday_decor()
            .iter()
            .find(|p| p.anim == Anim::Room)
            .map(|p| (p.x, p.y_snap));
        self.pile.set(spot, Self::pile_size(ctx));
        if self.pile.update(dt) {
            // Heaped back up, the stray leaves with it.
            self.leaves.sweep_settled();
        }
        if let Some(dir) = ctx.leaf_pile_hit.take() {
            if let Some((x, y)) = self.pile.scatter() {
                self.leaves.burst(x, y, dir, self.pile.burst_size(), &mut self.rng);
            }
        }
        ctx.leaf_pile = self.pile.spot();
    }

    fn update_snow(&mut self, ctx: &GameContext, base: &LocationScene, dt: f32) {
        let snowing = ctx.weather == Weather::Snow;
        self.snow.update(dt, ctx.shown_snow(), snowing, &base.character, GRASS[2].ground_y);
    }

    fn draw_snow(&self, ctx: &GameContext, renderer: &mut Renderer, base: &LocationScene, layer: Layer) {
        let offset = base.environment.camera_offset(layer);
        self.snow.draw(renderer, layer as usize, GRASS[layer as usize].ground_y, offset, ctx.shown_snow());
    }

    fn draw_grass(&self, ctx: &GameContext, renderer: &mut Renderer, base: &LocationScene, layer: Layer) {
        let grass = &GRASS[layer as usize];
        let offset = base.environment.camera_offset(layer);
        let bloom = Bloom::now(ctx);
        for (i, &(world_x, tuft)) in grass.tufts.iter().enumerate() {
            let sx = world_x - offset;
            if sx < -5 || sx > 128 + 5 {
                continue;
            }
            let bend = base.wind().bend_at(world_x);
            if let Some((flower, frame)) = bloom.and_then(|b| b.flower(layer, i)) {
                let pos = Point::new(
                    sx - flower.width as i32 / 2,
                    grass.ground_y - flower.height as i32 + 1,
                );
                renderer.draw_sprite_swayed(flower, pos, SpriteOpts { frame, ..Default::default() }, bend);
                continue;
            }
            draw_tuft(renderer, tuft, sx, grass.ground_y, bend);
        }
        self.splashes.draw(renderer, layer, grass.ground_y, &base.environment);
        // The front layer's leaves fly about the cat, so go on after it.
        if !matches!(layer, Layer::Foreground) {
            self.leaves.draw(renderer, layer as u8, offset);
        }
    }

    fn spawn_critters(&mut self, ctx: &GameContext) {
        self.critters.clear();
        for spec in CRITTER_SPECS {
            if !spec.about(ctx) || !rand_bool(&mut self.rng, spec.spawn_weight) {
                continue;
            }
            let count = rand_range_u32(&mut self.rng, 1, spec.max_spawn);
            for _ in 0..count {
                let layer = spec.layer(&mut self.rng);
                if !self.critters.spawn(spec.kind, layer, &CRITTER_SCENE, &mut self.rng) {
                    return;
                }
            }
        }
    }

    /// The weather or the time of day has changed: roll for each kind that
    /// belongs now and isn't here yet. They turn up one by one.
    fn invite_critters(&mut self, ctx: &GameContext) {
        for spec in CRITTER_SPECS {
            let here = self.critters.any_staying(spec.kind)
                || self.respawn_timers.iter().any(|(_, coming)| coming.kind == spec.kind);
            if here || !spec.about(ctx) || !rand_bool(&mut self.rng, spec.spawn_weight) {
                continue;
            }
            for _ in 0..rand_range_u32(&mut self.rng, 1, spec.max_spawn) {
                let delay = rand_range_f32(&mut self.rng, ARRIVE_MIN_S, ARRIVE_MAX_S);
                let _ = self.respawn_timers.push((delay, spec));
            }
        }
    }

    fn update_critters(&mut self, ctx: &mut GameContext, base: &LocationScene, dt: f32) {
        let now = (ctx.weather, ctx.is_daytime());
        if self.rolled_for != Some(now) {
            self.rolled_for = Some(now);
            self.invite_critters(ctx);
        }
        let offsets = [Layer::Background, Layer::Midground, Layer::Foreground].map(|l| base.environment.camera_offset(l));
        let belongs = |kind| CRITTER_SPECS.iter().any(|s| s.kind == kind && s.about(ctx));
        self.critters.see_off(belongs, offsets, dt, &mut self.rng);
        let gone = self.critters.update(ctx, &CRITTER_SCENE, dt);

        // Roll for a replacement on each jumper that hopped away.
        for (kind, _) in gone {
            let Some(spec) = Self::find_jumper_spec(kind) else {
                continue;
            };
            if !spec.about(ctx) || !rand_bool(&mut self.rng, JUMPER_RESPAWN_CHANCE) {
                continue;
            }
            let delay = rand_range_f32(&mut self.rng, JUMPER_RESPAWN_MIN_S, JUMPER_RESPAWN_MAX_S);
            let _ = self.respawn_timers.push((delay, spec));
        }

        // Tick respawn timers and spawn replacements as they fire.
        let mut i = 0;
        while i < self.respawn_timers.len() {
            self.respawn_timers[i].0 -= dt;
            if self.respawn_timers[i].0 <= 0.0 {
                let (_, spec) = self.respawn_timers.swap_remove(i);
                if spec.about(ctx) {
                    let layer = spec.layer(&mut self.rng);
                    self.critters.spawn_out_of_view(spec.kind, layer, offsets[layer as usize], &CRITTER_SCENE, &mut self.rng);
                }
            } else {
                i += 1;
            }
        }
    }

    fn draw_critters(&self, renderer: &mut Renderer, base: &LocationScene, layer: Layer) {
        let offset = base.environment.camera_offset(layer);
        self.critters.draw(renderer, layer, offset);
    }
}

impl Room for Outside {
    const SCENE_ID: SceneId = SceneId::Outside;
    const WORLD_WIDTH: i32 = WORLD_WIDTH;
    const START: Point = Point::new(CHAR_WORLD_X, CHAR_WORLD_Y);
    const PLANT_SURFACES: &'static [PlantSurface] = PLANT_SURFACES;

    fn new() -> Self {
        Self {
            critters: Critters::new(),
            respawn_timers: Vec::new(),
            rng: 1,
            rolled_for: None,
            spin_phase: 0.0,
            spin_speed: 0.0,
            vane: Default::default(),
            leaves: Leaves::new(),
            pile: LeafPile::new(),
            snow: Snow::new(),
            splashes: RainSplashes::new(),
        }
    }

    fn enter(&mut self, ctx: &mut GameContext, base: &mut LocationScene) {
        base.set_holiday_decor(ctx, &HOLIDAY_DECOR);
        // Each entry rolls a fresh world. Drawn from the game's RNG, not the
        // clock, so a seeded run (the balance sim) plays out the same.
        self.rng = crate::rand::child_seed(&mut ctx.rng);
        self.respawn_timers.clear();
        self.spawn_critters(ctx);
        self.leaves.clear();
        self.pile.reset();
        self.snow.clear();
        self.rolled_for = Some((ctx.weather, ctx.is_daytime()));
        // Already turning at the current weather's speed on arrival.
        self.spin_speed = crate::weather_station::spin_fps(ctx.weather);
        // Listen for other pets nearby.
        #[cfg(feature = "ble")]
        crate::social_link::start_session(ctx, crate::social_link::Listen::Passive);
    }

    fn exit(&mut self, ctx: &mut GameContext) {
        ctx.leaf_pile = None;
        ctx.leaf_pile_hit = None;
        critters::clear_ctx(ctx);
        #[cfg(feature = "ble")]
        crate::social_link::stop_session(ctx, crate::social_link::Listen::Passive);
    }

    fn tick(&mut self, ctx: &mut GameContext, base: &LocationScene, dt: f32) {
        self.update_critters(ctx, base, dt);
        self.update_station(ctx, dt);
        self.update_leaves(ctx, base, dt);
        self.update_pile(ctx, base, dt);
        self.update_snow(ctx, base, dt);
        let layers = [Layer::Background, Layer::Midground, Layer::Foreground];
        self.splashes.update(dt, base.sky.rain_heaviness(), &layers, &base.environment);
    }

    fn draw(&self, ctx: &GameContext, renderer: &mut Renderer, base: &LocationScene) {
        Self::draw_horizon(ctx, renderer, base);
        self.draw_station(ctx, renderer, base);
        self.draw_grass(ctx, renderer, base, Layer::Background);
        self.draw_snow(ctx, renderer, base, Layer::Background);
        base.draw_layer(ctx, renderer, PlantLayer::Background);
        self.draw_grass(ctx, renderer, base, Layer::Midground);
        self.draw_snow(ctx, renderer, base, Layer::Midground);
        base.draw_layer(ctx, renderer, PlantLayer::Midground);
        self.draw_critters(renderer, base, Layer::Midground);
        self.draw_grass(ctx, renderer, base, Layer::Foreground);
        let fg = base.environment.camera_offset(Layer::Foreground);
        self.pile.draw(renderer, fg);
        self.draw_critters(renderer, base, Layer::Foreground);
        base.draw_layer(ctx, renderer, PlantLayer::Foreground);
        base.draw_character(renderer, ctx);
        // In front of the cat, so it wades through the snow.
        self.draw_snow(ctx, renderer, base, Layer::Foreground);
        self.leaves.draw(renderer, Layer::Foreground as u8, fg);
    }
}
