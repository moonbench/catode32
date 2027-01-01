//! The study's furniture: a desk with a computer on it, a midcentury chair
//! and its footstool. The desk, the drawers and the computer are drawn in
//! code.

use embedded_graphics::prelude::{Point, Size};

use crate::{
    entities::monitor::LIGHTS,
    render::{Renderer, Sprite, SpriteOpts},
};

/// Midcentury chair, its back on the right, without its wheels.
const CHAIR_FRAMES: &[&[u8]] = &[b"\x00\x00\x00\x00\x00\x00\x00\x00\x00\x78\x00\x00\x00\x00\x9c\x00\x00\x00\x00\x9c\x00\x00\x00\x00\xb8\x00\x00\x00\x01\x38\x00\x00\x00\x01\x38\x00\x00\x00\x01\x38\x00\x00\x00\x02\x38\x00\x00\x00\x02\x30\x00\x00\x00\x02\x70\x00\x00\x00\x01\x70\x00\x00\x00\x00\xf0\x00\x00\x00\x00\x30\x00\x00\x00\x03\xf0\x00\x00\x00\x04\xe0\x00\x00\x00\x04\xe0\x00\x00\x00\x09\xe0\x00\x00\x00\x09\xe0\x00\x03\xff\xfd\xe0\x00\x04\x00\x02\xc0\x00\x03\xff\xfd\xc0\x00\x01\xff\xfb\xc0\x1f\xff\xff\xfb\xc0\x20\x00\x7f\xfd\xc0\x21\xff\xff\xfd\x80\x43\xff\xff\xfe\x80\x47\xff\xff\xfe\x80\x4f\xff\xff\xff\x00\x3f\xff\xff\xff\x00\x03\xff\xff\x80\x00\x00\x00\x00\x00\x00"];
const CHAIR_FILL_FRAMES: &[&[u8]] = &[b"\x00\x00\x00\x00\xfc\x00\x00\x00\x01\xfe\x00\x00\x00\x01\xfe\x00\x00\x00\x01\xfe\x00\x00\x00\x03\xfe\x00\x00\x00\x03\xfc\x00\x00\x00\x03\xfc\x00\x00\x00\x07\xfc\x00\x00\x00\x07\xfc\x00\x00\x00\x07\xfc\x00\x00\x00\x07\xf8\x00\x00\x00\x07\xf8\x00\x00\x00\x03\xf8\x00\x00\x00\x07\xf8\x00\x00\x00\x0f\xf8\x00\x00\x00\x0f\xf8\x00\x00\x00\x1f\xf0\x00\x00\x00\x1f\xf0\x00\x07\xff\xff\xf0\x00\x0f\xff\xff\xf0\x00\x0f\xff\xff\xf0\x00\x0f\xff\xff\xe0\x3f\xff\xff\xff\xe0\x7f\xff\xff\xff\xe0\x7f\xff\xff\xff\xe0\xff\xff\xff\xff\xe0\xff\xff\xff\xff\xc0\xff\xff\xff\xff\xc0\xff\xff\xff\xff\xc0\xff\xff\xff\xff\x80\x7f\xff\xff\xff\x80\x07\xff\xff\xc0\x00"];
pub static CHAIR: Sprite = Sprite {
    width: 39,
    height: 32,
    frames: CHAIR_FRAMES,
    fill_frames: Some(CHAIR_FILL_FRAMES),
};

/// The star-shaped foot of the chair and the footstool.
const CHAIR_WHEELS_FRAMES: &[&[u8]] = &[b"\x00\x03\xc0\x00\x00\x01\x80\x00\x00\x01\x80\x00\x00\x01\x80\x00\x00\x03\xc0\x00\x00\x03\xc0\x00\x00\xff\xff\x00\x3f\xff\xff\xfc\x7f\xff\xff\xfe\x48\xa1\x85\x12\x48\xa1\x85\x12\x30\x41\x82\x0c"];
const CHAIR_WHEELS_FILL_FRAMES: &[&[u8]] = &[b"\x00\x07\xe0\x00\x00\x07\xe0\x00\x00\x03\xc0\x00\x00\x07\xe0\x00\x00\x07\xe0\x00\x01\xff\xff\x80\x7f\xff\xff\xfe\xff\xff\xff\xff\xff\xff\xff\xff\xff\xff\xff\xff\xfd\xf3\xcf\xbf\xfd\xf3\xcf\xbf"];
pub static CHAIR_WHEELS: Sprite = Sprite {
    width: 32,
    height: 12,
    frames: CHAIR_WHEELS_FRAMES,
    fill_frames: Some(CHAIR_WHEELS_FILL_FRAMES),
};

