//! The backyard's leaf pile through the fall-leaves days (see
//! [`crate::holidays::Holiday::FallLeaves`]). The holiday decorations find
//! it a spot each year; it heaps up bigger as the days go by. When the cat
//! dives in (see [`crate::behaviors::leaf_dive`]) it's scattered flat,
//! and a few minutes later it's heaped back up.

use embedded_graphics::prelude::Point;

use crate::{
    assets::holiday::{LEAF_PILE_LOOK, LEAF_PILE_SCATTERED, LEAF_PILE_SIZES},
    context::LeafPileSpot,
    render::{Renderer, Sprite, SpriteOpts},
};

/// Real seconds from scattered to heaped up again.
const REGROW_SECS: f32 = 180.0;

/// The leftmost and rightmost columns and the top row `sprite` covers:
/// (left, right, top).
fn extent(sprite: &Sprite) -> Option<(i32, i32, i32)> {
    let bits = sprite.fill_frames.unwrap_or(sprite.frames).first()?;
    let (w, h) = (sprite.width as usize, sprite.height as usize);
    let stride = w.div_ceil(8);
    let lit = |r: usize, c: usize| bits.get(r * stride + c / 8).is_some_and(|b| b & (0x80 >> (c % 8)) != 0);
    let lo = (0..w).find(|&c| (0..h).any(|r| lit(r, c)))?;
    let hi = (0..w).rev().find(|&c| (0..h).any(|r| lit(r, c)))?;
    let top = (0..h).find(|&r| (0..w).any(|c| lit(r, c)))?;
    Some((lo as i32, hi as i32, top as i32))
}

pub struct LeafPile {
    /// Left edge of the room kept for it (foreground world x) and the row
    /// it stands on.
    spot: Option<(i32, i32)>,
    /// Which size frame it's heaped up to.
    size: usize,
    /// Seconds until a scattered pile is heaped up again.
    scattered: Option<f32>,
}

impl LeafPile {
    pub fn new() -> Self {
        Self { spot: None, size: 0, scattered: None }
    }

    /// Heaped up (on entering the yard).
    pub fn reset(&mut self) {
        self.scattered = None;
    }

    /// Where it stands this year (none when it's not out) and how big it's
    /// grown, 0 (small) up to the largest.
    pub fn set(&mut self, spot: Option<(i32, i32)>, size: usize) {
        self.spot = spot;
        self.size = size.min(LEAF_PILE_SIZES.len() - 1);
    }

    fn heaped(&self) -> &'static Sprite {
        LEAF_PILE_SIZES[self.size]
    }

    fn sprite(&self) -> &'static Sprite {
        if self.scattered.is_some() {
            &LEAF_PILE_SCATTERED
        } else {
            self.heaped()
        }
    }

    /// Where `sprite`'s top-left goes: centred in the room kept for the
    /// pile, standing on its row.
    fn origin(&self, sprite: &Sprite) -> Option<(i32, i32)> {
        let (x, y_snap) = self.spot?;
        let room = LEAF_PILE_LOOK.body.width as i32;
        Some((x + (room - sprite.width as i32) / 2, y_snap - sprite.height as i32))
    }

    /// Where it is for the cat: the world-x span it covers now.
    pub fn spot(&self) -> Option<LeafPileSpot> {
        let sprite = self.sprite();
        let (x, _) = self.origin(sprite)?;
        let (lo, hi, _) = extent(sprite)?;
        Some(LeafPileSpot { left: x + lo, right: x + hi, ready: self.scattered.is_none() })
    }

    /// Scatter it. Returns where the leaves fly from (world x of its
    /// middle and its top row), if it was heaped up.
    pub fn scatter(&mut self) -> Option<(i32, i32)> {
        if self.scattered.is_some() {
            return None;
        }
        let sprite = self.heaped();
        let (x, y) = self.origin(sprite)?;
        let (lo, hi, top) = extent(sprite)?;
        self.scattered = Some(REGROW_SECS);
        Some((x + (lo + hi) / 2, y + top))
    }

    /// Time passing. True when a scattered pile has just heaped back up.
    pub fn update(&mut self, dt: f32) -> bool {
        let Some(t) = self.scattered.as_mut() else {
            return false;
        };
        *t -= dt;
        if *t <= 0.0 {
            self.scattered = None;
            return true;
        }
        false
    }

    /// Bigger piles kick more leaves up.
    pub fn burst_size(&self) -> usize {
        6 + 2 * self.size
    }

    pub fn draw(&self, renderer: &mut Renderer, offset: i32) {
        let sprite = self.sprite();
        let Some((x, y)) = self.origin(sprite) else {
            return;
        };
        let sx = x - offset;
        if sx + sprite.width as i32 <= 0 || sx >= 128 {
            return;
        }
        renderer.draw_sprite(sprite, Point::new(sx, y), SpriteOpts::default());
    }
}

impl Default for LeafPile {
    fn default() -> Self {
        Self::new()
    }
}
