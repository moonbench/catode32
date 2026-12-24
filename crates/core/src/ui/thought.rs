//! What the cat is thinking, drawn above its head: a question mark, the
//! "thinking hard" spinner, or an exclamation mark once it works something
//! out. All three share one anchor beside the head (mirrored with the cat),
//! each centred on it, so swapping one for another doesn't jump.

use embedded_graphics::prelude::Point;

use crate::{
    assets::icons::{
        EXCLAIM, EXCLAIM_H, EXCLAIM_W, QUESTION_MARK, QUESTION_MARK_FILL, QUESTION_MARK_H,
        QUESTION_MARK_W, SPINNER, SPINNER_FRAME_DUR,
    },
    render::{Renderer, SpriteOpts},
};

/// How far the `!` floats up as it appears, and over how long.
const EXCLAIM_RISE: f32 = 8.0;
const EXCLAIM_RISE_SECS: f32 = 0.6;

/// Centre of the thought, from the cat's screen position.
fn anchor(char_screen: Point, mirror: bool) -> Point {
    let dx = 18 + QUESTION_MARK_W as i32 / 2;
    let x = if mirror { char_screen.x + dx } else { char_screen.x - dx };
    Point::new(x, char_screen.y - 42 + QUESTION_MARK_H as i32 / 2)
}

/// The filled question mark: curious, or stumped.
pub fn draw_question(renderer: &mut Renderer, char_screen: Point, mirror: bool) {
    let c = anchor(char_screen, mirror);
    let pos = Point::new(c.x - QUESTION_MARK_W as i32 / 2, c.y - QUESTION_MARK_H as i32 / 2);
    // Punch-through fill behind the outline.
    renderer.draw_sprite_raw(
        QUESTION_MARK_FILL,
        QUESTION_MARK_W,
        QUESTION_MARK_H,
        pos,
        SpriteOpts {
            transparent: true,
            transparent_color: true,
            invert: true,
            ..Default::default()
        },
    );
    renderer.draw_sprite_raw(
        QUESTION_MARK,
        QUESTION_MARK_W,
        QUESTION_MARK_H,
        pos,
        SpriteOpts {
            transparent: true,
            ..Default::default()
        },
    );
}

/// The spinner, `t` seconds in. Never mirrored, so it always turns
/// clockwise.
pub fn draw_spinner(renderer: &mut Renderer, char_screen: Point, mirror: bool, t: f32) {
    let c = anchor(char_screen, mirror);
    let half = SPINNER.width as i32 / 2;
    let frame = (t.max(0.0) / SPINNER_FRAME_DUR) as usize % SPINNER.frames.len();
    renderer.draw_sprite(
        &SPINNER,
        Point::new(c.x - half, c.y - half),
        SpriteOpts {
            frame,
            ..Default::default()
        },
    );
}

/// The `!` of working it out, floating up over its first moments, `t`
/// seconds in.
pub fn draw_exclaim(renderer: &mut Renderer, char_screen: Point, mirror: bool, t: f32) {
    let c = anchor(char_screen, mirror);
    let rise = ((t / EXCLAIM_RISE_SECS).clamp(0.0, 1.0) * EXCLAIM_RISE) as i32;
    renderer.draw_sprite_raw(
        EXCLAIM,
        EXCLAIM_W,
        EXCLAIM_H,
        Point::new(c.x - EXCLAIM_W as i32 / 2, c.y - EXCLAIM_H as i32 / 2 - rise),
        SpriteOpts::default(),
    );
}