/// Footstool, without its wheels.
const FOOTSTOOL_FRAMES: &[&[u8]] = &[b"\x00\x00\x00\x00\x1f\xff\xff\xf8\x20\x00\x00\x04\x20\x00\x00\x04\x40\x00\x00\x02\x40\x3f\xfc\x02\x4f\xff\xff\xf2\x3f\xff\xff\xfc\x1f\xff\xff\xf8\x00\x00\x00\x00"];
const FOOTSTOOL_FILL_FRAMES: &[&[u8]] = &[b"\x3f\xff\xff\xfc\x7f\xff\xff\xfe\x7f\xff\xff\xfe\xff\xff\xff\xff\xff\xff\xff\xff\xff\xff\xff\xff\xff\xff\xff\xff\xff\xff\xff\xff\x7f\xff\xff\xfe\x3f\xff\xff\xfc"];
pub static FOOTSTOOL: Sprite = Sprite {
    width: 32,
    height: 10,
    frames: FOOTSTOOL_FRAMES,
    fill_frames: Some(FOOTSTOOL_FILL_FRAMES),
};

/// Desk lamp, leaning over to the left.
const DESK_LAMP_FRAMES: &[&[u8]] = &[b"\x04\xe0\x00\x00\x0f\x9c\x00\x00\x0e\xe3\x80\x00\x0e\x1c\x70\x00\x1f\x03\x8e\x00\x3f\x80\x71\xc0\x7f\xc0\x0e\x60\x7f\xc0\x01\xe0\xff\xe0\x02\xe0\x00\x00\x02\x40\x00\x00\x04\x80\x00\x00\x04\x80\x00\x00\x09\x00\x00\x00\x09\x00\x00\x00\x12\x00\x00\x00\x12\x00\x00\x00\x24\x00\x00\x00\x24\x00\x00\x00\x48\x00\x00\x00\x48\x00\x00\x00\x90\x00\x00\x00\xf0\x00\x00\x00\x60\x00\x00\x00\x60\x00\x00\x00\x40\x00\x00\x03\xf8\x00\x00\x07\xfc\x00"];
pub static DESK_LAMP: Sprite = Sprite {
    width: 27,
    height: 27,
    frames: DESK_LAMP_FRAMES,
    fill_frames: None,
};

/// Blacks out what's behind the lamp's foot, which stands in front of the
/// window sill.
const DESK_LAMP_FOOT_MASK: &[u8] = b"\x1f\x80\x1f\x80\x1f\x80\x0f\x00\x7f\xc0\xff\xe0\xff\xe0";

/// The monitor's stand.
const MONITOR_STAND_FRAMES: &[&[u8]] = &[b"\x03\x00\x03\x00\x07\x80\x0f\xc0\xff\xfc"];
const MONITOR_STAND_FILL_FRAMES: &[&[u8]] = &[b"\x03\x00\x07\x80\x0f\xc0\x0f\xc0\xff\xfc"];
pub static MONITOR_STAND: Sprite = Sprite {
    width: 14,
    height: 5,
    frames: MONITOR_STAND_FRAMES,
    fill_frames: Some(MONITOR_STAND_FILL_FRAMES),
};

/// The chair and the footstool on their wheels: height, and where the wheels
/// go from each one's top left.
pub const CHAIR_H: i32 = 43;
pub const FOOTSTOOL_H: i32 = 21;
const CHAIR_WHEELS_AT: (i32, i32) = (0, 31);
const FOOTSTOOL_WHEELS_AT: (i32, i32) = (0, 9);
/// The top of each cushion, from its top.
pub const CHAIR_SEAT_Y: i32 = 23;
pub const FOOTSTOOL_SEAT_Y: i32 = 1;
/// Rows of the chair that are its near armrest, down to the cushion.
const ARMREST_ROWS: core::ops::Range<usize> = 18..23;

