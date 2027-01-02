use embedded_graphics::prelude::Point;
use crate::platform::time::Instant;
use heapless::Vec;
#[cfg(not(feature = "desktop"))]
use micromath::F32Ext;

use crate::{
    assets::{
        minigame_character::SMALL_BIRD1,
        nature::{CLOUD1, CLOUD2, CLOUD3, CLOUD4, CLOUD5, CLOUD7, CLOUD8, CLOUD9, CLOUD10, FLYING_BIRD_SMALL, HOT_AIR_BALLOON, MOON, PLANET_LARGE, PLANET_SMALL, PLANET_TINY, PLANE_TINY, SUN, SUN_HOT},
    },
    board::{DISPLAY_H, DISPLAY_W},
    context::GameContext,
    planets::{Lineup, Planet, Planets},
    rand::{child_seed, rand_bool, rand_range_f32, rand_range_u32, xorshift32},
    render::{Renderer, Sprite, SpriteOpts},
    time_system::{day_of_year, Eclipse, Season, Weather, FALL_END, SPRING_START},
};

mod precip;

use precip::{Falling, Precip};

const SUN_RISE: f32 = 5.0;
const SUN_SET: f32 = 19.0;
const SUN_X_START: f32 = -20.0;
const SUN_X_END: f32 = 180.0;
const SUN_Y_HORIZON: f32 = 14.0;
const SUN_Y_PEAK: f32 = 2.0;

/// The sun is highest midway through its day.
const SUN_NOON: f32 = (SUN_RISE + SUN_SET) / 2.0;
/// Hours the moon is up each time it rises.
const MOON_UP_HOURS: f32 = 12.0;

const MOON_X_START: f32 = -20.0;
const MOON_X_END: f32 = 180.0;
const MOON_Y_HORIZON: f32 = 14.0;
const MOON_Y_PEAK: f32 = 3.0;

/// How far below its usual path the new moon goes, unless it's eclipsing
/// the sun. At this scale the new moon spends days drifting past the sun,
/// so it has to pass well under it: clear of even the sun's rays. Nobody
/// sees it go by, as a new moon is invisible.
const MISS_DROP: f32 = 18.0;
/// How far below the sun's middle the new moon passes in a partial
/// eclipse: a small bite, and a big one.
const SHALLOW_PARTIAL_DROP: f32 = 10.0;
const DEEP_PARTIAL_DROP: f32 = 5.0;
/// Halfway across the sun and moon sprites: their middles.
const SUN_HALF: f32 = 8.5;
const MOON_HALF: f32 = 8.0;
/// The moon's disc, and the sun's solid core inside its rays.
const MOON_RADIUS: f32 = 8.0;
const SUN_CORE_RADIUS: f32 = 6.5;
/// The most the two middles can be apart with the core still all covered.
const TOTALITY_PX: f32 = MOON_RADIUS - SUN_CORE_RADIUS;
/// The corona in a total eclipse: a ring hugging the moon's disc, and rays
/// from this far out, a short and a long one in turn.
const CORONA_RAY_FROM: f32 = 11.0;
const CORONA_RAY_SHORT: f32 = 13.0;
const CORONA_RAY_LONG: f32 = 14.0;

/// The planets go over on the sun's path, this far below it. That keeps
/// them clear of each other and of the moon, which is drawn far bigger than
/// it is and would hide them whenever it went by.
const VENUS_DROP: f32 = 14.0;
const JUPITER_DROP: f32 = 21.0;
/// When each planet is bright enough to see, and how many hours it takes to
/// come out and fade: Venus before the stars are out and after they're gone.
const VENUS_OUT: (f32, f32) = (18.0, 8.0);
const VENUS_FADE: f32 = 1.0;
const JUPITER_OUT: (f32, f32) = (19.0, 7.0);
const JUPITER_FADE: f32 = 0.5;
/// How near the sun a planet is lost in its glare, and how far from it it's
/// at its brightest (shares of a turn).
const GLARE: f32 = 6.0 / 360.0;
const CLEAR_OF_GLARE: f32 = 15.0 / 360.0;
/// Each is drawn large when it's nearer than the first of these and tiny
/// when it's further than the second, the sun being 1 off: Venus large only
/// as it comes between us and the sun, Jupiter whenever it's on our side of
/// the sun.
const VENUS_NEAR_FAR: (f32, f32) = (0.65, 1.2);
const JUPITER_NEAR_FAR: (f32, f32) = (1.7, 2.1);
/// Less lit than this, a planet is only a ring; more than this, it's full.
const CRESCENT: f32 = 0.25;
const NEARLY_FULL: f32 = 0.92;
/// Further round from the sun than this (a share of a turn), so over on the
/// night side, it's full too.
const NIGHT_SIDE: f32 = 0.25;

const STAR_SEED: u32 = 42;
pub(crate) const STAR_COUNT: usize = 50;
pub(crate) const STAR_FIELD_WIDTH: i32 = 256;
pub(crate) const STAR_FIELD_HEIGHT: i32 = 50;
const TWINKLE_RATIO_PERCENT: u32 = 20;
const TWINKLE_CYCLE_LENGTH: u8 = 12;
const TWINKLE_LARGE_PHASE: u8 = 10;
const TWINKLE_SMALL_PHASES: [u8; 3] = [8, 9, 11];

const SUN_FRAME_PERIOD: f32 = 0.5;
const TWINKLE_PERIOD: f32 = 0.3;

const MAX_CLOUDS: usize = 18;
// Per-cloud parallax is derived from drift speed: the slowest clouds sit
// furthest back (matching the sun/moon at SKY_PARALLAX_BG) and the fastest
// sit nearest the camera.
const CLOUD_SPEED_MIN: f32 = 2.0;
const CLOUD_SPEED_MAX: f32 = 8.0;
const CLOUD_PARALLAX_FAR: f32 = SKY_PARALLAX_BG;
const CLOUD_PARALLAX_NEAR: f32 = 0.5;
// How much of its height range the nearest cloud gives up, keeping it towards
// the top of the sky. The farthest clouds use their whole range.
const CLOUD_NEAR_LIFT: f32 = 0.7;
// How far down its height range the farthest cloud starts, so the back of the
// sky sits lower in general. The nearest clouds start at the very top.
const CLOUD_FAR_DROP: f32 = 0.2;
// Overall visual drift rate. Scales on-screen movement only; parallax depth
// still comes from each cloud's base_speed.
const CLOUD_DRIFT_SCALE: f32 = 0.15;

/// Seconds new weather takes to blow in: the old clouds are hurried off one
/// side of the sky as the new ones come in from the other. At their usual
/// drift that would take 5 to 15 minutes.
const FRONT_SECS: f32 = 120.0;
/// How quickly the clouds pick up speed for that and settle again, and take
/// on the new weather's usual pace.
const GUST_EASE: f32 = 0.2;

const MAX_PARTICLES: usize = 16;
const SS_MAX_LIFETIME: f32 = 3.1;
const SS_GROW_DURATION: f32 = 0.5;
const SS_SHRINK_START: f32 = SS_MAX_LIFETIME - 0.7;
const SS_PARTICLE_INTERVAL: f32 = 0.12;
const SS_PARTICLE_LIFETIME: f32 = 0.7;

const METEOR_BASE_RATE: f32 = 0.0005;
const METEOR_SHOWER_MULT: f32 = 16.0;
const SKY_EVENT_SPAWN_RATE: f32 = 0.001;

/// Chance of birds each update, at the times they like best (see
/// `bird_rate`).
const BIRD_SPAWN_RATE: f32 = 0.001;
/// How many flocks are the little birds far off, not the bigger near ones.
const FAR_BIRDS_CHANCE: f32 = 0.6;
const MAX_FLOCK: usize = 9;
/// Far flocks at least this big fly in a V.
const V_FLOCK_MIN: u32 = 5;
/// Pixels a second, slowest and fastest.
const NEAR_BIRD_SPEED: (f32, f32) = (16.0, 22.0);
const FAR_BIRD_SPEED: (f32, f32) = (7.0, 11.0);
const NEAR_BIRD_FPS: f32 = 8.0;
const FAR_BIRD_FPS: f32 = 10.0;
/// The lowest a flock's leader flies.
const BIRD_Y_MAX: u32 = 22;
/// Days of early spring and late fall when birds migrate, and how many
/// flocks then go the season's way: right in spring, left in fall.
const MIGRATION_DAYS: u32 = 30;
const MIGRATION_BIAS: f32 = 0.7;

const PRECIP_PARALLAX: f32 = 0.3;
const SKY_PARALLAX_BG: f32 = 0.3;

const LIGHTNING_FLASH_INTERVAL: f32 = 0.05;
const LIGHTNING_SPAWN_RATE: f32 = 0.003;

/// Share of lightning events that draw a visible bolt instead of only
/// flickering the screen.
const LIGHTNING_STRIKE_CHANCE_PCT: u32 = 5;
/// Lowest row a bolt may reach: the outside scene's background ground
/// (`STATION_GROUND_Y` / its background plant surface). Every other scene
/// that draws the sky has its ground at or below this, and windows clip
/// well above it.
const LIGHTNING_GROUND_Y: i32 = 56;
/// Highest row a bolt may end on, so it always reads as reaching the ground.
const LIGHTNING_BOTTOM_MIN_Y: i32 = 48;
const STRIKE_MAX_NODES: usize = 14;
/// Bolt thickness in pixels (drawn as side-by-side 1px lines).
const LIGHTNING_STRIKE_WIDTH: i32 = 2;
const STRIKE_SEG_DY_MIN: u32 = 4;
const STRIKE_SEG_DY_MAX: u32 = 9;
const STRIKE_SEG_DX_MIN: i32 = 2;
const STRIKE_SEG_DX_MAX: i32 = 7;
/// Chance (percent) each kink reverses the bolt's sideways direction.
const STRIKE_FLIP_PCT: u32 = 70;
/// How far a bolt may wander sideways from where it started.
const STRIKE_MAX_DRIFT: i32 = 14;
/// Horizontal screen margin for a bolt's starting point.
const STRIKE_START_MARGIN: i32 = 16;

pub(crate) const MOON_PHASE_FRAMES: [Option<u8>; 8] = [
    None,    // New
    Some(0), // Wax Cres
    Some(1), // 1st Qtr
    Some(2), // Wax Gib
    Some(3), // Full
    Some(4), // Wan Gib
    Some(5), // 3rd Qtr
    Some(6), // Wan Cres
];

/// A cloud sprite with the heights (top edge) and drift speeds it may be
/// given. Heights lean towards the top of their range; the lowest all end
/// around the middle of the screen.
struct CloudKind {
    sprite: &'static Sprite,
    y: (i16, i16),
    speed: (f32, f32),
}

// Little clouds read as far off: slow, and lower in the sky.
const SMALL_CLOUDS: &[CloudKind] = &[
    CloudKind { sprite: &CLOUD7,  y: (-2, 22), speed: (2.0, 4.0) },
    CloudKind { sprite: &CLOUD8,  y: (-2, 22), speed: (2.0, 4.0) },
    CloudKind { sprite: &CLOUD9,  y: (-2, 21), speed: (2.0, 4.0) },
    CloudKind { sprite: &CLOUD10, y: (0, 24), speed: (2.0, 4.0) },
];

const MEDIUM_CLOUDS: &[CloudKind] = &[
    CloudKind { sprite: &CLOUD2, y: (-7, 18), speed: (3.0, 6.5) },
    CloudKind { sprite: &CLOUD3, y: (-10, 14), speed: (3.0, 5.5) },
];

