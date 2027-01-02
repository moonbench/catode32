//! The splash a drop of water makes as it lands: two droplets that jump
//! apart, up and back down. Drips off a wet cat make them, and so does rain
//! hitting the ground.

use embedded_graphics::prelude::Point;
use heapless::Vec;

use crate::{
    board::DISPLAY_W,
    environment::{Environment, Layer},
    rand::{rand_range_f32, rand_range_u32, xorshift32},
    render::Renderer,
};

/// How far out the droplets are, and how far up, a step at a time.
const STEPS: [(i32, i32); 3] = [(1, 0), (2, 1), (3, 0)];
/// The same far off, where a splash looks smaller.
const FAR_STEPS: [(i32, i32); 3] = [(0, 0), (1, 1), (2, 0)];
/// How long a drip's splash lasts, and rain's on the ground. Just under three
/// frames and six at 12 a second, so each step shows for one and for two.
pub const DRIP_SECS: f32 = 0.24;
const RAIN_SECS: f32 = 0.48;

/// Draw the splash of a drop that landed at screen `x` on row `y`, `progress`
/// (0 to 1) of the way through.
pub fn draw(renderer: &mut Renderer, x: i32, y: i32, progress: f32, far: bool) {
    let steps = if far { &FAR_STEPS } else { &STEPS };
    if let Some(&(out, up)) = steps.get((progress * STEPS.len() as f32) as usize) {
        renderer.draw_pixel(Point::new(x - out, y - up), true);
        renderer.draw_pixel(Point::new(x + out, y - up), true);
    }
}

const MAX_HITS: usize = 16;
/// Splashes a second on each layer's stretch of ground in view: rain, then a
/// storm.
const RAIN_RATE: f32 = 2.5;
const STORM_RATE: f32 = 6.0;

#[derive(Clone, Copy)]
struct Hit {
    /// In the layer's world.
    x: i32,
    layer: Layer,
    age: f32,
}

/// Rain splashing on the ground.
pub struct RainSplashes {
    hits: Vec<Hit, MAX_HITS>,
    /// How much of the next splash has built up; it lands at `next_at`.
    due: f32,
    next_at: f32,
    rng: u32,
}

impl RainSplashes {
    pub const fn new() -> Self {
        // A seed of its own, so a seeded run (the balance sim) plays out the
        // same whether or not anyone is watching the rain.
        Self { hits: Vec::new(), due: 0.0, next_at: 1.0, rng: 0x5EED_5A1A }
    }

    /// Run `dt` seconds on, with rain of this `heaviness` (0 is dry, 1 is
    /// rain and 2 a storm) landing on `layers` where they're in view.
    pub fn update(&mut self, dt: f32, heaviness: f32, layers: &[Layer], env: &Environment) {
        for h in &mut self.hits {
            h.age += dt;
        }
        self.hits.retain(|h| h.age < RAIN_SECS);

        let storm = (heaviness - 1.0).clamp(0.0, 1.0);
        let rate = heaviness.min(1.0) * RAIN_RATE + storm * (STORM_RATE - RAIN_RATE);
        self.due += rate * layers.len() as f32 * dt;
        while self.due >= self.next_at {
            self.due -= self.next_at;
            self.next_at = rand_range_f32(&mut self.rng, 0.4, 1.6);
            let layer = layers[xorshift32(&mut self.rng) as usize % layers.len()];
            let x = env.camera_offset(layer) + rand_range_u32(&mut self.rng, 0, DISPLAY_W as u32 - 1) as i32;
            let _ = self.hits.push(Hit { x, layer, age: 0.0 });
        }
    }

    /// Draw `layer`'s, on its ground row `y`.
    pub fn draw(&self, renderer: &mut Renderer, layer: Layer, y: i32, env: &Environment) {
        let offset = env.camera_offset(layer);
        let far = matches!(layer, Layer::Background);
        for h in self.hits.iter().filter(|h| h.layer as u8 == layer as u8) {
            draw(renderer, h.x - offset, y, h.age / RAIN_SECS, far);
        }
    }
}

impl Default for RainSplashes {
    fn default() -> Self {
        Self::new()
    }
}
