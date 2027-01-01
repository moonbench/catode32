//! A full-screen page of word-wrapped text, scrolled a line at a time with
//! Up/Down (held to repeat). Used by the pet info biography and the vet's
//! checkup report.

use embedded_graphics::prelude::Point;
use heapless::{String, Vec};

use crate::{
    input::Buttons,
    render::Renderer,
    ui::{scroll::PageScroll, wrap::first_line},
};

/// Visible lines on screen (8 rows x 8 px = 64 px).
const VISIBLE: usize = 8;
/// Full-width column count, leaving room for scroll arrows on the right
/// edge. Arrows render at x=119; reserving ~16 px of right margin gives
/// (128 - 16 - 3) / 6 ~= 18 chars.
const FULL_CPL: usize = 18;

const LINE_CAP: usize = 24;
const LINES_CAP: usize = 96;

pub struct TextPage {
    lines: Vec<String<LINE_CAP>, LINES_CAP>,
    scroll: PageScroll,
}

impl TextPage {
    pub const fn new() -> Self {
        Self {
            lines: Vec::new(),
            scroll: PageScroll::new(),
        }
    }

    /// Empty the page and scroll back to the top.
    pub fn clear(&mut self) {
        self.lines.clear();
        self.scroll.reset();
    }

    pub fn push_blank(&mut self) {
        let _ = self.lines.push(String::new());
    }

    /// Wrap `text` at full width and append it.
    pub fn push_wrapped(&mut self, text: &str) {
        self.push_beside(text, FULL_CPL, 0);
    }

    /// Wrap `text` and append it, with its first `narrow_lines` lines only
    /// `narrow_cpl` characters wide, to leave room for a picture. A word too
    /// long for a line is hyphenated.
    pub fn push_beside(&mut self, text: &str, narrow_cpl: usize, narrow_lines: usize) {
        let mut rest = text;
        let mut n = 0;
        while !rest.is_empty() {
            let cpl = if n < narrow_lines { narrow_cpl } else { FULL_CPL };
            let taken = first_line(rest, cpl, 1);
            let mut line = String::new();
            let _ = line.push_str(taken.text);
            if taken.broken {
                let _ = line.push('-');
            }
            if self.lines.push(line).is_err() {
                return;
            }
            rest = taken.rest;
            n += 1;
        }
    }

    /// Append `text` as a paragraph: wrapped, then a blank line.
    pub fn push_paragraph(&mut self, text: &str) {
        self.push_wrapped(text);
        self.push_blank();
    }

    /// Drop trailing blank lines and work out how far the page scrolls.
    /// Call after the last line is added.
    pub fn finish(&mut self) {
        while self.lines.last().is_some_and(|l| l.is_empty()) {
            self.lines.pop();
        }
        self.scroll.set_lines(self.lines.len(), VISIBLE);
    }

    pub fn scroll(&self) -> usize {
        self.scroll.at()
    }

    /// Scroll on Up/Down. Call every frame while the page has focus.
    pub fn handle_scroll(&mut self, buttons: &mut Buttons, dt: f32) {
        self.scroll.update(buttons, dt);
    }

    /// Draw the visible lines and scroll arrows. The first `narrow_lines`
    /// lines of the page start at `narrow_x` (beside a picture the caller
    /// draws); the rest at x=3.
    pub fn draw(&self, renderer: &mut Renderer, narrow_lines: usize, narrow_x: i32) {
        let rows_remaining = narrow_lines.saturating_sub(self.scroll());
        for i in 0..VISIBLE {
            let Some(line) = self.lines.get(self.scroll() + i) else { break };
            let y = (i * 8) as i32;
            let x = if i < rows_remaining { narrow_x } else { 3 };
            renderer.draw_text(line.as_str(), Point::new(x, y));
        }

        self.scroll.draw_arrows(renderer);
    }
}

impl Default for TextPage {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hyphenates_long_words_and_widens_below_the_picture() {
        let mut page = TextPage::new();
        page.push_beside("a ééééééé bb ccc", 5, 3);
        let lines: std::vec::Vec<_> = page.lines.iter().map(|l| l.as_str()).collect();
        assert_eq!(lines, ["a", "éééé-", "ééé", "bb ccc"]);
    }
}
