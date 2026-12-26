//! Ordered dithering for the 1-bit screen: shades of grey as patterns of
//! lit pixels. `level` runs 0 (nothing lit) to 16 (everything lit).

use embedded_graphics::prelude::{Point, Size};

use crate::render::Renderer;

/// 4x4 ordered-dither thresholds, 0..16.
pub const BAYER: [[u8; 4]; 4] = [[0, 8, 2, 10], [12, 4, 14, 6], [3, 11, 1, 9], [15, 7, 13, 5]];

/// Whether the pixel at (`x`, `y`) is lit in a shade of `level` (0..=16).
/// The pattern is tied to the screen, so neighbouring fills line up.
pub fn lit(x: i32, y: i32, level: u8) -> bool {
    BAYER[(y & 3) as usize][(x & 3) as usize] < level
}

/// Fill a rectangle with a shade of `level` (0..=16); unlit pixels are left
/// as they were.
pub fn fill_rect(r: &mut Renderer, pos: Point, size: Size, level: u8) {
    for y in pos.y..pos.y + size.height as i32 {
        for x in pos.x..pos.x + size.width as i32 {
            if lit(x, y, level) {
                r.draw_pixel(Point::new(x, y), true);
            }
        }
    }
}

/// A line drawn `on` pixels lit, then `off` dark, repeating: `(1, 1)` is
/// dotted, `(2, 1)` dashed.
pub fn pattern_line(r: &mut Renderer, a: Point, b: Point, on: u8, off: u8) {
    let (dx, dy) = ((b.x - a.x).abs(), -(b.y - a.y).abs());
    let (sx, sy) = (if a.x < b.x { 1 } else { -1 }, if a.y < b.y { 1 } else { -1 });
    let (mut x, mut y, mut err) = (a.x, a.y, dx + dy);
    let period = (on + off).max(1) as u32;
    let mut n: u32 = 0;
    loop {
        if n % period < on as u32 {
            r.draw_pixel(Point::new(x, y), true);
        }
        n += 1;
        if x == b.x && y == b.y {
            break;
        }
        let e2 = 2 * err;
        if e2 >= dy {
            err += dy;
            x += sx;
        }
        if e2 <= dx {
            err += dx;
            y += sy;
        }
    }
}

/// Shade the inside of a polygon with `level` (0..=16). Its corners are
/// in order, either way round.
pub fn fill_polygon(r: &mut Renderer, pts: &[(f32, f32)], level: u8) {
    if pts.len() < 3 {
        return;
    }
    let (mut x0, mut y0, mut x1, mut y1) = (f32::MAX, f32::MAX, f32::MIN, f32::MIN);
    for &(x, y) in pts {
        x0 = x0.min(x);
        y0 = y0.min(y);
        x1 = x1.max(x);
        y1 = y1.max(y);
    }
    for py in (y0 as i32)..=(y1 as i32 + 1) {
        for px in (x0 as i32)..=(x1 as i32 + 1) {
            if lit(px, py, level) && inside(pts, px as f32, py as f32) {
                r.draw_pixel(Point::new(px, py), true);
            }
        }
    }
}

/// Even-odd point-in-polygon test.
fn inside(pts: &[(f32, f32)], x: f32, y: f32) -> bool {
    let mut c = false;
    let mut j = pts.len() - 1;
    for i in 0..pts.len() {
        let ((xi, yi), (xj, yj)) = (pts[i], pts[j]);
        if (yi > y) != (yj > y) && x < (xj - xi) * (y - yi) / (yj - yi) + xi {
            c = !c;
        }
        j = i;
    }
    c
}
