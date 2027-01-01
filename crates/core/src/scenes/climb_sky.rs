//! The sky of the climbing games (Balancing Act and Cat Tree). Clouds drift
//! past first, then the odd bird, then stars come out, the moon rises and
//! shooting stars streak by. Plants grow along the ground below.
//!
//! Each game says at which heights these happen, in its own unit, with a
//! [`ClimbSkyCfg`]. Scenery scrolls at a fraction of the camera's speed so
//! it reads as far away.

use embedded_graphics::prelude::Point;
use heapless::Vec;

use crate::{
    assets::{
        minigame_character::SMALL_BIRD1,
        nature::{CLOUD1, CLOUD2, CLOUD3, MOON},
        plants::{FREESIA_GROWING, FREESIA_YOUNG, GRASS_GROWING, GRASS_MATURE, GRASS_YOUNG, ROSE_YOUNG, SUNFLOWER_YOUNG},
    },
    board::{DISPLAY_H, DISPLAY_W},
    rand::{rand_range_f32, xorshift32},
    render::{Renderer, Sprite, SpriteOpts},
    sky::{ShootingStarEvent, Star, Twinkle},
};

const MAX_CLOUDS: usize = 5;
const CLOUD_DRIFT_MAX: f32 = 5.0;
const MAX_STARS: usize = 48;
/// Only one bird at a time.
const MAX_BIRDS: usize = 1;
const BIRD_SPEED_MIN: f32 = 32.0;
const BIRD_SPEED_MAX: f32 = 48.0;
/// Screen band birds spawn in, below the score.
const BIRD_Y_MIN: f32 = 10.0;
const BIRD_Y_MAX: f32 = 34.0;
const BIRD_ANIM_FPS: f32 = 8.0;
const MOON_X: i32 = 100;
const MOON_PARK_Y: i32 = 9;
const MOON_FULL_FRAME: usize = 3;
/// Grass and flowers alternate along the ground.
const GRASS_SPRITES: [&Sprite; 3] = [&GRASS_YOUNG, &GRASS_GROWING, &GRASS_MATURE];
const FLOWER_SPRITES: [&Sprite; 4] = [&FREESIA_YOUNG, &FREESIA_GROWING, &ROSE_YOUNG, &SUNFLOWER_YOUNG];
/// Tallest plant, for skipping them once the ground scrolls away.
pub const PLANT_MAX_H: i32 = 17;
const MAX_PLANTS: usize = 10;
const PLANT_GAP_MIN: u32 = 3;
const PLANT_GAP_MAX: u32 = 14;

/// How often something passes by: a wait runs down and then it comes only
/// by chance, so a run may see none.
#[derive(Clone, Copy)]
pub struct Odds {
    pub wait_min: f32,
    pub wait_max: f32,
    pub chance: f32,
}

impl Odds {
    fn wait(&self, rng: &mut u32) -> f32 {
        rand_range_f32(rng, self.wait_min, self.wait_max)
    }

    /// Run `wait` down. True when it runs out and chance is kind; either
    /// way the next wait starts.
    fn due(&self, wait: &mut f32, rng: &mut u32, dt: f32) -> bool {
        *wait -= dt;
        if *wait > 0.0 {
            return false;
        }
        *wait = self.wait(rng);
        rand_range_f32(rng, 0.0, 1.0) < self.chance
    }
}

/// What happens at which height, in the game's own unit.
pub struct ClimbSkyCfg {
    /// How far the camera has risen at a height, in px.
    pub rise_at: fn(f32) -> f32,
    /// Share of the camera's speed clouds, birds and the moon scroll at.
    pub parallax: f32,
    /// Stars are further off still.
    pub star_parallax: f32,
    /// The band clouds are spread through, drifting into view from above.
    pub clouds: (f32, f32),
    /// Birds fly from here until the stars come out.
    pub birds_from: f32,
    pub bird_odds: Odds,
    /// Stars fade in between these heights.
    pub stars: (f32, f32),
    /// The moon drifts down into view around this height, then stays put.
    pub moon: f32,
    /// Shooting stars from each height up, lowest first.
    pub shooting_stars: [(f32, Odds); 2],
}

struct Cloud {
    sprite: &'static Sprite,
    x: f32,
    /// Screen y when the camera is on the ground; see `ClimbSky::sky_y`.
    y: f32,
    vx: f32,
}

struct Bird {
    x: f32,
    /// In sky space, like clouds.
    y: f32,
    speed: f32,
    anim: f32,
}