const LARGE_CLOUDS: &[CloudKind] = &[
    CloudKind { sprite: &CLOUD1, y: (-17, 6), speed: (2.5, 8.0) },
    CloudKind { sprite: &CLOUD4, y: (-9, 14), speed: (3.0, 5.0) },
    CloudKind { sprite: &CLOUD5, y: (-13, 8), speed: (2.0, 2.8) },
];

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum TimeCategory {
    LateNight,
    Dawn,
    Morning,
    Noon,
    Afternoon,
    Dusk,
    Evening,
    Night,
}

impl TimeCategory {
    pub fn from_hour(h: u8) -> Self {
        if h >= 21 {
            Self::Night
        } else if h >= 19 {
            Self::Evening
        } else if h >= 17 {
            Self::Dusk
        } else if h >= 14 {
            Self::Afternoon
        } else if h >= 12 {
            Self::Noon
        } else if h >= 7 {
            Self::Morning
        } else if h >= 5 {
            Self::Dawn
        } else {
            Self::LateNight
        }
    }

    pub fn show_stars(self) -> bool {
        matches!(
            self,
            Self::Night | Self::LateNight | Self::Evening | Self::Dawn
        )
    }
}

// (min_count, max_count, speed_multiplier) by weather
fn weather_cloud_config(weather: Weather) -> (u8, u8, f32) {
    match weather {
        Weather::Clear => (1, 2, 0.7),
        Weather::Cloudy => (3, 5, 1.0),
        Weather::Overcast => (10, 14, 0.8),
        Weather::Rain => (11, 15, 1.0),
        Weather::Storm => (14, 18, 1.3),
        Weather::Snow => (10, 14, 0.6),
        Weather::Windy => (5, 8, 1.5),
    }
}

/// Percent chance of a cloud being (small, medium); the rest are large. Every
/// weather keeps some of each, it only leans one way.
fn cloud_size_odds(weather: Weather) -> (u32, u32) {
    match weather {
        Weather::Clear => (70, 20),
        Weather::Cloudy => (45, 35),
        Weather::Windy => (40, 35),
        Weather::Snow => (15, 35),
        Weather::Overcast | Weather::Rain => (10, 25),
        Weather::Storm => (5, 20),
    }
}

pub(crate) fn meteor_weather_ok(weather: Weather) -> bool {
    matches!(weather, Weather::Clear | Weather::Cloudy | Weather::Windy)
}

fn meteor_season_mult(season: Season) -> f32 {
    match season {
        Season::Summer => 1.0,
        Season::Spring => 0.6,
        Season::Fall => 0.4,
        Season::Winter => 0.15,
    }
}

struct SkyEventType {
    sprite: &'static Sprite,
    speed: f32,
    mirror_when_right: bool,
    /// Whether it sets out in rain and storms.
    out_in_rain: bool,
}

const SKY_EVENT_TYPES: &[SkyEventType] = &[
    SkyEventType { sprite: &HOT_AIR_BALLOON, speed: 4.0,  mirror_when_right: false, out_in_rain: false },
    SkyEventType { sprite: &PLANE_TINY,      speed: 12.0, mirror_when_right: true,  out_in_rain: true },
];

/// The chance of birds each update: mostly mornings and afternoons, few in
/// winter, and none in the rain.
fn bird_rate(ctx: &GameContext) -> f32 {
    let hour = match TimeCategory::from_hour(ctx.time_hours) {
        TimeCategory::Morning | TimeCategory::Afternoon => 1.0,
        TimeCategory::Noon => 0.5,
        TimeCategory::Dusk => 0.4,
        _ => return 0.0,
    };
    let season = match ctx.season {
        Season::Spring | Season::Fall => 1.0,
        Season::Summer => 0.8,
        Season::Winter => 0.25,
    };
    let weather = match ctx.weather {
        Weather::Clear | Weather::Cloudy => 1.0,
        Weather::Overcast => 0.7,
        Weather::Windy => 0.5,
        Weather::Snow => 0.3,
        Weather::Rain | Weather::Storm => return 0.0,
    };
    BIRD_SPAWN_RATE * hour * season * weather
}

/// The chance that a flock flies right: even, but for a lean one way in
/// early spring and the other in late fall.
fn birds_right_chance(ctx: &GameContext) -> f32 {
    let day = day_of_year(ctx.day_number, ctx.season_offset);
    if (SPRING_START..SPRING_START + MIGRATION_DAYS).contains(&day) {
        MIGRATION_BIAS
    } else if (FALL_END - MIGRATION_DAYS..FALL_END).contains(&day) {
        1.0 - MIGRATION_BIAS
    } else {
        0.5
    }
}

/// Everything that decides a flock. The seed gives its size, shape, height
/// and speed, so both pets on a playdate see the same birds.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct BirdSpawn {
    /// The little birds far off.
    pub far: bool,
    pub going_right: bool,
    pub seed: u32,
}

struct FlockBird {
    /// How far behind the leader it flies.
    behind: u8,
    dy: i8,
    /// Where it is in its wingbeat when the leader starts one.
    phase: u8,
}

/// The birds of a sky event, the leader first.
struct Flock {
    birds: Vec<FlockBird, MAX_FLOCK>,
    far: bool,
    /// Wingbeat frames since it set off.
    anim: f32,
}

impl Flock {
    fn new(rng: &mut u32, far: bool) -> Self {
        let roll = rand_range_u32(rng, 0, 99);
        let count = match (far, roll) {
            (false, 0..=54) => 1,
            (false, 55..=82) => 2,
            (false, _) => 3,
            (true, 0..=24) => rand_range_u32(rng, 1, 2),
            (true, 25..=59) => rand_range_u32(rng, 3, 4),
            (true, _) => rand_range_u32(rng, V_FLOCK_MIN, MAX_FLOCK as u32),
        };
        let mut birds = Vec::new();
        let mut behind = 0;
        for i in 0..count {
            let mut dy = 0;
            if i > 0 {
                if count >= V_FLOCK_MIN {
                    // Turn about on the V's two arms, not quite in line.
                    let rank = i.div_ceil(2);
                    behind = rank * 6 + rand_range_u32(rng, 0, 1);
                    let out = (rank * 2 + rand_range_u32(rng, 0, 2)) as i8;
                    dy = if i % 2 == 0 { out } else { -out };
                } else {
                    let (gap, spread) = if far { ((5, 9), 4) } else { ((17, 24), 6) };
                    behind += rand_range_u32(rng, gap.0, gap.1);
                    dy = rand_range_u32(rng, 0, spread * 2) as i8 - spread as i8;
                }
            }
            let phase = rand_range_u32(rng, 0, 7) as u8;
            let _ = birds.push(FlockBird { behind: behind as u8, dy, phase });
        }
        Self { birds, far, anim: 0.0 }
    }

    /// How far the last bird is behind the leader.
    fn length(&self) -> f32 {
        self.birds.iter().map(|b| b.behind).max().unwrap_or(0) as f32
    }

    /// How far the highest bird is above the leader.
    fn rise(&self) -> u32 {
        self.birds.iter().map(|b| (-b.dy).max(0)).max().unwrap_or(0) as u32
    }

    fn frame(&self, bird: &FlockBird, sprite: &Sprite) -> usize {
        let step = self.anim as usize + bird.phase as usize;
        let n = sprite.frames.len();
        if self.far {
            // Wings down, then back up.
            let step = step % (2 * n - 2);
            step.min(2 * n - 2 - step)
        } else {
            step % n
        }
    }
}

#[derive(Clone, Copy)]
struct ShootingParticle {
    x: f32,
    y: f32,
    life: f32,
}

pub(crate) struct ShootingStarEvent {
    /// Float head position; advances smoothly each update.
    x: f32,
    y: f32,
    max_length: f32,
    speed_x: f32,
    speed_y: f32,
    lifetime: f32,
    particles: Vec<ShootingParticle, MAX_PARTICLES>,
    particle_timer: f32,
    active: bool,
    /// The streak is drawn along a fixed pixel "rail" anchored at the
    /// rounded spawn point. Each rail pixel depends only on its step index,
    /// never on time, so the line stays put as the star travels: only the
    /// head and tail pixels change from frame to frame.
    rail_ox: i32,
    rail_oy: i32,
    /// True when x is the major (one pixel per step) axis.
    rail_x_major: bool,
    /// +1 or -1: direction of travel along the major axis.
    rail_sign: i32,
    /// Signed minor-axis movement per major-axis step.
    rail_slope: f32,
}

impl ShootingStarEvent {
    /// A shooting star with random start, length and heading, as seen in
    /// the outdoor sky.
    pub(crate) fn random(rng: &mut u32) -> Self {
        let start_x = (xorshift32(rng) % 61 + 10) as f32; // 10..=70
        let start_y = (xorshift32(rng) % 21 + 2) as f32;  // 2..=22
        let max_length = (xorshift32(rng) % 13 + 16) as f32; // 16..=28
        let speed_x = (xorshift32(rng) % 17 + 20) as f32;    // 20..=36
        let speed_y = (xorshift32(rng) % 11 + 3) as f32;     // 3..=13
        Self::new(start_x, start_y, max_length, speed_x, speed_y)
    }

    fn new(x: f32, y: f32, max_length: f32, speed_x: f32, speed_y: f32) -> Self {
        let rail_x_major = speed_x.abs() >= speed_y.abs();
        let (major, minor) = if rail_x_major { (speed_x, speed_y) } else { (speed_y, speed_x) };
        let rail_sign = if major < 0.0 { -1 } else { 1 };
        let rail_slope = if major == 0.0 { 0.0 } else { minor / major.abs() };
        Self {
            x,
            y,
            max_length,
            speed_x,
            speed_y,
            lifetime: 0.0,
            particles: Vec::new(),
            particle_timer: 0.0,
            active: true,
            rail_ox: x.round() as i32,
            rail_oy: y.round() as i32,
            rail_x_major,
            rail_sign,
            rail_slope,
        }
    }

    pub(crate) fn is_active(&self) -> bool {
        self.active
    }

    fn current_length(&self) -> f32 {
        if self.lifetime < SS_GROW_DURATION {
            self.max_length * (self.lifetime / SS_GROW_DURATION)
        } else if self.lifetime > SS_SHRINK_START {
            let remaining = SS_MAX_LIFETIME - self.lifetime;
            let shrink_duration = SS_MAX_LIFETIME - SS_SHRINK_START;
            self.max_length * (remaining / shrink_duration)
        } else {
            self.max_length
        }
    }

    /// Screen position of rail step `k` (step 0 is the spawn point).
    fn rail_pixel(&self, k: i32) -> (i32, i32) {
        let major = k * self.rail_sign;
        let minor = (k as f32 * self.rail_slope).round() as i32;
        if self.rail_x_major {
            (self.rail_ox + major, self.rail_oy + minor)
        } else {
            (self.rail_ox + minor, self.rail_oy + major)
        }
    }

    /// Rail steps currently covered by the streak, as `(tail, head)`.
    fn rail_span(&self) -> (i32, i32) {
        let (head_major, origin_major, speed_major) = if self.rail_x_major {
            (self.x, self.rail_ox, self.speed_x)
        } else {
            (self.y, self.rail_oy, self.speed_y)
        };
        let progress = (head_major - origin_major as f32) * self.rail_sign as f32;
        // Streak extent along the major axis, scaled as it always has been:
        // a full-length streak spans `|speed_major|` pixels.
        let len = if self.max_length > 0.0 {
            self.current_length() * speed_major.abs() / self.max_length
        } else {
            0.0
        };
        let head = progress.floor() as i32;
        let tail = (progress - len).floor() as i32;
        (tail.min(head), head)
    }

