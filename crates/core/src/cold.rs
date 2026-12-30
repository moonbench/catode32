//! How cold it looks: frost creeping in from a window's bottom corners and
//! icicles hanging along its top, both growing as the temperature drops.

use embedded_graphics::prelude::Point;

use crate::{
    assets::nature::{
        FROST_CORNER_LARGE, FROST_CORNER_MEDIUM, FROST_CORNER_SMALL, ICICLE_LARGE, ICICLE_MEDIUM, ICICLE_SMALL,
        ICICLE_STUBBY,
    },
    render::{Renderer, Sprite, SpriteOpts},
};

/// Frost patches, smallest first, and the temperature (C) each starts at.
const FROST: [(f32, &Sprite); 3] = [
    (2.0, &FROST_CORNER_SMALL),
    (-1.0, &FROST_CORNER_MEDIUM),
    (-3.0, &FROST_CORNER_LARGE),
];

/// Each of these (C) it drops past grows the icicles a size.
const ICICLE_STEPS: [f32; 5] = [1.0, -0.5, -2.0, -3.5, -4.5];

/// Icicle sizes past the smallest (a 2px line), smallest first.
const ICICLES: [&Sprite; 4] = [&ICICLE_SMALL, &ICICLE_STUBBY, &ICICLE_MEDIUM, &ICICLE_LARGE];

/// Where an icicle hangs along an edge.
pub struct Icicle {
    /// Its middle, from the edge's left end.
    pub x: i16,
    /// How many sizes it lags the first to form, so a row grows unevenly.
    pub late: u8,
}

/// Icicles across a window's top, for its 54px of glass.
const WINDOW_ICICLES: &[Icicle] = &[
    Icicle { x: 4, late: 1 },
    Icicle { x: 10, late: 0 },
    Icicle { x: 15, late: 2 },
    Icicle { x: 21, late: 1 },
    Icicle { x: 27, late: 0 },
    Icicle { x: 32, late: 2 },
    Icicle { x: 38, late: 1 },
    Icicle { x: 44, late: 0 },
    Icicle { x: 49, late: 2 },
];

/// The frost patch for `temp`, if it's cold enough for any.
fn frost(temp: f32) -> Option<&'static Sprite> {
    FROST.iter().filter(|(from, _)| temp <= *from).last().map(|&(_, s)| s)
}

/// Draw `icicles` hanging from row `y`, measured from screen x `x0`, sized
/// for `temp`.
pub fn draw_icicles(renderer: &mut Renderer, temp: f32, x0: i32, y: i32, icicles: &[Icicle]) {
    let steps = ICICLE_STEPS.iter().filter(|&&t| temp <= t).count() as i32;
    for icicle in icicles {
        let size = steps - 1 - icicle.late as i32;
        if size < 0 {
            continue;
        }
        let x = x0 + icicle.x as i32;
        if !(-8..136).contains(&x) {
            continue;
        }
        match size {
            0 => renderer.draw_line(Point::new(x, y), Point::new(x, y + 1)),
            _ => {
                let s = ICICLES[(size as usize - 1).min(ICICLES.len() - 1)];
                renderer.draw_sprite(s, Point::new(x - s.width as i32 / 2, y), SpriteOpts::default());
            }
        }
    }
}

/// Frost and icicles on a window drawn by `draw_window_cutout` (same
/// arguments), sized for `temp`. Icicles hang from the top of the glass, or
/// the top of the screen when that's off it.
pub fn draw_window_cold(renderer: &mut Renderer, temp: f32, win_sx: i32, win_y: i32, win_w: i32, win_h: i32) {
    // The glass, inside the frame's inner outline.
    let (left, right) = (win_sx + 1, win_sx + win_w - 2);
    let bottom = win_y + win_h - 2;
    if let Some(s) = frost(temp) {
        let y = bottom + 1 - s.height as i32;
        renderer.draw_sprite(s, Point::new(left, y), SpriteOpts::default());
        let mirrored = SpriteOpts { mirror_h: true, ..Default::default() };
        renderer.draw_sprite(s, Point::new(right + 1 - s.width as i32, y), mirrored);
    }
    // Only the ones that fit across this window's glass.
    let fits = WINDOW_ICICLES.iter().take_while(|i| left + i.x as i32 + 3 <= right).count();
    draw_icicles(renderer, temp, left, (win_y + 1).max(0), &WINDOW_ICICLES[..fits]);
}