struct Plant {
    sprite: &'static Sprite,
    x: i16,
    mirror: bool,
}

pub struct ClimbSky {
    cfg: &'static ClimbSkyCfg,
    clouds: Vec<Cloud, MAX_CLOUDS>,
    plants: Vec<Plant, MAX_PLANTS>,
    birds: Vec<Bird, MAX_BIRDS>,
    bird_wait: f32,
    shooting_star: Option<ShootingStarEvent>,
    shooting_star_wait: f32,
    stars: [Star; MAX_STARS],
    twinkle: Twinkle,
}

impl ClimbSky {
    pub fn new(cfg: &'static ClimbSkyCfg) -> Self {
        Self {
            cfg,
            clouds: Vec::new(),
            plants: Vec::new(),
            birds: Vec::new(),
            bird_wait: cfg.bird_odds.wait_min,
            shooting_star: None,
            shooting_star_wait: cfg.shooting_stars[0].1.wait_min,
            stars: [Star::NONE; MAX_STARS],
            twinkle: Twinkle::new(),
        }
    }

    /// A fresh sky and ground for a new run. No plant stands in `clear`, a
    /// stretch of ground from left to right.
    pub fn reset(&mut self, rng: &mut u32, clear: Option<(i32, i32)>) {
        self.scatter_clouds(rng);
        for star in self.stars.iter_mut() {
            let x = (xorshift32(rng) % DISPLAY_W as u32) as i16;
            let y = (xorshift32(rng) % DISPLAY_H as u32) as i16;
            *star = Star::at(x, y, rng);
        }
        self.scatter_plants(rng, clear);
        self.birds.clear();
        self.bird_wait = self.cfg.bird_odds.wait(rng);
        self.shooting_star = None;
        self.shooting_star_wait = self.cfg.shooting_stars[0].1.wait(rng);
    }