    /// Pixels of the streak, from tail to head.
    fn rail_pixels(&self) -> impl Iterator<Item = (i32, i32)> + '_ {
        let (tail, head) = self.rail_span();
        (tail..=head).map(move |k| self.rail_pixel(k))
    }

    pub(crate) fn update(&mut self, dt: f32) {
        self.x += self.speed_x * dt;
        self.y += self.speed_y * dt;
        self.lifetime += dt;

        self.particle_timer += dt;
        if self.particle_timer > SS_PARTICLE_INTERVAL && self.lifetime > SS_GROW_DURATION {
            self.particle_timer = 0.0;
            let (tail, _) = self.rail_span();
            let (tx, ty) = self.rail_pixel(tail);
            let _ = self.particles.push(ShootingParticle {
                x: tx as f32,
                y: ty as f32,
                life: 0.0,
            });
        }

        for p in self.particles.iter_mut() {
            p.x += self.speed_x * 0.15 * dt;
            p.y += self.speed_y * 0.1 * dt;
            p.life += dt;
        }
        self.particles.retain(|p| p.life < SS_PARTICLE_LIFETIME);

        if self.lifetime >= SS_MAX_LIFETIME {
            self.active = false;
        }
    }

    pub(crate) fn draw(&self, renderer: &mut Renderer) {
        for p in &self.particles {
            let px = p.x.floor() as i32;
            let py = p.y.floor() as i32;
            if px >= 0 && px < DISPLAY_W && py >= 0 && py < STAR_FIELD_HEIGHT {
                renderer.draw_pixel(Point::new(px, py), true);
            }
        }
        let (tail, _) = self.rail_span();
        let (_, tail_y) = self.rail_pixel(tail);
        if tail_y >= STAR_FIELD_HEIGHT + 10 {
            return;
        }
        for (px, py) in self.rail_pixels() {
            if px >= 0 && px < DISPLAY_W && py >= 0 && py < DISPLAY_H {
                renderer.draw_pixel(Point::new(px, py), true);
            }
        }
    }
}

/// A balloon, plane or flock of birds crossing the sky, in background-parallax world
/// coordinates (like the sun and moon), which every room shares.
pub(crate) struct SkyEventEntity {
    sprite: &'static Sprite,
    x: f32,
    y: i16,
    speed: f32,
    going_right: bool,
    mirror_when_right: bool,
    world_width: i32,
    active: bool,
    /// Birds: `x` and `y` are the leader's.
    flock: Option<Flock>,
}

impl SkyEventEntity {
    fn birds(spawn: BirdSpawn, world_width: i32) -> Self {
        let BirdSpawn { far, going_right, seed } = spawn;
        let mut rng = seed;
        let flock = Flock::new(&mut rng, far);
        let (sprite, speed) =
            if far { (&FLYING_BIRD_SMALL, FAR_BIRD_SPEED) } else { (&SMALL_BIRD1, NEAR_BIRD_SPEED) };
        Self {
            sprite,
            x: if going_right { -(sprite.width as f32) - 10.0 } else { world_width as f32 + 10.0 },
            y: rand_range_u32(&mut rng, flock.rise() + 2, BIRD_Y_MAX) as i16,
            speed: rand_range_f32(&mut rng, speed.0, speed.1),
            going_right,
            mirror_when_right: true,
            world_width,
            active: true,
            flock: Some(flock),
        }
    }

    /// Move it along; false once it has left the sky.
    pub(crate) fn update(&mut self, dt: f32) -> bool {
        let mut length = 0.0;
        if let Some(flock) = self.flock.as_mut() {
            flock.anim += dt * if flock.far { FAR_BIRD_FPS } else { NEAR_BIRD_FPS };
            length = flock.length();
        }
        if self.going_right {
            self.x += self.speed * dt;
            if self.x > (self.world_width + self.sprite.width as i32 + 20) as f32 + length {
                self.active = false;
            }
        } else {
            self.x -= self.speed * dt;
            if self.x < -(self.sprite.width as f32) - 20.0 - length {
                self.active = false;
            }
        }
        self.active
    }

    /// The bigger birds are close by; everything else is off beyond the
    /// clouds.
    fn in_front_of_clouds(&self) -> bool {
        self.flock.as_ref().is_some_and(|flock| !flock.far)
    }

    fn mirror(&self) -> bool {
        self.mirror_when_right && self.going_right
    }

    fn draw(&self, renderer: &mut Renderer, camera_offset: i32) {
        let screen_x = self.x as i32 - camera_offset;
        let y = self.y as i32;
        let Some(flock) = &self.flock else {
            self.draw_one(renderer, screen_x, y, 0);
            return;
        };
        for bird in &flock.birds {
            let behind = bird.behind as i32;
            let x = if self.going_right { screen_x - behind } else { screen_x + behind };
            self.draw_one(renderer, x, y + bird.dy as i32, flock.frame(bird, self.sprite));
        }
    }

    fn draw_one(&self, renderer: &mut Renderer, screen_x: i32, y: i32, frame: usize) {
        let w = self.sprite.width as i32;
        if screen_x > -w && screen_x < DISPLAY_W + w {
            renderer.draw_sprite(
                self.sprite,
                Point::new(screen_x, y),
                SpriteOpts {
                    frame,
                    mirror_h: self.mirror(),
                    ..Default::default()
                },
            );
        }
    }
}

#[derive(Clone, Copy)]
pub(crate) struct Star {
    pub(crate) x: i16,
    pub(crate) y: i16,
    pub(crate) twinkles: bool,
    phase_offset: u8,
}

impl Star {
    pub(crate) const NONE: Star = Star { x: 0, y: 0, twinkles: false, phase_offset: 0 };

    /// A star at (x, y). One in five twinkles, each at its own turn.
    pub(crate) fn at(x: i16, y: i16, rng: &mut u32) -> Star {
        let twinkles = (xorshift32(rng) % 100) < TWINKLE_RATIO_PERCENT;
        let phase_offset = (xorshift32(rng) % TWINKLE_CYCLE_LENGTH as u32) as u8;
        Star { x, y, twinkles, phase_offset }
    }

    /// The night sky's star at (x, y): a dot, which a twinkler swells into a
    /// dash and then a plus at its own turn in the twinkle cycle.
    pub(crate) fn draw(&self, renderer: &mut Renderer, x: i32, y: i32, twinkle_phase: u8) {
        renderer.draw_pixel(Point::new(x, y), true);
        if !self.twinkles {
            return;
        }
        let phase = (twinkle_phase + self.phase_offset) % TWINKLE_CYCLE_LENGTH;
        if phase == TWINKLE_LARGE_PHASE || TWINKLE_SMALL_PHASES.contains(&phase) {
            renderer.draw_pixel(Point::new(x - 1, y), true);
            renderer.draw_pixel(Point::new(x + 1, y), true);
        }
        if phase == TWINKLE_LARGE_PHASE {
            renderer.draw_pixel(Point::new(x, y - 1), true);
            renderer.draw_pixel(Point::new(x, y + 1), true);
        }
    }
}

/// The twinkle cycle's clock, for a sky that's watched a frame at a time.
pub(crate) struct Twinkle {
    timer: f32,
    phase: u8,
}

impl Twinkle {
    pub(crate) const fn new() -> Self {
        Self { timer: 0.0, phase: 0 }
    }

    pub(crate) fn update(&mut self, dt: f32) {
        self.timer += dt;
        if self.timer > TWINKLE_PERIOD {
            self.timer = 0.0;
            self.phase = (self.phase + 1) % TWINKLE_CYCLE_LENGTH;
        }
    }

    /// The step to draw stars at.
    pub(crate) fn phase(&self) -> u8 {
        self.phase
    }
}

/// The twinkle cycle's step after `secs` of watching, at the sky's pace.
pub(crate) fn twinkle_phase_at(secs: f32) -> u8 {
    ((secs / TWINKLE_PERIOD) as u32 % TWINKLE_CYCLE_LENGTH as u32) as u8
}

/// Where `star` lands on a whole screen of the cat's sky from field x
/// `left`: across at 1:1, spread down all 64 rows.
pub(crate) fn star_on_screen(star: &Star, left: i32) -> (i32, i32) {
    let x = (star.x as i32 - left).rem_euclid(STAR_FIELD_WIDTH);
    (x, (star.y as i32 * 64 + STAR_FIELD_HEIGHT / 2) / STAR_FIELD_HEIGHT)
}

/// The cat's own sky on a whole screen from field x `left`, twinkling at
/// `twinkle_phase`: every star in view that `show` lets through.
pub(crate) fn draw_screen_stars(
    renderer: &mut Renderer,
    stars: &[Star],
    left: i32,
    twinkle_phase: u8,
    show: impl Fn(i32, i32) -> bool,
) {
    for star in stars {
        let (x, y) = star_on_screen(star, left);
        if x < DISPLAY_W && show(x, y) {
            star.draw(renderer, x, y, twinkle_phase);
        }
    }
}

/// How far the year has carried the stars along: 60 px over a year.
fn season_star_drift(day: u32) -> i32 {
    ((day % 365) as f32 / 365.0 * 60.0) as i32
}

/// The star-field x at the left edge of a scene's sky with its camera at
/// `camera_x` (leaving out the slow drift during one visit).
pub(crate) fn star_window_left(day: u32, camera_x: i32) -> i32 {
    (camera_x as f32 * SKY_PARALLAX_BG) as i32 - season_star_drift(day)
}

/// The star field seed for a pet: each pet has a sky of its own.
pub(crate) fn star_seed(pet_seed: u64) -> u32 {
    let folded = ((pet_seed ^ (pet_seed >> 32)) & 0xFFFF_FFFF) as u32;
    if folded == 0 {
        STAR_SEED
    } else {
        folded
    }
}

pub(crate) fn generate_stars(seed: u32) -> [Star; STAR_COUNT] {
    let mut state = seed.max(1);
    let mut stars = [Star::NONE; STAR_COUNT];
    for slot in &mut stars {
        let x = (xorshift32(&mut state) % STAR_FIELD_WIDTH as u32) as i16;
        let y = (xorshift32(&mut state) % STAR_FIELD_HEIGHT as u32) as i16;
        *slot = Star::at(x, y, &mut state);
    }
    stars
}

#[derive(Clone, Copy)]
struct Cloud {
    sprite: &'static Sprite,
    y: i16,
    base_speed: f32,
    parallax: f32,
    x: f32,
    mirror_h: bool,
}

impl Cloud {
    /// A random cloud just off the left edge, its size leaning with the
    /// weather.
    fn roll(rng: &mut u32, weather: Weather) -> Self {
        let (small, medium) = cloud_size_odds(weather);
        let size = xorshift32(rng) % 100;
        let kinds = if size < small {
            SMALL_CLOUDS
        } else if size < small + medium {
            MEDIUM_CLOUDS
        } else {
            LARGE_CLOUDS
        };
        let kind = &kinds[xorshift32(rng) as usize % kinds.len()];
        let base_speed = crate::rand::rand_range_f32(rng, kind.speed.0, kind.speed.1);
        let (y_min, y_max) = kind.y;
        // Far clouds start lower and spread evenly down towards the horizon.
        // Nearer ones stay overhead and lean towards the top, so the group
        // thins out downwards instead of ending on a line.
        let near = cloud_nearness(base_speed);
        let roll = crate::rand::rand_f32(rng);
        let lean = roll * (1.0 - near + near * roll);
        let highest = CLOUD_FAR_DROP * (1.0 - near);
        let lowest = 1.0 - CLOUD_NEAR_LIFT * near;
        let down = highest + lean * (lowest - highest);
        let y = y_min + (down * (y_max - y_min) as f32 + 0.5) as i16;
        Self {
            sprite: kind.sprite,
            y,
            base_speed,
            parallax: cloud_parallax(base_speed),
            x: Self::start_x(kind.sprite),
            mirror_h: xorshift32(rng) % 2 == 0,
        }
    }

    /// Where a cloud drifts in from: just out of sight with the camera at
    /// the far left.
    fn start_x(sprite: &Sprite) -> f32 {
        -(sprite.width as f32)
    }

