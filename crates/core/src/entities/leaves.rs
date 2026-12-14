//! Fall leaves blowing across the backyard on windy days early in fall
//! (see [`crate::holidays::Holiday::FallLeaves`]). They come in gusts from
//! the side the clouds blow from and drift down to the grass on one of the
//! yard's layers, rocking to and fro as they fall and now and then
//! flipping right over. On the ground the wind pushes them along in fits
//! and starts, tipping them about and sometimes flipping one over, until
//! they blow out of sight. The further back a layer, the slower its leaves.
//!
//! A cat diving into a leaf pile sends a burst of them up into the air
//! ([`Leaves::burst`]). Those come down like the rest and, with no wind to
//! carry them off, lie where they land until the pile is heaped up again.

use embedded_graphics::prelude::Point;
use heapless::Vec;
#[cfg(not(feature = "desktop"))]
use micromath::F32Ext;

use crate::{
    assets::holiday::{leaf_frame, LEAF, LEAF_TURN},
    rand::xorshift32,
    render::{Renderer, SpriteOpts},
};

/// Most leaves in the air or on the ground at once.
const MAX_LEAVES: usize = 20;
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
/// How fast a leaf sinks, px/s, on average: it drops fastest mid-swing
/// and hangs at the ends.
const SINK_MIN: f32 = 5.0;
const SINK_MAX: f32 = 11.0;
/// Blown along the ground, a leaf's speed goes up and down about this.
const SKID_SPEED: f32 = 14.0;
/// Rocking: radians/s of the swing (for the slowest and quickest leaf)
/// and how far it tips each way, in turn steps (about 25 degrees each),
/// falling and blown along the ground.
const ROCK_RATE_MIN: f32 = 3.0;
const ROCK_RATE_MAX: f32 = 5.0;
const ROCK_AIR_MIN: f32 = 1.6;
const ROCK_AIR_MAX: f32 = 2.8;
const ROCK_GROUND: f32 = 1.2;
/// Seconds between flips, falling and blown along the ground, and how
/// quickly one goes over (steps/s).
const FLIP_AIR_MIN: f32 = 1.5;
const FLIP_AIR_MAX: f32 = 5.0;
const FLIP_GROUND_MIN: f32 = 1.0;
const FLIP_GROUND_MAX: f32 = 4.0;
const FLIP_RATE: f32 = 20.0;
/// How high a leaf hops as the wind flips it over on the ground, px.
const HOP_PX: f32 = 3.0;
/// A leaf kicked out of a pile tumbles over and over, steps/s.
const TUMBLE_RATE: f32 = 16.0;
/// How quickly a leaf on the ground falls over flat.
const SETTLE_TURN: f32 = 10.0;
/// The sprite row a lying leaf rests on.
const REST_ROW: i32 = 2;
/// Each layer's speed, back to front (the far grass moves slowest).
const LAYER_SPEED: [f32; 3] = [0.45, 0.7, 1.0];
/// With no wind, a leaf on the ground slows to a stop this quickly.
const SETTLE: f32 = 3.0;
/// Leaves kicked out of a pile: how hard up (px/s), how far out along the
/// way the cat was going, and how much either way besides.
const POP_UP_MIN: f32 = 38.0;
const POP_UP_MAX: f32 = 70.0;
const POP_OUT_MIN: f32 = 6.0;
const POP_OUT_MAX: f32 = 34.0;
const POP_SPREAD: f32 = 16.0;
/// Pull on a kicked-up leaf, px/s/s, until it starts to flutter down.
const GRAVITY: f32 = 130.0;

#[derive(Clone, Copy)]
struct Leaf {
    /// 0 back, 1 middle, 2 front: the outside scene's layers.
    layer: u8,
    /// x in its layer's world coordinates.
    x: f32,
    y: f32,
    vx: f32,
    sink: f32,
    /// 0 to 1, how quick and wide this leaf's rocking is.
    wobble: f32,
    /// Rocking swing, radians, and how far it tips, steps.
    rock: f32,
    tip: f32,
    /// Turn steps from flipping and tumbling, modulo a half turn.
    spin: f32,
    /// Steps left of a flip under way, and which way it's going.
    flip: f32,
    flip_dir: f32,
    /// Seconds to the next flip.
    flip_in: f32,
    landed: bool,
    /// Kicked up out of a pile: flying, px/s (negative is up), until it
    /// slows enough to flutter down like any other leaf.
    pop: Option<f32>,
}

