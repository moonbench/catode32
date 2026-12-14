//! Snow lying on the backyard's ground (see `ctx.snow_depth`), solid
//! white. A light fall lies in separate drifts that grow and spread as it
//! deepens, nearer layers joining up into a blanket, buried grass and all
//! (the far-off back stays drifts). On the front layer, where the cat
//! walks, its paws press prints into thin snow and plow a trench through
//! deep snow. The tracks last until the cat leaves the yard, filling back in
//! while it's still snowing.

use embedded_graphics::prelude::Point;
use heapless::Vec;

use crate::{character::pose_layout, entities::character::Character, render::Renderer};

/// Front-layer columns tracked: the backyard's world width.
pub const FG_COLS: usize = 384;
/// Per layer (back, middle, front): the tallest drift, px...
const DRIFT_PX: [f32; 3] = [3.5, 4.0, 5.0];
/// ...one drift per this many columns, spreading at full depth to about
/// this much of that either side...
const DRIFT_EVERY: [i32; 3] = [13, 15, 17];
const DRIFT_REACH: [f32; 3] = [0.5, 0.9, 0.9];
/// ...and the even blanket beneath them once the snow's deep enough
/// (from `BLANKET_FROM` of full depth up), px. The far-off back is only
/// ever drifts.
const BLANKET_PX: [f32; 3] = [0.0, 2.0, 4.0];
const BLANKET_FROM: [f32; 3] = [0.55, 0.35, 0.1];
/// Snow this deep or more gets plowed rather than printed.
const DEEP_PX: u8 = 3;
/// Paw prints every this many pixels walked.
const STRIDE_PX: i32 = 5;
/// While it snows, tracks fill in a pixel every this many seconds.
const REFILL_SECS: f32 = 20.0;
/// Most paws found on the cat's bottom row.
const MAX_PAWS: usize = 8;

fn hash(x: i32, salt: u32) -> u32 {
    let mut h = (x as u32) ^ salt.wrapping_mul(0x9E37_79B9);
    h ^= h >> 16;
    h = h.wrapping_mul(0x7feb_352d);
    h ^= h >> 15;
    h = h.wrapping_mul(0x846c_a68b);
    h ^= h >> 16;
    h
}

/// A hashed fraction, 0 to 1.
fn frac(cell: i32, salt: u32) -> f32 {
    (hash(cell, salt) % 1024) as f32 / 1023.0
}

/// How high the drift of `layer`'s stretch `cell` heaps at world column
/// `x` for `depth`: a rounded mound, each its own size and a little off
/// its stretch's middle, growing taller and wider as the snow deepens.
fn drift(layer: usize, cell: i32, x: i32, depth: f32) -> f32 {
    let w = DRIFT_EVERY[layer];
    let salt = layer as u32 * 4 + 1;
    let size = 0.35 + 0.65 * frac(cell, salt);
    let mid = cell * w + w / 4 + (frac(cell, salt + 1) * (w / 2) as f32) as i32;
    let grow = 0.15 + (DRIFT_REACH[layer] - 0.15) * depth;
    let reach = w as f32 * grow * (0.6 + 0.6 * frac(cell, salt + 2));
    let u = (x - mid) as f32 / reach;
    if u.abs() >= 1.0 {
        return 0.0;
    }
    let u2 = u * u;
    DRIFT_PX[layer] * size * (0.3 + 0.7 * depth) * (1.0 - u2 * u2)
}

/// Untouched snow height at world column `x` of `layer` for `depth` (0 to
/// 1): the drifts, over a blanket once it's deep.
fn base_height(layer: usize, x: i32, depth: f32) -> u8 {
    if depth <= 0.0 {
        return 0;
    }
    let depth = depth.min(1.0);
    let from = BLANKET_FROM[layer];
    let blanket = BLANKET_PX[layer] * ((depth - from) / (1.0 - from)).max(0.0);
    let cell = x.div_euclid(DRIFT_EVERY[layer]);
    let drifts = (cell - 1..=cell + 1).map(|c| drift(layer, c, x, depth)).fold(0.0, f32::max);
    (blanket.max(drifts) + 0.5) as u8
}

pub struct Snow {
    /// How far the cat has trodden each front-layer column down, px.
    trod: [u8; FG_COLS],
    refill_in: f32,
    /// The cat's x last update, to tell when it moves.
    last_x: Option<i32>,
    /// Where the last paw prints went.
    last_print_x: i32,
}

impl Snow {
    pub fn new() -> Self {
        Self { trod: [0; FG_COLS], refill_in: REFILL_SECS, last_x: None, last_print_x: i32::MIN / 2 }
    }