    /// Where it has drifted out of sight even with the camera at the far
    /// right. Distant clouds scroll less, so theirs comes sooner. Wrapping
    /// here rather than at the end of the room keeps every cloud in the part
    /// of the sky that can be seen.
    fn end_x(&self, world_width: i32) -> f32 {
        let max_camera = (world_width - DISPLAY_W).max(0) as f32;
        DISPLAY_W as f32 + max_camera * self.parallax
    }

    /// How far it goes from drifting in to drifting out.
    fn crossing(&self, world_width: i32) -> f32 {
        self.end_x(world_width) - Self::start_x(self.sprite)
    }
}

/// New weather's clouds on their way in behind the old ones.
struct Front {
    /// How many clouds the new weather has.
    count: usize,
    /// How many of them have come in so far.
    entered: usize,
    /// How far the sky has blown past, as a share of the way across it.
    blown: f32,
    /// How far it'll have blown when the next cloud comes in.
    next_at: f32,
}

impl Front {
    fn new(count: usize, rng: &mut u32) -> Self {
        let mut front = Self { count, entered: 0, blown: 0.0, next_at: 0.0 };
        front.plan_next(rng);
        front
    }

    /// Each cloud has an even stretch of the sky to come in on, somewhere
    /// along it.
    fn plan_next(&mut self, rng: &mut u32) {
        self.next_at = (self.entered as f32 + crate::rand::rand_f32(rng)) / self.count as f32;
    }

    fn still_to_enter(&self) -> usize {
        self.count - self.entered
    }

    fn done(&self) -> bool {
        self.blown >= 1.0 && self.still_to_enter() == 0
    }
}

/// The weather as one room's sky was showing it, to carry on from in the
/// next room's.
#[derive(Clone, Copy)]
pub(crate) struct ShownWeather {
    weather: Weather,
    falling: Falling,
    /// Seconds the weather has been something else since.
    behind: f32,
}

impl ShownWeather {
    /// Keep up with the real weather while no room shows it. A change
    /// waits to be seen, but not for ever.
    pub(crate) fn tick(&mut self, ctx: &GameContext, dt: f32) {
        let (weather, wind) = (ctx.weather, crate::wind::hourly(ctx));
        if self.weather == weather {
            self.falling.ease(weather, wind, true, dt);
            return;
        }
        self.behind += dt;
        if self.behind >= FRONT_SECS {
            *self = Self { weather, falling: Falling::of(weather, wind), behind: 0.0 };
        }
    }
}

/// 0 for the slowest, farthest clouds to 1 for the fastest, nearest ones.
fn cloud_nearness(base_speed: f32) -> f32 {
    ((base_speed - CLOUD_SPEED_MIN) / (CLOUD_SPEED_MAX - CLOUD_SPEED_MIN)).clamp(0.0, 1.0)
}

fn cloud_parallax(base_speed: f32) -> f32 {
    CLOUD_PARALLAX_FAR + cloud_nearness(base_speed) * (CLOUD_PARALLAX_NEAR - CLOUD_PARALLAX_FAR)
}

/// A drawn lightning bolt: a zig-zag of line segments between random
/// nodes, in background-parallax world coordinates (like the sun and moon).
///
/// Its timeline is counted in frames (`step` advances once per sky update,
/// and the game draws once per update): the bolt grows down over
/// `draw_steps` frames, the screen flashes on the frame it reaches the
/// ground, then it holds for `hold_steps` frames and vanishes.
struct LightningStrike {
    nodes: Vec<(i16, i16), STRIKE_MAX_NODES>,
    draw_steps: u8,
    hold_steps: u8,
    step: u8,
}

impl LightningStrike {
    /// Build a bolt that starts at the top of the screen, somewhere within
    /// the visible span for `bg_offset`, and steps down to the ground.
    fn generate(rng: &mut u32, bg_offset: i32) -> Self {
        use crate::rand::rand_range_u32;

        let start_x = bg_offset
            + rand_range_u32(
                rng,
                STRIKE_START_MARGIN as u32,
                (DISPLAY_W - 1 - STRIKE_START_MARGIN) as u32,
            ) as i32;
        let bottom =
            rand_range_u32(rng, LIGHTNING_BOTTOM_MIN_Y as u32, LIGHTNING_GROUND_Y as u32) as i32;

        // Each kink jumps sideways by at least STRIKE_SEG_DX_MIN and usually
        // reverses direction, so the bolt zig-zags rather than meandering.
        // Sideways travel never exceeds the drop, so no segment goes flat.
        let mut dir: i32 = if xorshift32(rng) % 2 == 0 { 1 } else { -1 };
        let mut kink = |rng: &mut u32, x: i32, dy: i32| {
            if xorshift32(rng) % 100 < STRIKE_FLIP_PCT {
                dir = -dir;
            }
            let max = STRIKE_SEG_DX_MAX.min(dy).max(STRIKE_SEG_DX_MIN);
            let dx = rand_range_u32(rng, STRIKE_SEG_DX_MIN as u32, max as u32) as i32 * dir;
            let nx = x + dx;
            // Bounce back rather than pinning against the drift limit.
            if (nx - start_x).abs() > STRIKE_MAX_DRIFT {
                dir = -dir;
                x - dx
            } else {
                nx
            }
        };

        let mut nodes = Vec::new();
        let _ = nodes.push((start_x as i16, 0));
        let (mut x, mut y) = (start_x, 0);
        // Leave room for the final ground node.
        while nodes.len() < STRIKE_MAX_NODES - 1 {
            let dy = rand_range_u32(rng, STRIKE_SEG_DY_MIN, STRIKE_SEG_DY_MAX) as i32;
            // Stop while there is still a full-size drop left to the ground.
            if y + dy + STRIKE_SEG_DY_MIN as i32 > bottom {
                break;
            }
            y += dy;
            x = kink(rng, x, dy);
            let _ = nodes.push((x as i16, y as i16));
        }
        x = kink(rng, x, bottom - y);
        let _ = nodes.push((x as i16, bottom as i16));

        Self {
            nodes,
            draw_steps: rand_range_u32(rng, 2, 3) as u8,
            hold_steps: rand_range_u32(rng, 1, 2) as u8,
            step: 0,
        }
    }

    /// The frame on which the bolt reaches the ground (and the screen flashes).
    fn connect_step(&self) -> u8 {
        self.draw_steps - 1
    }

    fn finished(&self) -> bool {
        self.step >= self.draw_steps + self.hold_steps
    }

    /// Nodes visible this frame: a growing prefix while drawing, then all.
    fn revealed_nodes(&self) -> &[(i16, i16)] {
        let segs = self.nodes.len().saturating_sub(1);
        let shown = if self.step < self.draw_steps {
            let num = segs * (self.step as usize + 1);
            let den = self.draw_steps as usize;
            (num + den - 1) / den
        } else {
            segs
        };
        &self.nodes[..(shown + 1).min(self.nodes.len())]
    }
}

pub struct SkyRenderer {
    world_width: i32,
    /// Camera position, set by the scene before each update so spawning can
    /// place things on screen.
    camera_x: i32,
    elapsed_time: f32,
    stars: [Star; STAR_COUNT],
    twinkle: Twinkle,
    sun_anim_timer: f32,
    sun_anim_frame: usize,
    clouds: Vec<Cloud, MAX_CLOUDS>,
    cloud_speed_mult: f32,
    /// New weather blowing in, until its clouds have replaced the old ones.
    front: Option<Front>,
    /// How hard it's blowing, 0 to 1: the clouds hurry along with it.
    gust: f32,
    /// The weather being shown, or on its way in.
    last_weather: Option<Weather>,
    shooting_star: Option<ShootingStarEvent>,
    sky_event: Option<SkyEventEntity>,
    precip: Precip,
    lightning_active: bool,
    lightning_flashes_remaining: u8,
    lightning_timer: f32,
    lightning_invert: bool,
    strike: Option<LightningStrike>,
    rng: u32,
    star_seed: u32,
    /// Parameters of the most recently spawned shooting star, if it
    /// has not yet been read by `take_just_spawned_shooting_star`.
    /// Used by `LocationScene` during a visit to broadcast a `vss `
    /// frame on the inviter side. Locally-spawned and packet-spawned
    /// stars both set this; the caller is responsible for not
    /// echoing packet-driven spawns back across the wire.
    just_spawned_ss: Option<(f32, f32, f32, f32, f32)>,
    /// Same as `just_spawned_ss` but for balloon / plane spawns.
    /// Tuple is `(event_idx, going_right, y, speed)`.
    just_spawned_se: Option<(u8, bool, i16, f32)>,
    /// Same again, for birds.
    just_spawned_birds: Option<BirdSpawn>,
    /// A lightning flash began and hasn't been read by `take_flash` yet:
    /// `true` for one with a drawn bolt (close by), `false` for flashes only.
    just_flashed: Option<bool>,
    /// Holiday fireworks (see `crate::holidays`).
    fireworks: crate::fireworks::Fireworks,
}

impl SkyRenderer {
    pub fn new(world_width: i32) -> Self {
        let mut seed = Instant::now().duration_since_epoch().as_micros() as u32;
        seed ^= 0xdead_beef;
        if seed == 0 {
            seed = 1;
        }
        Self {
            world_width,
            camera_x: 0,
            elapsed_time: 0.0,
            stars: generate_stars(STAR_SEED),
            twinkle: Twinkle::new(),
            sun_anim_timer: 0.0,
            sun_anim_frame: 0,
            clouds: Vec::new(),
            cloud_speed_mult: 1.0,
            front: None,
            gust: 0.0,
            last_weather: None,
            shooting_star: None,
            sky_event: None,
            precip: Precip::new(),
            lightning_active: false,
            lightning_flashes_remaining: 0,
            lightning_timer: 0.0,
            lightning_invert: false,
            strike: None,
            rng: seed,
            star_seed: STAR_SEED,
            just_spawned_ss: None,
            just_spawned_se: None,
            just_spawned_birds: None,
            just_flashed: None,
            fireworks: crate::fireworks::Fireworks::new(),
        }
    }

    /// Regenerate the star field from a pet seed so each pet has a unique but
    /// stable starscape.
    pub fn reseed_stars(&mut self, pet_seed: u64) {
        let s = star_seed(pet_seed);
        if s == self.star_seed {
            return;
        }
        self.star_seed = s;
        self.stars = generate_stars(s);
    }

    pub fn lightning_invert(&self) -> bool {
        self.lightning_invert
    }

    /// Tell the sky where the camera is, so things spawned during `update`
    /// (a lightning bolt) can be placed on screen.
    pub fn set_camera_x(&mut self, camera_x: i32) {
        self.camera_x = camera_x;
    }

    fn spawn_shooting_star(&mut self) {
        let ss = ShootingStarEvent::random(&mut self.rng);
        self.just_spawned_ss = Some((ss.x, ss.y, ss.max_length, ss.speed_x, ss.speed_y));
        self.shooting_star = Some(ss);
    }

    /// Spawn a shooting star using parameters provided by an inbound
    /// `vss ` packet from the playdate inviter. Skips the
    /// "already-have-one" check so a packet-driven star can ride on
    /// top of any local timing. Does **not** flag
    /// `just_spawned_ss`, since this came from the wire and we don't
    /// want to echo it back.
    pub fn spawn_shooting_star_from_packet(
        &mut self,
        x: f32,
        y: f32,
        max_length: f32,
        sx: f32,
        sy: f32,
    ) {
        self.shooting_star = Some(ShootingStarEvent::new(x, y, max_length, sx, sy));
    }

    /// Seed the weather's dice from the game's RNG. Lightning can startle
    /// the cat, so a seeded run (the balance sim) needs it to strike the
    /// same way every time.
    pub fn reseed(&mut self, seed: u32) {
        self.rng = seed.max(1);
    }

