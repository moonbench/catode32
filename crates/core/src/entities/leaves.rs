//! Fall leaves blowing across the backyard on windy days early in fall
//! (see [`crate::holidays::Holiday::FallLeaves`]). They come in gusts from
//! the side the clouds blow from, flutter down to the grass on one of the
//! yard's layers, then tumble and roll along it until they blow out of
//! sight. The further back a layer, the slower its leaves.

use embedded_graphics::prelude::Point;
use heapless::Vec;
#[cfg(not(feature = "desktop"))]
use micromath::F32Ext;

use crate::{
    assets::holiday::LEAF,
    rand::xorshift32,
    render::{Renderer, SpriteOpts},
};

/// Most leaves in the air or on the ground at once.
const MAX_LEAVES: usize = 12;
/// Seconds from one gust to the next.
const GUST_GAP_MIN_MS: u32 = 3000;
const GUST_GAP_MAX_MS: u32 = 9000;
/// Leaves in a gust, and how spread out they arrive.
const GUST_MIN: u32 = 2;
const GUST_MAX: u32 = 5;
const GUST_SPREAD_MS: u32 = 1200;
/// Sideways speed of a leaf in the air on the nearest layer, px/s.
const FLY_SPEED_MIN: f32 = 26.0;
const FLY_SPEED_MAX: f32 = 44.0;
/// How fast a leaf sinks, px/s, and how much it flutters about that.
const SINK_MIN: f32 = 5.0;
const SINK_MAX: f32 = 11.0;
const FLUTTER_PX: f32 = 2.5;
/// Rolling along the ground, a leaf slows toward this speed.
const ROLL_SPEED: f32 = 14.0;
/// Seconds per quarter turn in the air; on the ground it turns with how
/// fast it rolls.
const TURN_SECS: f32 = 0.14;
/// Each layer's speed, back to front (the far grass moves slowest).
const LAYER_SPEED: [f32; 3] = [0.45, 0.7, 1.0];

#[derive(Clone, Copy)]
struct Leaf {
    /// 0 back, 1 middle, 2 front: the outside scene's layers.
    layer: u8,
    /// x in its layer's world coordinates.
    x: f32,
    y: f32,
    vx: f32,
    sink: f32,
    /// Flutter clock.
    phase: f32,
    /// Quarter turns so far (fractional).
    turn: f32,
    landed: bool,
}

pub struct Leaves {
    leaves: Vec<Leaf, MAX_LEAVES>,
    /// Seconds to the next gust.
    gust_in: f32,
    /// Leaves still to come in this gust, and seconds to the next.
    pending: u8,
    next_in: f32,
}

impl Leaves {
    pub fn new() -> Self {
        Self { leaves: Vec::new(), gust_in: 0.5, pending: 0, next_in: 0.0 }
    }

    pub fn clear(&mut self) {
        self.leaves.clear();
        self.pending = 0;
        self.gust_in = 0.5;
    }

    /// Advance the leaves. While `blowing`, gusts bring new ones in at the
    /// left edge of the screen; either way the ones about keep going until
    /// out of sight. `offsets` is each layer's camera offset (back to
    /// front) and `ground_y` the grass row each lands on.
    pub fn update(&mut self, dt: f32, blowing: bool, offsets: [i32; 3], ground_y: [i32; 3], rng: &mut u32) {
        if blowing {
            self.gust_in -= dt;
            if self.gust_in <= 0.0 {
                let gap = GUST_GAP_MIN_MS + xorshift32(rng) % (GUST_GAP_MAX_MS - GUST_GAP_MIN_MS + 1);
                self.gust_in = gap as f32 / 1000.0;
                self.pending = (GUST_MIN + xorshift32(rng) % (GUST_MAX - GUST_MIN + 1)) as u8;
                self.next_in = 0.0;
            }
        } else {
            self.pending = 0;
        }
        if self.pending > 0 {
            self.next_in -= dt;
            if self.next_in <= 0.0 {
                self.pending -= 1;
                self.next_in = (xorshift32(rng) % GUST_SPREAD_MS) as f32 / 1000.0 / 2.0;
                self.spawn(offsets, rng);
            }
        }

        let h = LEAF.height as f32;
        for leaf in self.leaves.iter_mut() {
            let speed = LAYER_SPEED[leaf.layer as usize];
            leaf.phase += dt;
            if leaf.landed {
                // Rolling: ease toward a steady tumble.
                leaf.vx += (ROLL_SPEED * speed - leaf.vx) * (dt * 1.5).min(1.0);
                leaf.turn += dt * leaf.vx / 4.0;
            } else {
                let floor = ground_y[leaf.layer as usize] as f32 - h + 1.0;
                leaf.y += leaf.sink * dt + (leaf.phase * 5.0).sin() * FLUTTER_PX * dt * 3.0;
                leaf.turn += dt / TURN_SECS;
                if leaf.y >= floor {
                    leaf.y = floor;
                    leaf.landed = true;
                }
            }
            leaf.x += leaf.vx * dt;
        }
        self.leaves
            .retain(|l| (l.x as i32) < offsets[l.layer as usize] + 128 + LEAF.width as i32);
    }

    fn spawn(&mut self, offsets: [i32; 3], rng: &mut u32) {
        // Mostly on the nearer layers, where there's room to see them.
        let layer = match xorshift32(rng) % 100 {
            0..=24 => 0,
            25..=59 => 1,
            _ => 2,
        };
        let speed = LAYER_SPEED[layer as usize];
        let r = |rng: &mut u32, lo: f32, hi: f32| lo + (xorshift32(rng) % 1001) as f32 / 1000.0 * (hi - lo);
        let leaf = Leaf {
            layer,
            x: (offsets[layer as usize] - LEAF.width as i32) as f32,
            y: r(rng, 8.0, 34.0),
            vx: r(rng, FLY_SPEED_MIN, FLY_SPEED_MAX) * speed,
            sink: r(rng, SINK_MIN, SINK_MAX) * speed,
            phase: r(rng, 0.0, 6.0),
            turn: r(rng, 0.0, 4.0),
            landed: false,
        };
        let _ = self.leaves.push(leaf);
    }

    /// Draw the leaves on layer `layer` (0 back, 1 middle, 2 front),
    /// scrolled by `offset`.
    pub fn draw(&self, renderer: &mut Renderer, layer: u8, offset: i32) {
        let frames = LEAF.frames.len().max(1);
        for leaf in self.leaves.iter().filter(|l| l.layer == layer) {
            let pos = Point::new(leaf.x as i32 - offset, leaf.y as i32);
            let frame = leaf.turn as usize % frames;
            renderer.draw_sprite(&LEAF, pos, SpriteOpts { frame, ..Default::default() });
        }
    }
}

impl Default for Leaves {
    fn default() -> Self {
        Self::new()
    }
}
