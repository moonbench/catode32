//! Framed pictures to hang on walls.

use embedded_graphics::prelude::{Point, Size};

use crate::render::{Renderer, Sprite, SpriteOpts};

/// A sitting cat, seen from the front with its tail curled round.
const ART_CAT1_FRAMES: &[&[u8]] = &[
    b"\x04\x04\x00\x0a\x0a\x00\x0a\x0a\x00\x13\x19\x00\x13\x19\x00\x13\x19\x00\x17\x1d\x00\x1f\xff\x00\x0e\xee\x00\x05\x54\x00\x3d\x57\x80\x0c\xe6\x00\x0f\xfe\x00\x17\xfd\x00\x23\xf8\x80\x00\xe0\x00\x39\xf0\x00\x79\xf8\x00\xe3\xf8\x00\xc3\xf8\x00\xc3\xf8\x00\xc3\xf8\x00\xc3\xf8\x00\xe7\xf8\x00\x7f\xf8\x00\x3f\xfc\x00\x1f\xfc\x00\x0f\xfc\x00\x0f\xfc\x00\x07\xfc\x00\x03\xb8\x00",
];
pub static ART_CAT1: Sprite = Sprite { width: 17, height: 31, frames: ART_CAT1_FRAMES, fill_frames: None };

/// A cat sitting in the curve of a crescent moon, among stars.
const ART_CAT2_FRAMES: &[&[u8]] = &[
    b"\x00\x07\x00\x20\x03\xc2\x70\x00\xe0\x20\x41\x78\x00\x63\x38\x00\x7f\x1c\x00\x7f\x1e\x80\x49\x0e\x01\xc9\xcf\x00\x7f\x0f\x00\xbc\x8f\x00\x3c\x0f\x00\x7c\x0f\x00\xfc\x0f\x81\xfc\x1f\xc3\xfc\x1f\x63\xfc\x3e\x77\xfc\x7e\x3f\xff\xfc\x1f\xff\xf8\x1f\xff\xf8\x1f\xff\xe0\x1b\xff\xc0\x18\xff\x00\x18\x00\x04\x0c\xc0\x0e\x07\xc2\x04\x03\x00\x00",
];
pub static ART_CAT2: Sprite = Sprite { width: 24, height: 28, frames: ART_CAT2_FRAMES, fill_frames: None };

/// A cat from behind, its tail hanging down.
const ART_CAT3_FRAMES: &[&[u8]] = &[
    b"\x20\x80\x20\x80\x31\x80\x3f\x80\x7f\xc0\x7f\xc0\x7f\xc0\x3f\x80\x1f\x00\x1f\x00\x3f\x80\x3f\x80\x3f\x80\x7f\xc0\x7f\xc0\x7f\xc0\xff\xe0\xff\xe0\x7f\xc0\x3f\x80\x1f\x00\x06\x00\x06\x00\x06\x00\x0e\x00\x1c\x00\x18\x00\x18\x00\x1c\x00\x0e\x00\x06\x00\x02\x00",
];
pub static ART_CAT3: Sprite = Sprite { width: 11, height: 32, frames: ART_CAT3_FRAMES, fill_frames: None };

/// Draw `art` in a single thin frame with the frame's top-left corner at
/// (x, y). The frame adds 2 pixels on every side of the picture.
pub fn draw_thin_framed_art(renderer: &mut Renderer, art: &Sprite, x: i32, y: i32) {
    let size = Size::new(art.width as u32 + 4, art.height as u32 + 4);
    renderer.draw_rect(Point::new(x, y), size, false);
    renderer.draw_sprite(art, Point::new(x + 2, y + 2), SpriteOpts::default());
}

/// Draw `art` in a double frame with the frame's top-left corner at (x, y).
/// The frame adds 4 pixels on every side of the picture.
pub fn draw_framed_art(renderer: &mut Renderer, art: &Sprite, x: i32, y: i32) {
    let (w, h) = (art.width as u32, art.height as u32);
    renderer.draw_rect(Point::new(x, y), Size::new(w + 8, h + 8), false);
    renderer.draw_rect(Point::new(x + 2, y + 2), Size::new(w + 4, h + 4), false);
    renderer.draw_sprite(art, Point::new(x + 4, y + 4), SpriteOpts::default());
}