impl Leaf {
    /// A leaf with its own rocking and turn, lying still at the origin.
    fn new(rng: &mut u32) -> Self {
        let r = |rng: &mut u32, lo: f32, hi: f32| lo + (xorshift32(rng) % 1001) as f32 / 1000.0 * (hi - lo);
        Self {
            layer: 2,
            x: 0.0,
            y: 0.0,
            vx: 0.0,
            sink: 0.0,
            wobble: r(rng, 0.0, 1.0),
            rock: r(rng, 0.0, 6.3),
            tip: 0.0,
            // Lying flat one way or the other.
            spin: if xorshift32(rng) % 2 == 0 { 0.0 } else { (LEAF_TURN - 1) as f32 },
            flip: 0.0,
            flip_dir: 1.0,
            flip_in: r(rng, FLIP_AIR_MIN, FLIP_AIR_MAX),
            landed: false,
            pop: None,
        }
    }

    /// Turn step (0 to `LEAF_TURN - 1`) and how far it's hopped up (px).
    /// Rocking swings it to either side of lying flat, which is halfway
    /// between steps 0 and 6; lying still, it rests on one of them.
    fn pose(&self) -> (usize, f32) {
        let angle = self.spin + self.tip * self.rock.sin() - 0.5 * self.tip.min(1.0);
        let step = (angle.round() as i32).rem_euclid(LEAF_TURN as i32) as usize;
        let hop = if self.landed && self.flip > 0.0 {
            HOP_PX * (core::f32::consts::PI * self.flip / LEAF_TURN as f32).sin()
        } else {
            0.0
        };
        (step, hop)
    }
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

        let r = |rng: &mut u32, lo: f32, hi: f32| lo + (xorshift32(rng) % 1001) as f32 / 1000.0 * (hi - lo);
        for leaf in self.leaves.iter_mut() {
            let speed = LAYER_SPEED[leaf.layer as usize];
            let floor = (ground_y[leaf.layer as usize] - REST_ROW) as f32;
            let rate = ROCK_RATE_MIN + (ROCK_RATE_MAX - ROCK_RATE_MIN) * leaf.wobble;
            // How far it should be tipping, and when it next flips.
            let (tip, flips) = if leaf.landed && blowing {
                // Pushed along in fits and starts.
                let gust = 0.6 + 0.6 * (leaf.rock * 0.37).sin();
                leaf.vx += (SKID_SPEED * speed * gust - leaf.vx) * (dt * 1.5).min(1.0);
                (ROCK_GROUND, Some((FLIP_GROUND_MIN, FLIP_GROUND_MAX)))
            } else if leaf.landed {
                // Still air: it slows to a stop and settles flat.
                leaf.vx -= leaf.vx * (dt * SETTLE).min(1.0);
                (0.0, None)
            } else if let Some(vy) = leaf.pop.as_mut() {
                leaf.y += *vy * dt;
                *vy += GRAVITY * dt;
                leaf.vx -= leaf.vx * (dt * 0.8).min(1.0);
                leaf.spin += dt * TUMBLE_RATE * leaf.flip_dir;
                if leaf.y >= floor && *vy > 0.0 {
                    leaf.y = floor;
                    leaf.landed = true;
                    leaf.pop = None;
                } else if *vy >= leaf.sink {
                    leaf.pop = None;
                }
                (0.0, None)
            } else {
                // Falling: it sinks quickest as it swings through the
                // middle and hangs at either end.
                leaf.y += leaf.sink * (1.0 + 0.8 * (2.0 * leaf.rock).cos()) * dt;
                if leaf.y >= floor {
                    leaf.y = floor;
                    leaf.landed = true;
                }
                let wide = ROCK_AIR_MIN + (ROCK_AIR_MAX - ROCK_AIR_MIN) * leaf.wobble;
                (wide, Some((FLIP_AIR_MIN, FLIP_AIR_MAX)))
            };
            leaf.rock += dt * rate;
            leaf.tip += (tip - leaf.tip) * (dt * 2.0).min(1.0);
            if leaf.flip > 0.0 {
                let d = (dt * FLIP_RATE).min(leaf.flip);
                leaf.flip -= d;
                leaf.spin += d * leaf.flip_dir;
            } else if let Some((lo, hi)) = flips {
                leaf.flip_in -= dt;
                if leaf.flip_in <= 0.0 {
                    leaf.flip_in = r(rng, lo, hi);
                    leaf.flip = LEAF_TURN as f32;
                    leaf.flip_dir = if leaf.vx >= 0.0 { 1.0 } else { -1.0 };
                }
            }
            leaf.spin = leaf.spin.rem_euclid(LEAF_TURN as f32);
            if leaf.landed && leaf.flip <= 0.0 {
                // Fall over onto whichever side's nearer, flat.
                let rest = match leaf.spin {
                    s if s < 3.0 => 0.0,
                    s if s < 6.5 => (LEAF_TURN - 1) as f32,
                    _ => LEAF_TURN as f32,
                };
                leaf.spin += (rest - leaf.spin) * (dt * SETTLE_TURN).min(1.0);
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
            pop: None,
            ..Leaf::new(rng)
        };
        let _ = self.leaves.push(leaf);
    }

