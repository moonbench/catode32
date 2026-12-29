//! Eyelids closing over the whole screen from the top and bottom: the
//! player's as they slow blink at the cat, and the device's as it goes to
//! sleep and wakes (`transition`).

use embedded_graphics::prelude::{Point, Size};

use crate::render::Renderer;

const W: i32 = 128;
const H: i32 = 64;
/// Where the lids meet: below the middle, the upper one doing most of it.
const MEET_Y: i32 = 36;
/// How much lower the upper lid (and higher the lower one) sits at the
/// sides of the screen than in the middle.
const CURVE: f32 = 20.0;
/// A lit edge along each lid, so they show over a dark room.
const RIM: bool = false;

/// Eased, so the lids drift rather than slam: from how far through closing
/// they are to how far shut to draw them, both 0..1.
pub fn ease(t: f32) -> f32 {
    t * t * (3.0 - 2.0 * t)
}

/// Draw the lids `closed` of the way shut: 0 not at all, 1 fully.
pub fn draw(renderer: &mut Renderer, closed: f32) {
    if closed <= 0.0 {
        return;
    }
    // Wide enough when open to clear even the screen's corners.
    let gap = (1.0 - closed.min(1.0)) * (MEET_Y as f32 + CURVE);
    for x in 0..W {
        let off = (x - W / 2) as f32 / (W / 2) as f32;
        let half = (gap - CURVE * off * off).max(0.0) as i32;
        let (top, bottom) = (MEET_Y - half, MEET_Y + half);
        if top > 0 {
            renderer.fill_rect_off(Point::new(x, 0), Size::new(1, top as u32));
        }
        if bottom < H {
            renderer.fill_rect_off(Point::new(x, bottom), Size::new(1, (H - bottom) as u32));
        }
        // None where the lids have met: shut is dark.
        if RIM && half > 0 {
            for y in [top - 1, bottom] {
                if (0..H).contains(&y) {
                    renderer.draw_pixel(Point::new(x, y), true);
                }
            }
        }
    }
}