    /// Fresh, smooth snow (on entering the yard).
    pub fn clear(&mut self) {
        self.trod.fill(0);
        self.refill_in = REFILL_SECS;
        self.last_x = None;
        self.last_print_x = i32::MIN / 2;
    }

    fn front_height(&self, x: i32, depth: f32) -> u8 {
        let trod = usize::try_from(x).ok().and_then(|i| self.trod.get(i)).copied().unwrap_or(0);
        base_height(2, x, depth).saturating_sub(trod)
    }

    fn height(&self, layer: usize, x: i32, depth: f32) -> u8 {
        if layer == 2 {
            self.front_height(x, depth)
        } else {
            base_height(layer, x, depth)
        }
    }

    /// Tread the front layer's snow (`depth` deep) where the cat's paws
    /// are, if it's walking along the ground at row `ground_y`. While
    /// `snowing`, the tracks slowly fill back in.
    pub fn update(&mut self, dt: f32, depth: f32, snowing: bool, cat: &Character, ground_y: i32) {
        let x = cat.pos.x;
        let moved = self.last_x.is_some_and(|last| last != x);
        self.last_x = Some(x);
        if depth <= 0.0 {
            self.trod.fill(0);
            return;
        }
        if snowing {
            self.refill_in -= dt;
            if self.refill_in <= 0.0 {
                self.refill_in = REFILL_SECS;
                for t in self.trod.iter_mut() {
                    *t = t.saturating_sub(1);
                }
            }
        }
        // Standing still, up on something, or mid-leap.
        let Some((_, paws)) = paws(cat).filter(|(feet_y, _)| moved && *feet_y >= ground_y - 1) else {
            return;
        };
        let (Some(&lo), Some(&hi)) = (paws.iter().min(), paws.iter().max()) else {
            return;
        };
        // Deep snow: wade through, leaving a trench half as deep between
        // the paws. Treading is by how deep the snow lay untouched, so the
        // paws swinging back and forth don't dig it any deeper.
        for col in lo..=hi {
            let h = base_height(2, col, depth);
            if h >= DEEP_PX {
                self.tread_to(col, h, h / 2);
            }
        }
        // Thin snow: a print under each paw every stride.
        if (x - self.last_print_x).abs() >= STRIDE_PX {
            self.last_print_x = x;
            for &col in &paws {
                let h = base_height(2, col, depth);
                if h > 0 && h < DEEP_PX {
                    self.tread_to(col, h, h - 1);
                }
            }
        }
    }

    /// Tread front-layer column `x`, `base` px deep untouched, down to
    /// `h` px (if it isn't already lower).
    fn tread_to(&mut self, x: i32, base: u8, h: u8) {
        if let Some(t) = usize::try_from(x).ok().and_then(|i| self.trod.get_mut(i)) {
            *t = (*t).max(base.saturating_sub(h));
        }
    }

    /// Draw `layer`'s snow (0 back, 1 middle, 2 front) `depth` deep on its
    /// ground row `ground_y`, scrolled by `offset`. Whatever's in the snow
    /// (grass, the cat's paws) is hidden under it.
    pub fn draw(&self, renderer: &mut Renderer, layer: usize, ground_y: i32, offset: i32, depth: f32) {
        if depth <= 0.0 {
            return;
        }
        for sx in 0..128 {
            let h = self.height(layer, sx + offset, depth) as i32;
            for y in ground_y + 1 - h..=ground_y {
                renderer.draw_pixel(Point::new(sx, y), true);
            }
        }
    }
}

impl Default for Snow {
    fn default() -> Self {
        Self::new()
    }
}

/// The cat's feet: the lowest row of its body as drawn now, and the world
/// x of each paw (each run of lit pixels) on it.
fn paws(cat: &Character) -> Option<(i32, Vec<i32, MAX_PAWS>)> {
    let pose = cat.pose_id.data();
    let sprite = &pose.body.sprite;
    let frame = sprite.frames.get(cat.anim.body_frame(pose))?;
    let w = sprite.width as usize;
    let stride = w.div_ceil(8);
    let lit = |row: usize, col: usize| frame.get(row * stride + col / 8).is_some_and(|b| b & (0x80 >> (col % 8)) != 0);
    let row = (0..sprite.height as usize).rev().find(|&r| (0..w).any(|c| lit(r, c)))?;
    let layout = pose_layout(pose, Point::new(cat.pos.x, cat.pos.y + cat.draw_y_offset), cat.mirror_h);
    let (bx, by) = (layout.body.0 as i32, layout.body.1 as i32);
    let mut out = Vec::new();
    let mut prev = false;
    for c in 0..w {
        let on = lit(row, c);
        if on && !prev {
            let col = if cat.mirror_h { w - 1 - c } else { c };
            let _ = out.push(bx + col as i32);
        }
        prev = on;
    }
    Some((by + row as i32, out))
}