    /// Read-and-clear a lightning flash that just began: `Some(true)` for
    /// one with a bolt, `Some(false)` for flashes only.
    pub fn take_flash(&mut self) -> Option<bool> {
        self.just_flashed.take()
    }

    /// Read-and-clear the most recent locally-spawned shooting star's
    /// params. `LocationScene` polls this on the inviter side so it
    /// can broadcast a `vss ` to the invitee.
    pub fn take_just_spawned_shooting_star(&mut self) -> Option<(f32, f32, f32, f32, f32)> {
        self.just_spawned_ss.take()
    }

    /// Send out a balloon or plane. In the rain, nothing comes when it would
    /// have been a balloon, so planes are no more common than usual.
    fn spawn_sky_event(&mut self, weather: Weather) {
        let evt_idx = (xorshift32(&mut self.rng) as usize) % SKY_EVENT_TYPES.len();
        let event_type = &SKY_EVENT_TYPES[evt_idx];
        if matches!(weather, Weather::Rain | Weather::Storm) && !event_type.out_in_rain {
            return;
        }
        let going_right = xorshift32(&mut self.rng) % 2 == 0;
        let start_x = if going_right {
            -(event_type.sprite.width as f32) - 10.0
        } else {
            self.world_width as f32 + 10.0
        };
        let y = (xorshift32(&mut self.rng) % 21 + 2) as i16; // 2..=22
        let speed_var = (xorshift32(&mut self.rng) % 41) as f32 / 100.0; // 0.0..0.4
        let speed = event_type.speed * (0.8 + speed_var);
        self.sky_event = Some(SkyEventEntity {
            sprite: event_type.sprite,
            x: start_x,
            y,
            speed,
            going_right,
            mirror_when_right: event_type.mirror_when_right,
            world_width: self.world_width,
            active: true,
            flock: None,
        });
        self.just_spawned_se = Some((evt_idx as u8, going_right, y, speed));
    }

    /// Spawn a sky event (balloon / plane) using parameters from an
    /// inbound `vse ` packet. Index out-of-range wraps via modulo. Does
    /// not flag `just_spawned_se`, so a packet-driven spawn isn't echoed
    /// back.
    pub fn spawn_sky_event_from_packet(
        &mut self,
        event_idx: u8,
        going_right: bool,
        y: i16,
        speed: f32,
    ) {
        if SKY_EVENT_TYPES.is_empty() {
            return;
        }
        let idx = (event_idx as usize) % SKY_EVENT_TYPES.len();
        let event_type = &SKY_EVENT_TYPES[idx];
        let start_x = if going_right {
            -(event_type.sprite.width as f32) - 10.0
        } else {
            self.world_width as f32 + 10.0
        };
        self.sky_event = Some(SkyEventEntity {
            sprite: event_type.sprite,
            x: start_x,
            y,
            speed,
            going_right,
            mirror_when_right: event_type.mirror_when_right,
            world_width: self.world_width,
            active: true,
            flock: None,
        });
    }

    /// Read-and-clear the most recent locally-spawned sky-event's
    /// params. Counterpart to [`Self::take_just_spawned_shooting_star`].
    pub fn take_just_spawned_sky_event(&mut self) -> Option<(u8, bool, i16, f32)> {
        self.just_spawned_se.take()
    }

    fn spawn_birds(&mut self, ctx: &GameContext) {
        let spawn = BirdSpawn {
            far: rand_bool(&mut self.rng, FAR_BIRDS_CHANCE),
            going_right: rand_bool(&mut self.rng, birds_right_chance(ctx)),
            seed: child_seed(&mut self.rng),
        };
        self.spawn_birds_from_packet(spawn);
        self.just_spawned_birds = Some(spawn);
    }

    /// Send out the flock from an inbound `vbd ` packet. Not flagged in
    /// `just_spawned_birds`, so it isn't echoed back.
    pub fn spawn_birds_from_packet(&mut self, spawn: BirdSpawn) {
        self.sky_event = Some(SkyEventEntity::birds(spawn, self.world_width));
    }

    /// Read-and-clear the most recent locally-spawned birds.
    pub fn take_just_spawned_birds(&mut self) -> Option<BirdSpawn> {
        self.just_spawned_birds.take()
    }

    /// Take the balloon, plane or birds out of this sky, to carry it over to the
    /// next room's (see `SceneManager::swap_to`).
    pub(crate) fn take_sky_event(&mut self) -> Option<SkyEventEntity> {
        self.sky_event.take()
    }

    /// Carry on a balloon, plane or birds from another room's sky. Not a new
    /// spawn, so a playdate isn't told about it again.
    pub(crate) fn resume_sky_event(&mut self, mut event: SkyEventEntity) {
        event.world_width = self.world_width;
        self.sky_event = Some(event);
    }

    /// Where the balloon, plane or lead bird is, if one is out.
    pub fn sky_event_x(&self) -> Option<f32> {
        self.sky_event.as_ref().map(|e| e.x)
    }

    fn meteor_rate(&self, ctx: &GameContext) -> f32 {
        if !meteor_weather_ok(ctx.weather) {
            return 0.0;
        }
        let mut rate = METEOR_BASE_RATE * meteor_season_mult(ctx.season);
        if ctx.meteor_shower_timer > 0.0 {
            rate *= METEOR_SHOWER_MULT;
        }
        // The moon joining the planets brings a shower of its own, as good
        // as summer's whatever the season.
        if ctx.moon_alignment_happening() {
            rate = rate.max(METEOR_BASE_RATE * METEOR_SHOWER_MULT);
        }
        rate
    }

    fn maybe_spawn_shooting_star(&mut self, ctx: &GameContext) {
        if self.shooting_star.is_some() {
            return;
        }
        if !TimeCategory::from_hour(ctx.time_hours).show_stars() {
            return;
        }
        let rate = self.meteor_rate(ctx);
        let roll = (xorshift32(&mut self.rng) % 1_000_000) as f32 / 1_000_000.0;
        if roll < rate {
            self.spawn_shooting_star();
        }
    }

    fn maybe_spawn_sky_event(&mut self, ctx: &GameContext) {
        // A playdate guest sees only what the host's sky sends over.
        if self.sky_event.is_some() || crate::visit_world::is_guest(ctx) {
            return;
        }
        let cat = TimeCategory::from_hour(ctx.time_hours);
        if matches!(
            cat,
            TimeCategory::Morning | TimeCategory::Noon | TimeCategory::Afternoon
        ) {
            let roll = (xorshift32(&mut self.rng) % 1_000_000) as f32 / 1_000_000.0;
            if roll < SKY_EVENT_SPAWN_RATE {
                self.spawn_sky_event(ctx.weather);
                return;
            }
        }
        let rate = bird_rate(ctx);
        if rate > 0.0 && rand_bool(&mut self.rng, rate) {
            self.spawn_birds(ctx);
        }
    }

    pub fn update(&mut self, ctx: &GameContext, dt: f32) {
        // Spawns nobody picked up since the last update are old news: a
        // playdate that starts later shouldn't hear of them.
        self.just_spawned_ss = None;
        self.just_spawned_se = None;
        self.just_spawned_birds = None;
        self.elapsed_time += dt;
        self.twinkle.update(dt);

        self.sun_anim_timer += dt;
        if self.sun_anim_timer > SUN_FRAME_PERIOD {
            self.sun_anim_timer = 0.0;
            self.sun_anim_frame = (self.sun_anim_frame + 1) % SUN.frames.len();
        }

        let wind = crate::wind::hourly(ctx);
        match self.last_weather {
            Some(w) if w == ctx.weather => {}
            Some(_) => self.change_weather(ctx.weather),
            None => self.settle(ctx.weather, Falling::of(ctx.weather, wind)),
        }
        self.update_clouds(ctx.weather, dt);

        if let Some(ss) = self.shooting_star.as_mut() {
            ss.update(dt);
            if !ss.active {
                self.shooting_star = None;
            }
        }
        if let Some(se) = self.sky_event.as_mut() {
            if !se.update(dt) {
                self.sky_event = None;
            }
        }

        self.maybe_spawn_shooting_star(ctx);
        self.maybe_spawn_sky_event(ctx);
        // Fireworks wait out rain, but not snow.
        let fireworks_on = ctx.holidays().fireworks() && !matches!(ctx.weather, Weather::Rain | Weather::Storm);
        if fireworks_on || self.fireworks.active() {
            let sky_offset = (self.camera_x as f32 * SKY_PARALLAX_BG) as i32;
            self.fireworks.update(dt, fireworks_on, sky_offset, &mut self.rng);
        }
        let covered = self.clouds.len() * 2 >= weather_cloud_config(ctx.weather).0 as usize;
        self.precip.update(ctx.weather, wind, covered, dt, self.elapsed_time, &mut self.rng);
        self.update_lightning(ctx, dt);

        // TODO: implement get_star_offset (time-of-night + seasonal drift), a
        // small slow shift of the star field over time.
    }

    fn update_lightning(&mut self, ctx: &GameContext, dt: f32) {
        if let Some(strike) = self.strike.as_mut() {
            strike.step += 1;
            if strike.finished() {
                self.strike = None;
                self.lightning_active = false;
                self.lightning_invert = false;
            } else {
                self.lightning_invert = strike.step == strike.connect_step();
            }
        } else if self.lightning_active {
            self.lightning_timer -= dt;
            if self.lightning_timer <= 0.0 {
                self.lightning_invert = !self.lightning_invert;
                self.lightning_flashes_remaining = self.lightning_flashes_remaining.saturating_sub(1);
                if self.lightning_flashes_remaining == 0 {
                    self.lightning_active = false;
                    self.lightning_invert = false;
                } else {
                    self.lightning_timer = LIGHTNING_FLASH_INTERVAL;
                }
            }
        } else if ctx.weather == Weather::Storm && self.precip.falling().storm_arrived() {
            let roll = (xorshift32(&mut self.rng) % 100_000) as f32 / 100_000.0;
            if roll < LIGHTNING_SPAWN_RATE {
                self.lightning_active = true;
                let bolt = xorshift32(&mut self.rng) % 100 < LIGHTNING_STRIKE_CHANCE_PCT;
                self.just_flashed = Some(bolt);
                if bolt {
                    let bg_offset = (self.camera_x as f32 * SKY_PARALLAX_BG) as i32;
                    let strike = LightningStrike::generate(&mut self.rng, bg_offset);
                    // Stays un-inverted while the bolt grows, unless it
                    // connects on its very first frame.
                    self.lightning_invert = strike.step == strike.connect_step();
                    self.strike = Some(strike);
                    return;
                }
                let num_inversions = (xorshift32(&mut self.rng) % 4 + 2) as u8;
                self.lightning_flashes_remaining = num_inversions * 2;
                self.lightning_timer = LIGHTNING_FLASH_INTERVAL;
                self.lightning_invert = true;
            }
        }
    }

    fn sort_clouds(&mut self) {
        // Slow clouds are the distant layer (lower parallax), so draw them
        // first and let faster, nearer clouds layer on top.
        self.clouds
            .sort_unstable_by(|a, b| a.base_speed.partial_cmp(&b.base_speed).unwrap_or(core::cmp::Ordering::Equal));
    }

    /// Show `weather` as if it had been on all along, with this much
    /// `falling`.
    fn settle(&mut self, weather: Weather, falling: Falling) {
        let (min_count, max_count, speed_mult) = weather_cloud_config(weather);
        let count = rand_range_u32(&mut self.rng, min_count as u32, max_count as u32) as usize;
        self.cloud_speed_mult = speed_mult;
        self.front = None;
        self.gust = 0.0;
        self.clouds.clear();
        for i in 0..count {
            let mut cloud = Cloud::roll(&mut self.rng, weather);
            // Spread over the whole loop they drift around, so there's no
            // empty stretch waiting to come into view.
            let along = (i as f32 + crate::rand::rand_f32(&mut self.rng)) / count as f32;
            cloud.x += along * cloud.crossing(self.world_width);
            let _ = self.clouds.push(cloud);
        }
        self.sort_clouds();
        self.precip.fill(falling, &mut self.rng);
        self.last_weather = Some(weather);
    }