    fn scatter_clouds(&mut self, rng: &mut u32) {
        self.clouds.clear();
        let (first, last) = self.cfg.clouds;
        let band = (last - first) / MAX_CLOUDS as f32;
        for i in 0..MAX_CLOUDS {
            let sprite: &'static Sprite = match xorshift32(rng) % 6 {
                0 => &CLOUD1,
                1 | 2 => &CLOUD2,
                _ => &CLOUD3,
            };
            // Just above the top of the screen at this height.
            let h = first + band * (i as f32 + rand_range_f32(rng, 0.0, 1.0));
            let y = -(sprite.height as f32) - (self.cfg.rise_at)(h) * self.cfg.parallax;
            let half = sprite.width as f32 / 2.0;
            let x = rand_range_f32(rng, -half, DISPLAY_W as f32 - half);
            let mut vx = rand_range_f32(rng, 1.0, CLOUD_DRIFT_MAX);
            if xorshift32(rng) % 2 == 0 {
                vx = -vx;
            }
            let _ = self.clouds.push(Cloud { sprite, x, y, vx });
        }
    }

    /// Plants spaced out along the ground, walking left to right and
    /// skipping `clear`.
    fn scatter_plants(&mut self, rng: &mut u32, clear: Option<(i32, i32)>) {
        self.plants.clear();
        let mut x = (xorshift32(rng) % PLANT_GAP_MAX) as i32;
        let mut flower = xorshift32(rng) % 2 == 0;
        while x < DISPLAY_W && !self.plants.is_full() {
            let pool: &[&'static Sprite] = if flower { &FLOWER_SPRITES } else { &GRASS_SPRITES };
            let sprite = pool[xorshift32(rng) as usize % pool.len()];
            let w = sprite.width as i32;
            if let Some((left, right)) = clear {
                if x + w > left && x < right {
                    x = right;
                    continue;
                }
            }
            if x + w > DISPLAY_W {
                break;
            }
            let mirror = xorshift32(rng) % 2 == 0;
            let _ = self.plants.push(Plant { sprite, x: x as i16, mirror });
            flower = !flower;
            x += w + (PLANT_GAP_MIN + xorshift32(rng) % (PLANT_GAP_MAX - PLANT_GAP_MIN + 1)) as i32;
        }
    }

    /// Birds and shooting stars, by chance, for a run at `height` with the
    /// camera `rise` px up.
    pub fn update_visitors(&mut self, rng: &mut u32, height: f32, rise: f32, dt: f32) {
        self.update_birds(rng, height, rise, dt);
        self.update_shooting_star(rng, height, dt);
    }

    fn update_birds(&mut self, rng: &mut u32, height: f32, rise: f32, dt: f32) {
        for b in self.birds.iter_mut() {
            b.x -= b.speed * dt;
            b.anim += BIRD_ANIM_FPS * dt;
        }
        self.birds.retain(|b| b.x > -(SMALL_BIRD1.width as f32));

        if !(self.cfg.birds_from..self.cfg.stars.0).contains(&height) || self.birds.is_full() {
            return;
        }
        if self.cfg.bird_odds.due(&mut self.bird_wait, rng, dt) {
            let screen_y = rand_range_f32(rng, BIRD_Y_MIN, BIRD_Y_MAX);
            let _ = self.birds.push(Bird {
                x: DISPLAY_W as f32,
                y: screen_y - rise * self.cfg.parallax,
                speed: rand_range_f32(rng, BIRD_SPEED_MIN, BIRD_SPEED_MAX),
                anim: 0.0,
            });
        }
    }

    fn update_shooting_star(&mut self, rng: &mut u32, height: f32, dt: f32) {
        if let Some(ss) = &mut self.shooting_star {
            ss.update(dt);
            if !ss.is_active() {
                self.shooting_star = None;
            }
            return;
        }
        let Some((_, odds)) = self.cfg.shooting_stars.iter().rev().find(|(from, _)| height >= *from) else {
            return;
        };
        if odds.due(&mut self.shooting_star_wait, rng, dt) {
            self.shooting_star = Some(ShootingStarEvent::random(rng));
        }
    }

    /// Clouds drift and stars twinkle, whatever the run is up to.
    pub fn update_ambient(&mut self, dt: f32) {
        for c in self.clouds.iter_mut() {
            let w = c.sprite.width as f32;
            c.x += c.vx * dt;
            if c.x > DISPLAY_W as f32 {
                c.x = -w;
            } else if c.x < -w {
                c.x = DISPLAY_W as f32;
            }
        }
        self.twinkle.update(dt);
    }

    /// Sky-space y to the screen's, with the camera `rise` px up.
    fn sky_y(&self, y: f32, rise: f32) -> i32 {
        (y + rise * self.cfg.parallax) as i32
    }

    pub fn draw(&self, r: &mut Renderer, rise: f32) {
        // Stars fade in by count as the camera climbs.
        let (from, full) = ((self.cfg.rise_at)(self.cfg.stars.0), (self.cfg.rise_at)(self.cfg.stars.1));
        let visible = (((rise - from) / (full - from)).clamp(0.0, 1.0) * MAX_STARS as f32) as usize;
        let drift = (rise * self.cfg.star_parallax) as i32;
        for star in &self.stars[..visible] {
            let y = (star.y as i32 + drift).rem_euclid(DISPLAY_H);
            star.draw(r, star.x as i32, y, self.twinkle.phase());
        }

        if let Some(ss) = &self.shooting_star {
            ss.draw(r);
        }

        let moon_below = (((self.cfg.rise_at)(self.cfg.moon) - rise) * self.cfg.parallax) as i32;
        let moon_y = (MOON_PARK_Y - moon_below).min(MOON_PARK_Y);
        if moon_y > -(MOON.height as i32) {
            let opts = SpriteOpts { frame: MOON_FULL_FRAME, ..SpriteOpts::default() };
            r.draw_sprite(&MOON, Point::new(MOON_X, moon_y), opts);
        }

        for c in &self.clouds {
            let y = self.sky_y(c.y, rise);
            if y < DISPLAY_H && y + c.sprite.height as i32 > 0 {
                r.draw_sprite(c.sprite, Point::new(c.x as i32, y), SpriteOpts::default());
            }
        }

        for b in &self.birds {
            let frame = b.anim as usize % SMALL_BIRD1.frames.len();
            let pos = Point::new(b.x as i32, self.sky_y(b.y, rise));
            r.draw_sprite(&SMALL_BIRD1, pos, SpriteOpts { frame, ..SpriteOpts::default() });
        }
    }

    /// The plants, standing on the ground line at screen y `ground`.
    pub fn draw_plants(&self, r: &mut Renderer, ground: i32) {
        if ground - PLANT_MAX_H >= DISPLAY_H {
            return;
        }
        for p in &self.plants {
            let pos = Point::new(p.x as i32, ground + 1 - p.sprite.height as i32);
            r.draw_sprite(p.sprite, pos, SpriteOpts { mirror_h: p.mirror, ..SpriteOpts::default() });
        }
    }
}
