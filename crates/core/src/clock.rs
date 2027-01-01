use core::f32::consts::PI;

use embedded_graphics::prelude::Point;
#[cfg(not(feature = "desktop"))]
use micromath::F32Ext;

use crate::{
    assets::items::CLOCKFACE,
    render::{Renderer, SpriteOpts},
};

const HOUR_LEN: f32 = 4.0;
const MINUTE_LEN: f32 = 6.0;
const CENTER_OX: i32 = 8;
const CENTER_OY: i32 = 8;

/// The wall clock, its top-left at screen `(x, y)`.
pub fn draw_clock(renderer: &mut Renderer, x: i32, y: i32, hours: u8, minutes: u8) {
    renderer.draw_sprite(&CLOCKFACE, Point::new(x, y), SpriteOpts::default());
    let (cx, cy) = (x + CENTER_OX, y + CENTER_OY);
    let hour = (hours % 12) as f32 + minutes as f32 / 60.0;
    draw_hand(renderer, cx, cy, (hour / 12.0) * 2.0 * PI, HOUR_LEN);
    draw_hand(renderer, cx, cy, (minutes as f32 / 60.0) * 2.0 * PI, MINUTE_LEN);
}

fn draw_hand(renderer: &mut Renderer, cx: i32, cy: i32, angle: f32, length: f32) {
    let ex = cx + (length * angle.sin() + 0.5) as i32;
    let ey = cy - (length * angle.cos() + 0.5) as i32;
    renderer.draw_line(Point::new(cx, cy), Point::new(ex, ey));
}