    /// The weather has just become `weather`: have its clouds blow in, unless
    /// there are about as many already.
    fn change_weather(&mut self, weather: Weather) {
        let (min_count, max_count, _) = weather_cloud_config(weather);
        let (min_count, max_count) = (min_count as usize, max_count as usize);
        let count = self.front.as_ref().map_or(self.clouds.len(), |f| f.count);
        if !(min_count..=max_count).contains(&count) {
            let count = rand_range_u32(&mut self.rng, min_count as u32, max_count as u32) as usize;
            self.front = Some(Front::new(count, &mut self.rng));
        }
        self.last_weather = Some(weather);
    }

    fn update_clouds(&mut self, weather: Weather, dt: f32) {
        let ease = (dt * GUST_EASE).min(1.0);
        let blowing = if self.front.is_some() { 1.0 } else { 0.0 };
        self.gust += (blowing - self.gust) * ease;
        self.cloud_speed_mult += (weather_cloud_config(weather).2 - self.cloud_speed_mult) * ease;

        // Every cloud is blown across in the same time, whatever the room's
        // width, the nearer ones going further.
        let blown = dt * self.gust / FRONT_SECS;
        let mut resort = false;
        let mut i = 0;
        while i < self.clouds.len() {
            // Any of the old clouds still about: what goes now isn't replaced.
            let old_left = self.front.as_ref().is_some_and(|f| self.clouds.len() > f.entered);
            let cloud = &mut self.clouds[i];
            cloud.x += dt * cloud.base_speed * self.cloud_speed_mult * CLOUD_DRIFT_SCALE;
            cloud.x += blown * cloud.crossing(self.world_width);
            if cloud.x > cloud.end_x(self.world_width) {
                if old_left {
                    self.clouds.remove(i);
                    continue;
                }
                // Off screen at both ends, so a different cloud can drift in.
                *cloud = Cloud::roll(&mut self.rng, weather);
                resort = true;
            }
            i += 1;
        }

        if let Some(front) = self.front.as_mut() {
            front.blown += blown;
            while front.still_to_enter() > 0 && front.blown >= front.next_at && !self.clouds.is_full() {
                let _ = self.clouds.push(Cloud::roll(&mut self.rng, weather));
                front.entered += 1;
                front.plan_next(&mut self.rng);
                resort = true;
            }
            if front.done() {
                self.front = None;
            }
        }
        if resort {
            self.sort_clouds();
        }
    }

    /// How hard new weather is blowing in, 0 (not) to 1.
    pub fn gust(&self) -> f32 {
        self.gust
    }

    /// How hard the rain is coming down: 0 is dry, 1 is rain and 2 a storm.
    pub fn rain_heaviness(&self) -> f32 {
        self.precip.falling().rain_heaviness()
    }

    /// Forget the weather shown so far: the next update shows what it is
    /// then, with no change to watch.
    pub fn forget_weather(&mut self) {
        self.last_weather = None;
    }

    /// The weather as it's showing now, to carry over to the next room's
    /// sky (see `SceneManager::swap_to`).
    pub(crate) fn shown_weather(&self) -> Option<ShownWeather> {
        let weather = self.last_weather?;
        Some(ShownWeather { weather, falling: self.precip.falling(), behind: 0.0 })
    }

    /// Carry on from the weather another room's sky was showing.
    pub(crate) fn resume_weather(&mut self, shown: ShownWeather) {
        self.settle(shown.weather, shown.falling);
    }

    /// Drawn strictly farthest first, by how far away things really are:
    /// stars, Jupiter, sun, moon, shooting stars, then far off in the air
    /// (balloon, plane, little birds, fireworks), clouds, lightning, near
    /// birds, and rain or snow. Venus is behind the sun or in front of it,
    /// whichever it is. Put anything new where it belongs in that order.
    pub fn draw(&self, renderer: &mut Renderer, ctx: &GameContext, camera_x: i32) {
        let hours_f = ctx.time_hours as f32 + ctx.time_minutes as f32 / 60.0;
        let time_cat = TimeCategory::from_hour(ctx.time_hours);
        let bg_offset = (camera_x as f32 * SKY_PARALLAX_BG) as i32;

        // The stars come out at night, and while the sun is all covered.
        let totality = sun_cover(ctx) == Some(SunCover::Whole);
        if time_cat.show_stars() || totality {
            self.draw_stars(renderer, ctx, bg_offset);
        }
        let planets = ctx.planets();
        if let Some(Planets { venus, jupiter }) = &planets {
            let size = if totality { planet_size(1.0, jupiter, JUPITER_NEAR_FAR) } else { jupiter_size(hours_f, jupiter) };
            draw_planet(renderer, planet_middle(hours_f, jupiter.age, JUPITER_DROP), bg_offset, jupiter, size);
            if venus.distance >= 1.0 {
                draw_venus(renderer, hours_f, venus, totality, bg_offset);
            }
        }
        // The moon goes in front of the sun, so it can eclipse it.
        self.draw_sun(renderer, hours_f, bg_offset, ctx.temperature);
        if let Some(venus) = planets.map(|p| p.venus).filter(|v| v.distance < 1.0) {
            draw_venus(renderer, hours_f, &venus, totality, bg_offset);
        }
        let (moon_age, drop) = (ctx.moon_age(), moon_drop(ctx.moon_phase, ctx.eclipse()));
        self.draw_moon(renderer, ctx.moon_phase, moon_age, drop, hours_f, bg_offset);
        if totality {
            let (x, y) = moon_pos(hours_f, moon_age, drop);
            self.draw_corona(renderer, x as i32 - bg_offset, y as i32);
        }
        if let Some(ss) = &self.shooting_star {
            ss.draw(renderer);
        }
        let (near_event, far_event) = match &self.sky_event {
            Some(se) if se.in_front_of_clouds() => (Some(se), None),
            se => (None, se.as_ref()),
        };
        if let Some(se) = far_event {
            se.draw(renderer, bg_offset);
        }
        self.fireworks.draw(renderer, bg_offset);
        // Clouds sit in front of celestial bodies so they pass over the sun/moon.
        self.draw_clouds(renderer, camera_x);
        // The bolt comes down out of the clouds, behind the rain.
        self.draw_lightning_strike(renderer, bg_offset);
        if let Some(se) = near_event {
            se.draw(renderer, bg_offset);
        }
        // Precipitation falls in front of it all.
        let precip_offset = (camera_x as f32 * PRECIP_PARALLAX) as i32;
        self.precip.draw(renderer, precip_offset);
    }

    fn draw_lightning_strike(&self, renderer: &mut Renderer, bg_offset: i32) {
        let Some(strike) = &self.strike else { return };
        for seg in strike.revealed_nodes().windows(2) {
            let (x0, y0) = seg[0];
            let (x1, y1) = seg[1];
            // Two 1px lines side by side make a 2px bolt. The bolt is mostly
            // vertical, so this stays solid through the kinks, unlike a
            // thick stroke, which leaves notches where segments meet.
            for dx in 0..LIGHTNING_STRIKE_WIDTH {
                renderer.draw_line(
                    Point::new(x0 as i32 - bg_offset + dx, y0 as i32),
                    Point::new(x1 as i32 - bg_offset + dx, y1 as i32),
                );
            }
        }
    }

    fn star_offset(&self, ctx: &GameContext) -> i32 {
        // Drift 20px per game-hour and 60px per game-year.
        let time_offset = ((self.elapsed_time % 3600.0) / 3600.0 * 20.0) as i32;
        time_offset + season_star_drift(ctx.day_number)
    }

    fn draw_stars(&self, renderer: &mut Renderer, ctx: &GameContext, camera_offset: i32) {
        let offset_x = self.star_offset(ctx);
        for star in &self.stars {
            let world_x = (star.x as i32 + offset_x).rem_euclid(STAR_FIELD_WIDTH);
            let screen_x = world_x - camera_offset;
            if screen_x < 0 || screen_x >= DISPLAY_W {
                continue;
            }
            let screen_y = star.y as i32;
            if screen_y < 0 || screen_y >= STAR_FIELD_HEIGHT {
                continue;
            }

            star.draw(renderer, screen_x, screen_y, self.twinkle.phase());
        }
    }

    fn draw_moon(
        &self,
        renderer: &mut Renderer,
        moon_phase: u8,
        moon_age: f32,
        drop: f32,
        hours_f: f32,
        camera_offset: i32,
    ) {
        let frame = MOON_PHASE_FRAMES
            .get(moon_phase as usize)
            .copied()
            .flatten();

        let (x, y) = moon_pos(hours_f, moon_age, drop);
        let (x, y) = (x as i32, y as i32);

        let screen_x = x - camera_offset;
        if screen_x + MOON.width as i32 <= 0 || screen_x >= DISPLAY_W {
            return;
        }

        let pos = Point::new(screen_x, y);
        match frame {
            Some(frame_idx) => renderer.draw_sprite(
                &MOON,
                pos,
                SpriteOpts {
                    frame: frame_idx as usize,
                    ..Default::default()
                },
            ),
            None => {
                // New phase: the disc is invisible, but its silhouette still
                // hides what's behind it: stars, or in an eclipse the sun.
                // Draw the fill mask only.
                if let Some(fill_frames) = MOON.fill_frames {
                    renderer.draw_sprite_raw(
                        fill_frames[0],
                        MOON.width,
                        MOON.height,
                        pos,
                        SpriteOpts {
                            transparent: true,
                            transparent_color: true,
                            invert: true,
                            ..Default::default()
                        },
                    );
                }
            }
        }
    }

    /// The sun's corona while the moon covers all of it (the moon's sprite
    /// at `x`, `y` on screen): a ring hugging the moon's disc, which hides the
    /// whole sun sprite, and rays, a short and a long one in turn, swapping
    /// with the sun's animation.
    fn draw_corona(&self, renderer: &mut Renderer, x: i32, y: i32) {
        // The disc's pixels run 0..16 each way, so its middle is between two.
        let (cx, cy) = (x as f32 + MOON_HALF - 0.5, y as f32 + MOON_HALF - 0.5);
        let reach = MOON_RADIUS as i32 + 2;
        for py in y - 2..y + 2 * reach {
            for px in x - 2..x + 2 * reach {
                let (dx, dy) = (px as f32 - cx, py as f32 - cy);
                let d2 = dx * dx + dy * dy;
                if d2 > MOON_RADIUS * MOON_RADIUS && d2 <= (MOON_RADIUS + 1.0) * (MOON_RADIUS + 1.0) {
                    renderer.draw_pixel(Point::new(px, py), true);
                }
            }
        }
        for k in 0..8 {
            let a = k as f32 * core::f32::consts::PI / 4.0;
            let (c, s) = (a.cos(), a.sin());
            let to = if (k + self.sun_anim_frame) % 2 == 0 { CORONA_RAY_LONG } else { CORONA_RAY_SHORT };
            let at = |r: f32| Point::new((cx + c * r).round() as i32, (cy + s * r).round() as i32);
            renderer.draw_line(at(CORONA_RAY_FROM), at(to));
        }
    }

    fn draw_sun(&self, renderer: &mut Renderer, hours_f: f32, camera_offset: i32, temperature: f32) {
        let (x, y) = sun_pos(hours_f);
        let (x, y) = (x as i32, y as i32);

        let sprite: &Sprite = if temperature > 30.0 { &SUN_HOT } else { &SUN };
        let screen_x = x - camera_offset;
        if screen_x + sprite.width as i32 <= 0 || screen_x >= DISPLAY_W {
            return;
        }

        renderer.draw_sprite(
            sprite,
            Point::new(screen_x, y),
            SpriteOpts {
                frame: self.sun_anim_frame,
                ..Default::default()
            },
        );
    }

