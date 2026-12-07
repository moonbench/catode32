//! A full-screen page of word-wrapped text, scrolled a line at a time with
//! Up/Down (held to repeat). Used by the pet info biography and the vet's
//! checkup report.

use embedded_graphics::prelude::Point;
use heapless::{String, Vec};

use crate::{
    assets::icons,
    input::{Button, Buttons},
    render::{Renderer, SpriteOpts},
    ui::repeat::HoldRepeat,
};

/// Visible lines on screen (8 rows x 8 px = 64 px).
pub const VISIBLE: usize = 8;
/// Pixel width of a single glyph in the current font (FONT_6X10).
pub const CHAR_W: i32 = 6;
/// Full-width column count, leaving room for scroll arrows on the right
/// edge. Arrows render at x=119; reserving ~16 px of right margin gives
/// (128 - 16 - 3) / 6 ~= 18 chars.
pub const FULL_CPL: usize = 18;

pub const LINE_CAP: usize = 24;
pub const LINES_CAP: usize = 96;

pub type Line = String<LINE_CAP>;
pub type Lines = Vec<Line, LINES_CAP>;

pub struct TextPage {
    pub lines: Lines,
    scroll: usize,
    max_scroll: usize,
    repeat: HoldRepeat,
}

impl TextPage {
    pub const fn new() -> Self {
        Self {
            lines: Vec::new(),
            scroll: 0,
            max_scroll: 0,
            repeat: HoldRepeat::new(),
        }
    }

    /// Empty the page and scroll back to the top.
    pub fn clear(&mut self) {
        self.lines.clear();
        self.scroll = 0;
        self.max_scroll = 0;
        self.repeat.reset();
    }

    pub fn push_blank(&mut self) {
        push_blank(&mut self.lines);
    }

    /// Wrap `text` at full width and append it.
    pub fn push_wrapped(&mut self, text: &str) {
        wrap_full(&mut self.lines, text, FULL_CPL);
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
        self.max_scroll = self.lines.len().saturating_sub(VISIBLE);
        self.scroll = self.scroll.min(self.max_scroll);
    }

    pub fn scroll(&self) -> usize {
        self.scroll
    }

    /// Scroll on Up/Down. Call every frame while the page has focus.
    pub fn handle_scroll(&mut self, buttons: &mut Buttons, dt: f32) {
        if let Some(step) = self.repeat.poll(buttons, Button::Down, Button::Up, dt) {
            // dir is +1 for Up, which scrolls toward the top.
            if step.dir > 0 {
                self.scroll = self.scroll.saturating_sub(1);
            } else if self.scroll < self.max_scroll {
                self.scroll += 1;
            }
        }
    }

    /// Draw the visible lines and scroll arrows. The first `narrow_lines`
    /// lines of the page start at `narrow_x` (beside a picture the caller
    /// draws); the rest at x=3.
    pub fn draw(&self, renderer: &mut Renderer, narrow_lines: usize, narrow_x: i32) {
        let rows_remaining = narrow_lines.saturating_sub(self.scroll);
        for i in 0..VISIBLE {
            let Some(line) = self.lines.get(self.scroll + i) else { break };
            let y = (i * 8) as i32;
            let x = if i < rows_remaining { narrow_x } else { 3 };
            renderer.draw_text(line.as_str(), Point::new(x, y));
        }

        if self.scroll > 0 {
            renderer.draw_sprite_raw(
                icons::UP_ARROW,
                icons::ARROW_W,
                icons::ARROW_H,
                Point::new(119, 0),
                SpriteOpts::default(),
            );
        }
        if self.scroll < self.max_scroll {
            renderer.draw_sprite_raw(
                icons::DOWN_ARROW,
                icons::ARROW_W,
                icons::ARROW_H,
                Point::new(119, 56),
                SpriteOpts::default(),
            );
        }
    }
}

impl Default for TextPage {
    fn default() -> Self {
        Self::new()
    }
}

pub fn push_blank(lines: &mut Lines) {
    let _ = lines.push(String::new());
}

/// Byte offset just past the first `n` chars of `s` (or its length).
fn char_split(s: &str, n: usize) -> usize {
    s.char_indices().nth(n).map(|(i, _)| i).unwrap_or(s.len())
}

/// Wrap text to `cpl` chars per line, hyphenating words that exceed it.
pub fn wrap_full(out: &mut Lines, text: &str, cpl: usize) {
    wrap_intro(out, text, cpl, cpl, 0);
}

/// Same as `wrap_full` but the first `narrow_lines` lines use `narrow_cpl`
/// while subsequent lines use `full_cpl`.
pub fn wrap_intro(
    out: &mut Lines,
    text: &str,
    narrow_cpl: usize,
    full_cpl: usize,
    narrow_lines: usize,
) {
    let initial_count = out.len();
    let mut current: Line = String::new();
    let mut cur_chars = 0usize;
    let full_cpl = full_cpl.min(LINE_CAP);
    let mut cpl = if narrow_lines > 0 { narrow_cpl.min(LINE_CAP) } else { full_cpl };
    let widen = |out: &Lines, cpl: &mut usize| {
        if out.len() - initial_count >= narrow_lines {
            *cpl = full_cpl;
        }
    };

    for raw_word in text.split(' ') {
        let mut word = raw_word;
        widen(out, &mut cpl);
        // Hyphenation: append fragments before letting the leftover fall
        // through to the normal append path.
        while word.chars().count() > cpl - 1 && cpl > 1 {
            if !current.is_empty() {
                let _ = out.push(current.clone());
                current.clear();
                cur_chars = 0;
                widen(out, &mut cpl);
            }
            let cut = char_split(word, cpl - 1);
            let mut frag: Line = String::new();
            let _ = frag.push_str(&word[..cut]);
            let _ = frag.push('-');
            let _ = out.push(frag);
            word = &word[cut..];
            widen(out, &mut cpl);
        }
        let word_chars = word.chars().count();
        let needs_space = !current.is_empty();
        let extra = if needs_space { 1 } else { 0 } + word_chars;
        if cur_chars + extra <= cpl {
            if needs_space {
                let _ = current.push(' ');
            }
            let _ = current.push_str(word);
            cur_chars += extra;
        } else {
            if !current.is_empty() {
                let _ = out.push(current.clone());
                current.clear();
                widen(out, &mut cpl);
            }
            let _ = current.push_str(word);
            cur_chars = word_chars;
        }
    }
    if !current.is_empty() {
        let _ = out.push(current);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn wrapped(text: &str, cpl: usize) -> std::vec::Vec<std::string::String> {
        let mut out = Lines::new();
        wrap_full(&mut out, text, cpl);
        out.iter().map(|l| l.as_str().into()).collect()
    }

    #[test]
    fn wraps_at_word_boundaries() {
        assert_eq!(wrapped("the cat sat on the mat", 10), ["the cat", "sat on the", "mat"]);
    }

    #[test]
    fn hyphenates_long_words_without_splitting_a_char() {
        assert_eq!(wrapped("ééééééé", 5), ["éééé-", "ééé"]);
    }
}