/// Chair, top-left corner at (x, y).
pub fn draw_chair(renderer: &mut Renderer, x: i32, y: i32) {
    let (dx, dy) = CHAIR_WHEELS_AT;
    renderer.draw_sprite(&CHAIR_WHEELS, Point::new(x + dx, y + dy), SpriteOpts::default());
    renderer.draw_sprite(&CHAIR, Point::new(x, y), SpriteOpts::default());
}

/// Just the near armrest of a chair at (x, y), to go over a cat in it.
pub fn draw_chair_armrest(renderer: &mut Renderer, x: i32, y: i32) {
    let (w, stride) = (CHAIR.width, (CHAIR.width as usize).div_ceil(8));
    let bytes = ARMREST_ROWS.start * stride..ARMREST_ROWS.end * stride;
    let at = Point::new(x, y + ARMREST_ROWS.start as i32);
    let h = ARMREST_ROWS.len() as u16;
    let mask = SpriteOpts { transparent_color: true, invert: true, ..SpriteOpts::default() };
    renderer.draw_sprite_raw(&CHAIR_FILL_FRAMES[0][bytes.clone()], w, h, at, mask);
    renderer.draw_sprite_raw(&CHAIR_FRAMES[0][bytes], w, h, at, SpriteOpts::default());
}

/// Footstool, top-left corner at (x, y).
pub fn draw_footstool(renderer: &mut Renderer, x: i32, y: i32) {
    let (dx, dy) = FOOTSTOOL_WHEELS_AT;
    renderer.draw_sprite(&CHAIR_WHEELS, Point::new(x + dx, y + dy), SpriteOpts::default());
    renderer.draw_sprite(&FOOTSTOOL, Point::new(x, y), SpriteOpts::default());
}

/// Desk lamp, top-left corner at (x, y).
pub fn draw_desk_lamp(renderer: &mut Renderer, x: i32, y: i32) {
    let mask = SpriteOpts { transparent_color: true, invert: true, ..SpriteOpts::default() };
    renderer.draw_sprite_raw(DESK_LAMP_FOOT_MASK, 11, 7, Point::new(x + 12, y + 20), mask);
    renderer.draw_sprite(&DESK_LAMP, Point::new(x, y), SpriteOpts::default());
}

/// The desk: a top, a set of drawers under its left end and a leg at its
/// right, with the computer standing against the leg, `lights` lit.
pub const DESK_W: i32 = 124;
pub const DESK_H: i32 = 32;

pub fn draw_desk(renderer: &mut Renderer, x: i32, y: i32, lights: [bool; LIGHTS]) {
    // Drawers of one size, with a two-row handle on each.
    draw_drawers(renderer, x + 2, y + 2, 34, DESK_H - 2, &[(0, 8), (9, 8), (18, 8)]);
    let leg = DESK_W - 6;
    renderer.draw_rect(Point::new(x + leg, y + 2), Size::new(4, DESK_H as u32 - 2), false);
    draw_tower(renderer, x + leg - 13, y + 11, lights);
    renderer.draw_rect(Point::new(x, y), Size::new(DESK_W as u32, 3), false);
    open_post_tops(renderer, x, y + 2, &[3, 33, leg + 1]);
}

/// Black out the line across the top of each two-pixel-wide post, `xs` from
/// x, so that it runs up into the desk or drawers' top.
fn open_post_tops(renderer: &mut Renderer, x: i32, y: i32, xs: &[i32]) {
    for dx in xs {
        renderer.fill_rect_off(Point::new(x + dx, y), Size::new(2, 1));
    }
}