    fn draw_clouds(&self, renderer: &mut Renderer, camera_x: i32) {
        for cloud in &self.clouds {
            let screen_x = cloud.x as i32 - (camera_x as f32 * cloud.parallax) as i32;
            if screen_x + cloud.sprite.width as i32 <= 0 || screen_x >= DISPLAY_W {
                continue;
            }
            renderer.draw_sprite(
                cloud.sprite,
                Point::new(screen_x, cloud.y as i32),
                SpriteOpts { mirror_h: cloud.mirror_h, ..Default::default() },
            );
        }
    }
}

// -- Light through a window --------------------------------------------------

/// Where light falls from, for indoor scenes that let it in through a window
/// (the garage's sunbeam). Follows the same arcs the sun and moon are drawn on,
/// so the beam always agrees with what the window shows.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SkyLight {
    /// Horizontal travel of the light: +1 means it comes from a body low on
    /// the left (rising) and heads right, -1 from the setting side heading left.
    pub dir_x: f32,
    /// 0 on the horizon, 1 at the top of the arc.
    pub elevation: f32,
    /// 0..1: how much light gets through, after moon phase and weather.
    pub strength: f32,
}

/// Below this the room is effectively dark and nothing is lit.
const MIN_LIGHT: f32 = 0.02;
/// The full moon's brightness relative to the sun.
const MOON_LIGHT: f32 = 0.45;

fn weather_light(weather: Weather) -> f32 {
    match weather {
        Weather::Clear => 1.0,
        Weather::Windy => 0.9,
        Weather::Cloudy => 0.6,
        Weather::Overcast | Weather::Snow => 0.25,
        Weather::Rain => 0.15,
        Weather::Storm => 0.0,
    }
}

/// Fraction of the moon's disc that's lit at `moon_age` (0 new, 0.5 full).
fn moon_illumination(moon_age: f32) -> f32 {
    (1.0 - (2.0 * core::f32::consts::PI * moon_age).cos()) / 2.0
}

/// How far along its arc across the sky the moon is at `hours_f` (0..24)
/// when it's `moon_age` through its cycle (0 new, 0.5 full): 0 as it rises
/// on the left, 0.5 at its height, 1 as it sets on the right; past 1 while
/// it's down.
///
/// It's highest `moon_age` of a day after the sun, as the star map's
/// orrery has it: a new moon goes over with the sun, a first quarter at
/// sunset, a full moon at midnight and a last quarter at dawn. So it rises
/// a little later every day.
pub(crate) fn moon_arc(hours_f: f32, moon_age: f32) -> f32 {
    let rise = SUN_NOON + moon_age * 24.0 - MOON_UP_HOURS / 2.0;
    let since = (hours_f - rise) % 24.0;
    let since = if since < 0.0 { since + 24.0 } else { since };
    since / MOON_UP_HOURS
}

/// Where the sun's sprite goes (its top left, in the sky's background
/// coordinates) at `hours_f`: on its arc from rising on the left to
/// setting on the right.
fn sun_pos(hours_f: f32) -> (f32, f32) {
    let t = (hours_f - SUN_RISE) / (SUN_SET - SUN_RISE);
    let y = SUN_Y_HORIZON - (SUN_Y_HORIZON - SUN_Y_PEAK) * 4.0 * t * (1.0 - t);
    (SUN_X_START + t * (SUN_X_END - SUN_X_START), y)
}

/// Where the moon's sprite goes (its top left) at `hours_f`, `moon_age`
/// through its cycle and `drop` pixels below its usual path.
fn moon_pos(hours_f: f32, moon_age: f32, drop: f32) -> (f32, f32) {
    let t = moon_arc(hours_f, moon_age);
    let y = MOON_Y_HORIZON - (MOON_Y_HORIZON - MOON_Y_PEAK) * 4.0 * t * (1.0 - t) + drop;
    (MOON_X_START + t * (MOON_X_END - MOON_X_START), y)
}

/// The x of the moon's middle, as `moon_pos` has it.
pub(crate) fn moon_middle_x(hours_f: f32, moon_age: f32) -> f32 {
    moon_pos(hours_f, moon_age, 0.0).0 + MOON_HALF
}

// -- Planets -----------------------------------------------------------------

/// Hours since a planet `age` of a day behind the sun last rose. It's up as
/// long as the sun is.
fn since_planet_rise(hours_f: f32, age: f32) -> f32 {
    (hours_f - SUN_RISE - age * 24.0 + 48.0) % 24.0
}

/// Where the middle of a planet `age` of a day behind the sun is at
/// `hours_f` (in the sky's background coordinates), `drop` below the sun's
/// path. Past its setting it carries on down, off to the right.
fn planet_middle(hours_f: f32, age: f32, drop: f32) -> (f32, f32) {
    let (x, y) = sun_pos(SUN_RISE + since_planet_rise(hours_f, age));
    (x + SUN_HALF, y + SUN_HALF + drop)
}

/// The x of a planet's middle.
pub(crate) fn planet_x(hours_f: f32, age: f32) -> f32 {
    planet_middle(hours_f, age, 0.0).0
}

/// How much of itself a planet shows at `hours_f`, 0 to 1, if it comes out
/// and goes in at `out`, taking `fade` hours over each: less near the sun.
fn planet_glow(hours_f: f32, planet: &Planet, out: (f32, f32), fade: f32) -> f32 {
    let night = (out.1 - out.0 + 24.0) % 24.0;
    let into = (hours_f - out.0 + 24.0) % 24.0;
    let dark = into.min(night - into) / fade;
    let clear = (planet.from_sun() - GLARE) / (CLEAR_OF_GLARE - GLARE);
    dark.min(clear).clamp(0.0, 1.0)
}

fn venus_size(hours_f: f32, venus: &Planet) -> u8 {
    planet_size(planet_glow(hours_f, venus, VENUS_OUT, VENUS_FADE), venus, VENUS_NEAR_FAR)
}

fn jupiter_size(hours_f: f32, jupiter: &Planet) -> u8 {
    planet_size(planet_glow(hours_f, jupiter, JUPITER_OUT, JUPITER_FADE), jupiter, JUPITER_NEAR_FAR)
}

/// How big a planet is when it shows `glow` of itself (see `draw_planet`),
/// looking large nearer than `near` and tiny further than `far`.
fn planet_size(glow: f32, planet: &Planet, (near, far): (f32, f32)) -> u8 {
    let brightest = match planet.distance {
        d if d < near => 5.0,
        d if d <= far => 4.0,
        _ => 3.0,
    };
    (glow * brightest).ceil() as u8
}

fn draw_venus(renderer: &mut Renderer, hours_f: f32, venus: &Planet, totality: bool, camera_offset: i32) {
    let size = if totality { planet_size(1.0, venus, VENUS_NEAR_FAR) } else { venus_size(hours_f, venus) };
    draw_planet(renderer, planet_middle(hours_f, venus.age, VENUS_DROP), camera_offset, venus, size);
}

/// A planet: a steady light, which is how to tell it from a star. It grows
/// from nothing (0) through a dot and a plus to a tiny disc (3), a small one
/// and a large one (5), lit on the side the sun is.
fn draw_planet(renderer: &mut Renderer, middle: (f32, f32), camera_offset: i32, planet: &Planet, size: u8) {
    let (x, y) = (middle.0.floor() as i32 - camera_offset, middle.1.floor() as i32);
    if size >= 3 {
        let sprite = [&PLANET_TINY, &PLANET_SMALL, &PLANET_LARGE][size as usize - 3];
        let frame = match planet.lit() {
            lit if lit > NEARLY_FULL || planet.from_sun() > NIGHT_SIDE => 2,
            lit if lit < CRESCENT => 0,
            _ => 1,
        };
        let opts = SpriteOpts { frame, mirror_h: !planet.evening(), ..Default::default() };
        let middle = (sprite.width as i32 - 1) / 2;
        renderer.draw_sprite(sprite, Point::new(x - middle, y - middle), opts);
        return;
    }
    for (dx, dy) in [(0, 0), (-1, 0), (1, 0), (0, -1), (0, 1)].into_iter().take([0, 1, 5][size as usize]) {
        renderer.draw_pixel(Point::new(x + dx, y + dy), true);
    }
}

/// Where the lined-up planets are, if they're lined up today and out right
/// now: how far along their way across the sky, 0 to 1 (Jupiter's, with
/// Venus by it or hidden).
pub(crate) fn aligned_planets_out(ctx: &GameContext) -> Option<f32> {
    let hours_f = ctx.time_hours as f32 + ctx.time_minutes as f32 / 60.0;
    // None are out by day, which saves working them out.
    if (VENUS_OUT.1..VENUS_OUT.0).contains(&hours_f) {
        return None;
    }
    let alignment = ctx.alignment()?;
    let Planets { venus, jupiter } = ctx.planets()?;
    let up = |p: &Planet| since_planet_rise(hours_f, p.age) / (SUN_SET - SUN_RISE);
    let out = match alignment.lineup {
        Lineup::Meeting => venus_size(hours_f, &venus) > 0 && up(&venus) <= 1.0,
        Lineup::Row => jupiter_size(hours_f, &jupiter) > 0,
    };
    Some(up(&jupiter)).filter(|&along| out && along <= 1.0)
}

/// How far below its usual path the moon goes while it shows `moon_phase`,
/// with `eclipse` on today. Only the new moon ever moves off it: right
/// through the sun in a total eclipse, a little under it in a partial one,
/// and well under it the rest of the time. Today's eclipse only changes at
/// midnight, when the new moon is down, so it never jumps in the sky.
fn moon_drop(moon_phase: u8, eclipse: Option<Eclipse>) -> f32 {
    if moon_phase != 0 {
        return 0.0;
    }
    match eclipse {
        Some(Eclipse::Total) => 0.0,
        Some(Eclipse::Partial { deep: true }) => DEEP_PARTIAL_DROP,
        Some(Eclipse::Partial { deep: false }) => SHALLOW_PARTIAL_DROP,
        None => MISS_DROP,
    }
}

/// How much of the sun the moon is covering.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum SunCover {
    /// A bite out of it.
    Part,
    /// All its core, leaving only the rays.
    Whole,
}

/// How much of the sun the moon covers at `hours_f`, if any, while it
/// shows `moon_phase`, `moon_age` through its cycle, with `eclipse` on.
fn sun_cover_at(hours_f: f32, moon_phase: u8, moon_age: f32, eclipse: Option<Eclipse>) -> Option<SunCover> {
    if !(SUN_RISE..SUN_SET).contains(&hours_f) || !(0.0..=1.0).contains(&moon_arc(hours_f, moon_age)) {
        return None;
    }
    let (sx, sy) = sun_pos(hours_f);
    let (mx, my) = moon_pos(hours_f, moon_age, moon_drop(moon_phase, eclipse));
    let (dx, dy) = (sx + SUN_HALF - mx - MOON_HALF, sy + SUN_HALF - my - MOON_HALF);
    let d2 = dx * dx + dy * dy;
    let reach = MOON_RADIUS + SUN_CORE_RADIUS;
    if d2 <= TOTALITY_PX * TOTALITY_PX {
        Some(SunCover::Whole)
    } else if d2 < reach * reach {
        Some(SunCover::Part)
    } else {
        None
    }
}

/// How much of the sun the moon is covering right now, if any.
pub fn sun_cover(ctx: &GameContext) -> Option<SunCover> {
    let hours_f = ctx.time_hours as f32 + ctx.time_minutes as f32 / 60.0;
    sun_cover_at(hours_f, ctx.moon_phase, ctx.moon_age(), ctx.eclipse())
}

