//! The power gauge of Mini Golf, Treat Toss and Scratch: a level swinging
//! smoothly up and down until the player stops it.

use core::f32::consts::PI;

use embedded_graphics::prelude::{Point, Size};
#[cfg(not(feature = "desktop"))]
use micromath::F32Ext;

use crate::{board::DISPLAY_H, render::Renderer};

/// Seconds to swing up and back down.
const PERIOD: f32 = 1.4;

/// How far the swing's phase moves on in `dt`.
pub fn swing_step(dt: f32) -> f32 {
    dt * 2.0 * PI / PERIOD
}

/// The swing's phase `dt` later.
pub fn swing(phase: f32, dt: f32) -> f32 {
    (phase + swing_step(dt)) % (2.0 * PI)
}

/// The reading at `phase`, 0..1.
pub fn level(phase: f32) -> f32 {
    (1.0 - phase.cos()) / 2.0
}

/// An upright gauge filled to `level`.
pub fn draw(r: &mut Renderer, at: Point, size: Size, level: f32) {
    r.fill_rect_off(at - Point::new(1, 1), size + Size::new(2, 2));
    r.draw_rect(at, size, false);
    let h = size.height as i32;
    let fill = (level * (h - 2) as f32 + 0.5) as i32;
    if fill > 0 {
        r.draw_rect(Point::new(at.x + 1, at.y + h - 1 - fill), Size::new(size.width - 2, fill as u32), true);
    }
}

/// A gauge beside a ball with its aim ring: left of it, or right where
/// there's no room.
pub fn draw_beside(r: &mut Renderer, (bx, by): (i32, i32), ring: i32, level: f32) {
    const W: i32 = 5;
    const H: i32 = 23;
    let x = if bx - ring - 3 - W >= 0 { bx - ring - 3 - W } else { bx + ring + 3 };
    let y = (by - H / 2).clamp(0, DISPLAY_H - H);
    draw(r, Point::new(x, y), Size::new(W as u32, H as u32), level);
}