/// The computer: a drive, a row of lights, some vents and two feet.
fn draw_tower(renderer: &mut Renderer, x: i32, y: i32, lights: [bool; LIGHTS]) {
    let line = |r: &mut Renderer, x0: i32, y0: i32, x1: i32, y1: i32| {
        r.draw_line(Point::new(x + x0, y + y0), Point::new(x + x1, y + y1));
    };
    renderer.draw_rect(Point::new(x, y), Size::new(12, 20), false);
    line(renderer, 2, 2, 6, 2);
    for (dx, on) in [2, 4, 6, 8].into_iter().zip(lights) {
        renderer.draw_pixel(Point::new(x + dx, y + 4), on);
    }
    for dx in 1..11 {
        renderer.draw_pixel(Point::new(x + dx, y + 18 - dx % 2), true);
    }
    line(renderer, 1, 20, 3, 20);
    line(renderer, 8, 20, 10, 20);
}

/// The small set of drawers, top-left corner at (x, y).
pub const SMALL_DRAWERS_W: i32 = 50;
pub const SMALL_DRAWERS_H: i32 = 30;

pub fn draw_small_drawers(renderer: &mut Renderer, x: i32, y: i32) {
    draw_drawers(renderer, x + 1, y + 3, SMALL_DRAWERS_W - 2, SMALL_DRAWERS_H - 3, &[(0, 5), (6, 5), (12, 11)]);
    renderer.draw_rect(Point::new(x, y), Size::new(SMALL_DRAWERS_W as u32, 4), false);
    open_post_tops(renderer, x, y + 3, &[2, SMALL_DRAWERS_W - 4]);
}

/// A set of drawers standing on two feet, `w` by `h`, open at the top for
/// whatever covers it. `drawers` is each one's top and height.
fn draw_drawers(renderer: &mut Renderer, x: i32, y: i32, w: i32, h: i32, drawers: &[(i32, i32)]) {
    let line = |r: &mut Renderer, x0: i32, y0: i32, x1: i32, y1: i32| {
        r.draw_line(Point::new(x + x0, y + y0), Point::new(x + x1, y + y1));
    };
    line(renderer, 0, 0, 0, h - 1);
    line(renderer, w - 1, 0, w - 1, h - 1);
    line(renderer, 3, h - 2, w - 4, h - 2);
    line(renderer, 0, h - 1, 3, h - 1);
    line(renderer, w - 4, h - 1, w - 1, h - 1);
    for &(dy, dh) in drawers {
        renderer.draw_rect(Point::new(x + 3, y + dy), Size::new(w as u32 - 6, dh as u32), false);
        // A bar for a shallow drawer, a rounded pull for a deeper one.
        let (hx, hy) = (w / 2 - 2, dy + (dh - 1) / 2);
        if dh < 8 {
            line(renderer, hx, hy, hx + 3, hy);
        } else {
            line(renderer, hx, hy - 1, hx + 3, hy - 1);
            line(renderer, hx, hy + 1, hx + 3, hy + 1);
            renderer.draw_pixel(Point::new(x + hx - 1, y + hy), true);
            renderer.draw_pixel(Point::new(x + hx + 4, y + hy), true);
        }
    }
}

/// The monitor, stand included.
pub const MONITOR_W: i32 = 28;
pub const MONITOR_H: i32 = 21;
const MONITOR_BODY_H: i32 = 16;
/// Its screen's corner, from the monitor's.
pub const MONITOR_SCREEN_AT: (i32, i32) = (2, 2);
pub const MONITOR_SCREEN_W: i32 = 24;
pub const MONITOR_SCREEN_H: i32 = 12;

/// The monitor, switched off, top-left corner at (x, y).
pub fn draw_monitor(renderer: &mut Renderer, x: i32, y: i32) {
    let stand = Point::new(x + 7, y + MONITOR_BODY_H);
    renderer.draw_sprite(&MONITOR_STAND, stand, SpriteOpts::default());
    let size = Size::new(MONITOR_W as u32, MONITOR_BODY_H as u32);
    // A pixel clear on either side, to stand out from the window's bottom line.
    renderer.fill_rect_off(Point::new(x - 1, y), Size::new(size.width + 2, size.height));
    renderer.draw_rect(Point::new(x, y), size, false);
}