/// The light from whichever body is up at `hours_f` (0..24), with the moon
/// `moon_age` through its cycle (0 new, 0.5 full). The sun wins while it's
/// up, even with the moon in the sky too.
pub fn sky_light(hours_f: f32, moon_age: f32, weather: Weather) -> Option<SkyLight> {
    let (t, base) = if (SUN_RISE..SUN_SET).contains(&hours_f) {
        ((hours_f - SUN_RISE) / (SUN_SET - SUN_RISE), 1.0)
    } else {
        let t = moon_arc(hours_f, moon_age);
        if !(0.0..=1.0).contains(&t) {
            return None;
        }
        (t, MOON_LIGHT * moon_illumination(moon_age))
    };
    let elevation = 4.0 * t * (1.0 - t);
    let strength = base * (0.35 + 0.65 * elevation) * weather_light(weather);
    if strength < MIN_LIGHT {
        return None;
    }
    Some(SkyLight {
        dir_x: ((0.5 - t) * 2.0).clamp(-1.0, 1.0),
        elevation,
        strength: strength.min(1.0),
    })
}

/// `sky_light` for the current game time.
pub fn sky_light_now(ctx: &GameContext) -> Option<SkyLight> {
    let hours_f = ctx.time_hours as f32 + ctx.time_minutes as f32 / 60.0;
    sky_light(hours_f, ctx.moon_age(), ctx.weather)
}

#[cfg(test)]
mod light_tests {
    use super::*;

    #[test]
    fn morning_sun_shines_right_and_evening_left() {
        let am = sky_light(8.0, 0.0, Weather::Clear).unwrap();
        let pm = sky_light(16.0, 0.0, Weather::Clear).unwrap();
        assert!(am.dir_x > 0.0);
        assert!(pm.dir_x < 0.0);
        assert!((am.dir_x + pm.dir_x).abs() < 1e-4);
    }

    #[test]
    fn noon_is_brightest_and_overhead() {
        let noon = sky_light(12.0, 0.0, Weather::Clear).unwrap();
        let am = sky_light(7.0, 0.0, Weather::Clear).unwrap();
        assert!(noon.dir_x.abs() < 0.01);
        assert!(noon.elevation > 0.99);
        assert!(noon.strength > am.strength);
    }

    #[test]
    fn new_moon_and_storms_are_dark() {
        assert!(sky_light(23.0, 0.0, Weather::Clear).is_none());
        assert!(sky_light(12.0, 0.5, Weather::Storm).is_none());
    }

    #[test]
    fn full_moon_is_dimmer_than_sun_and_brighter_than_crescent() {
        let full = sky_light(23.0, 0.5, Weather::Clear).unwrap();
        let sun = sky_light(12.0, 0.5, Weather::Clear).unwrap();
        assert!(full.strength < sun.strength);
        // A crescent is never up that late, so compare the discs.
        assert!(moon_illumination(0.125) < moon_illumination(0.5));
    }

    #[test]
    fn clouds_dim_the_light() {
        let clear = sky_light(12.0, 0.0, Weather::Clear).unwrap();
        let cloudy = sky_light(12.0, 0.0, Weather::Cloudy).unwrap();
        let overcast = sky_light(12.0, 0.0, Weather::Overcast).unwrap();
        assert!(cloudy.strength < clear.strength);
        assert!(overcast.strength < cloudy.strength);
    }

    /// The moon is highest its age's share of a day after the sun (as the
    /// star map has it), and rises a little later each day without
    /// jumping at midnight.
    #[test]
    fn the_moon_rises_later_through_its_cycle() {
        for (age, highest) in [(0.0, 12.0), (0.25, 18.0), (0.5, 0.0), (0.75, 6.0)] {
            assert!((moon_arc(highest, age) - 0.5).abs() < 1e-4, "age {age}");
        }
        use crate::time_system::moon_age;
        for day in 0..96 {
            let before = moon_arc(23.99, moon_age(day, 23.99));
            let after = moon_arc(0.0, moon_age(day + 1, 0.0));
            // The arc wraps from 2 (down) to 0 (rising).
            let d = (after - before).abs();
            assert!(d < 0.01 || (2.0 - d).abs() < 0.01, "day {day}: {before} -> {after}");
        }
    }

    /// The new moon covers the whole sun's core at some point on a total
    /// eclipse day, only part of it on a partial day, and on any other new
    /// moon day passes clear of it, rays and all.
    #[test]
    fn the_new_moon_only_crosses_the_sun_in_an_eclipse() {
        use crate::time_system::{eclipse_on, moon_age, moon_phase_for_day};
        let mut seen = [false; 3];
        for day in 0..365 * 3 {
            if moon_phase_for_day(day) != 0 {
                continue;
            }
            let eclipse = eclipse_on(day, 66);
            let mut most = None;
            let mut nearest = f32::MAX;
            for step in 0..24 * 12 {
                let h = step as f32 / 12.0;
                let age = moon_age(day, h);
                let cover = sun_cover_at(h, 0, age, eclipse);
                if cover == Some(SunCover::Whole) || most.is_none() {
                    most = cover.or(most);
                }
                if (SUN_RISE..SUN_SET).contains(&h) && (0.0..=1.0).contains(&moon_arc(h, age)) {
                    let (sx, sy) = sun_pos(h);
                    let (mx, my) = moon_pos(h, age, moon_drop(0, eclipse));
                    let (dx, dy) = (sx + SUN_HALF - mx - MOON_HALF, sy + SUN_HALF - my - MOON_HALF);
                    nearest = nearest.min((dx * dx + dy * dy).sqrt());
                }
            }
            match eclipse {
                Some(Eclipse::Total) => {
                    assert_eq!(most, Some(SunCover::Whole), "day {day}");
                    seen[0] = true;
                }
                Some(Eclipse::Partial { .. }) => {
                    assert_eq!(most, Some(SunCover::Part), "day {day}");
                    seen[1] = true;
                }
                // Clear of the sun's rays too (moon radius plus 8.5).
                None => {
                    assert!(nearest > MOON_RADIUS + SUN_HALF, "day {day}: {nearest}");
                    seen[2] = true;
                }
            }
        }
        assert_eq!(seen, [true; 3]);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The streak must sit on one fixed pixel rail for its whole life: as it
    /// travels, any given column always lights the same row, and each frame
    /// is one unbroken run of rail steps.
    #[test]
    fn shooting_star_rail_is_stable() {
        let headings: [(f32, f32); 4] = [(27.0, 9.0), (36.0, 3.0), (-22.0, 13.0), (5.0, 30.0)];
        for &(sx, sy) in &headings {
            let mut ss = ShootingStarEvent::new(40.0, 10.0, 20.0, sx, sy);
            let x_major = sx.abs() >= sy.abs();
            // major-axis coordinate -> minor-axis coordinate seen so far
            let mut seen: std::collections::BTreeMap<i32, i32> = Default::default();
            let dt = 1.0 / 60.0;
            while ss.is_active() {
                let (tail, head) = ss.rail_span();
                assert!(tail <= head);
                let pixels: std::vec::Vec<(i32, i32)> = ss.rail_pixels().collect();
                assert_eq!(pixels.len() as i32, head - tail + 1);
                for (i, &(px, py)) in pixels.iter().enumerate() {
                    let (major, minor) = if x_major { (px, py) } else { (py, px) };
                    let prev = *seen.entry(major).or_insert(minor);
                    assert_eq!(prev, minor, "rail moved at heading ({sx}, {sy})");
                    if i > 0 {
                        let (qx, qy) = pixels[i - 1];
                        assert!((px - qx).abs() <= 1 && (py - qy).abs() <= 1, "gap in streak");
                    }
                }
                ss.update(dt);
            }
        }
    }

    /// Between any two weathers, clouds only come and go out of sight of
    /// every camera position, rain and snow build up drop by drop, and the
    /// sky ends up as the new weather has it.
    #[test]
    fn weather_changes_without_a_jump() {
        use Weather::*;
        const WORLD: i32 = 384;
        let all = [Clear, Cloudy, Overcast, Windy, Rain, Storm, Snow];
        let same = |a: &Cloud, b: &Cloud| {
            core::ptr::eq(a.sprite, b.sprite) && a.y == b.y && a.base_speed == b.base_speed
        };
        let mut ctx = GameContext::new(crate::led::Led::new());
        for (n, (from, to)) in all.iter().flat_map(|a| all.iter().map(move |b| (*a, *b))).enumerate() {
            let mut sky = SkyRenderer::new(WORLD);
            sky.reseed(n as u32 * 7919 + 1);
            ctx.weather = from;
            sky.update(&ctx, 0.0);
            ctx.weather = to;
            for frame in 0..200 * 12 {
                let at = std::format!("{from:?} to {to:?}, frame {frame}");
                let clouds = sky.clouds.clone();
                let falling = sky.precip.counts();
                sky.update(&ctx, 1.0 / 12.0);

                for old in &clouds {
                    match sky.clouds.iter().find(|c| same(c, old)) {
                        Some(c) => assert!((0.0..1.0).contains(&(c.x - old.x)), "{at}: a cloud jumped"),
                        None => assert!(old.x > old.end_x(WORLD) - 1.0, "{at}: a cloud vanished"),
                    }
                }
                for new in sky.clouds.iter().filter(|c| !clouds.iter().any(|old| same(c, old))) {
                    assert!(new.x <= Cloud::start_x(new.sprite), "{at}: a cloud popped up");
                }
                for (was, now) in falling.iter().zip(sky.precip.counts()) {
                    assert!(now <= was + 1 && now + 4 >= *was, "{at}: {was} to {now} falling");
                }
            }
            let (min, max, _) = weather_cloud_config(to);
            assert!((min as usize..=max as usize).contains(&sky.clouds.len()), "{from:?} to {to:?}");
            assert!(sky.front.is_none() && sky.gust < 0.01, "{from:?} to {to:?}");
            let mut settled = Precip::new();
            settled.fill(Falling::of(to, 0.0), &mut 1);
            assert_eq!(sky.precip.counts(), settled.counts(), "{from:?} to {to:?}");
        }
    }

    /// A bolt starts at the top of the visible screen, only ever moves down,
    /// lands between the minimum bottom and the ground, and grows in
    /// monotonically until fully shown on its connect frame.
    #[test]
    fn lightning_strike_shape_and_reveal() {
        for seed in 1..500u32 {
            let mut rng = seed.wrapping_mul(2_654_435_761) | 1;
            let bg_offset = (seed as i32 * 7) % 80;
            let mut strike = LightningStrike::generate(&mut rng, bg_offset);
            let nodes = strike.nodes.clone();
            assert!(nodes.len() >= 2 && nodes.len() <= STRIKE_MAX_NODES);
            assert_eq!(nodes[0].1, 0);
            let sx = nodes[0].0 as i32 - bg_offset;
            assert!((0..DISPLAY_W).contains(&sx), "start off screen: {sx}");
            for w in nodes.windows(2) {
                assert!(w[1].1 > w[0].1, "bolt went back up");
            }
            let bottom = nodes[nodes.len() - 1].1 as i32;
            assert!((LIGHTNING_BOTTOM_MIN_Y..=LIGHTNING_GROUND_Y).contains(&bottom));

            assert!((2..=3).contains(&strike.draw_steps));
            assert!((1..=2).contains(&strike.hold_steps));
            let mut shown = 0;
            while !strike.finished() {
                let now = strike.revealed_nodes().len();
                assert!(now >= 2 && now >= shown);
                if strike.step >= strike.connect_step() {
                    assert_eq!(now, nodes.len());
                } else {
                    assert!(now < nodes.len(), "bolt complete before connecting");
                }
                shown = now;
                strike.step += 1;
            }
        }
    }
}