    /// Kick `n` leaves up out of a pile on the front layer, from around
    /// world x `x` at row `y`, flying out the way `dir` (+1 right, -1 left)
    /// the cat was going.
    pub fn burst(&mut self, x: i32, y: i32, dir: i8, n: usize, rng: &mut u32) {
        let r = |rng: &mut u32, lo: f32, hi: f32| lo + (xorshift32(rng) % 1001) as f32 / 1000.0 * (hi - lo);
        let dir = if dir < 0 { -1.0 } else { 1.0 };
        for _ in 0..n {
            // Make room by dropping the oldest leaf lying about.
            if self.leaves.is_full() {
                match self.leaves.iter().position(|l| l.landed) {
                    Some(i) => {
                        self.leaves.remove(i);
                    }
                    None => return,
                }
            }
            let leaf = Leaf {
                layer: 2,
                x: x as f32 + r(rng, -6.0, 6.0) - LEAF.width as f32 / 2.0,
                y: y as f32 + r(rng, 0.0, 3.0),
                vx: dir * r(rng, POP_OUT_MIN, POP_OUT_MAX) + r(rng, -POP_SPREAD, POP_SPREAD),
                sink: r(rng, SINK_MIN, SINK_MAX),
                pop: Some(-r(rng, POP_UP_MIN, POP_UP_MAX)),
                flip_dir: dir,
                ..Leaf::new(rng)
            };
            let _ = self.leaves.push(leaf);
        }
    }

    /// Sweep up the leaves lying still on the ground (the pile has heaped
    /// back up).
    pub fn sweep_settled(&mut self) {
        self.leaves.retain(|l| !(l.landed && l.vx.abs() < 1.0));
    }

    /// Draw the leaves on layer `layer` (0 back, 1 middle, 2 front),
    /// scrolled by `offset`.
    pub fn draw(&self, renderer: &mut Renderer, layer: u8, offset: i32) {
        for leaf in self.leaves.iter().filter(|l| l.layer == layer) {
            let (step, hop) = leaf.pose();
            let (frame, mirror_h) = leaf_frame(step);
            let pos = Point::new(leaf.x as i32 - offset, (leaf.y - hop) as i32);
            renderer.draw_sprite(&LEAF, pos, SpriteOpts { frame, mirror_h, ..Default::default() });
        }
    }
}

impl Default for Leaves {
    fn default() -> Self {
        Self::new()
    }
}
