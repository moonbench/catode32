//! Scrolling through text a line at a time, and the arrows that show there
//! is more of it.

use embedded_graphics::prelude::Point;

use crate::{
    assets::icons,
    input::{Button, Buttons},
    render::{Renderer, SpriteOpts},
    ui::repeat::HoldRepeat,
};

/// Where a page of text is scrolled to. Up/Down move it a line at a time,
/// and repeat while held.
pub struct PageScroll {
    at: usize,
    max: usize,
    repeat: HoldRepeat,
}

impl PageScroll {
    pub const fn new() -> Self {
        Self { at: 0, max: 0, repeat: HoldRepeat::new() }
    }

    /// Back to the top, of an empty page.
    pub fn reset(&mut self) {
        self.at = 0;
        self.max = 0;
        self.repeat.reset();
    }

    /// The page is `lines` long and shows `visible` of them at a time.
    pub fn set_lines(&mut self, lines: usize, visible: usize) {
        self.max = lines.saturating_sub(visible);
        self.at = self.at.min(self.max);
    }

    /// The first line on screen.
    pub fn at(&self) -> usize {
        self.at
    }

    /// The last line is on screen.
    pub fn at_end(&self) -> bool {
        self.at >= self.max
    }

    /// Scroll on Up/Down. Call every frame while the page has focus.
    pub fn update(&mut self, buttons: &mut Buttons, dt: f32) {
        if let Some(step) = self.repeat.poll(buttons, Button::Down, Button::Up, dt) {
            // dir is +1 for Up, which scrolls toward the top.
            self.at = if step.dir > 0 { self.at.saturating_sub(1) } else { (self.at + 1).min(self.max) };
        }
    }

    /// The arrows of a full-screen page, along its right edge.
    pub fn draw_arrows(&self, r: &mut Renderer) {
        draw_page_arrows(r, self.at > 0, !self.at_end());
    }
}

impl Default for PageScroll {
    fn default() -> Self {
        Self::new()
    }
}

/// Arrows in the right corners of a full-screen page with more `above` or
/// `below`.
pub fn draw_page_arrows(r: &mut Renderer, above: bool, below: bool) {
    draw_arrows(r, 119, (0, 56), above, below);
}

/// An up arrow at the first of `ys` if there's more `above`, and a down
/// arrow at the second if there's more `below`.
pub fn draw_arrows(r: &mut Renderer, x: i32, ys: (i32, i32), above: bool, below: bool) {
    for (show, icon, y) in [(above, icons::UP_ARROW, ys.0), (below, icons::DOWN_ARROW, ys.1)] {
        if show {
            r.draw_sprite_raw(icon, icons::ARROW_W, icons::ARROW_H, Point::new(x, y), SpriteOpts::default());
        }
    }
}
