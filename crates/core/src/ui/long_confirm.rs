//! A full-screen yes/no prompt for choices that need explaining. The text
//! scrolls, and A only confirms once the end of it is showing, so it can't
//! be waved through unread. For short questions use [`super::confirm`].
//!
//! Controls: Up/Down scroll a line (held to repeat), A confirms (at the end only), B cancels.

use embedded_graphics::prelude::{Point, Size};
use heapless::Vec;

use crate::{
    input::{Button, Buttons},
    render::Renderer,
    t,
    ui::{
        confirm::ConfirmResult,
        repeat::HoldRepeat,
        scrollbar::Scrollbar,
        wrap::{wrap, CHAR_W},
    },
};

const MAX_PARAGRAPHS: usize = 6;
const MAX_LINES: usize = 64;
/// Characters per line. No word in the text may be longer.
pub const CPL: usize = 19;
const VISIBLE: usize = 5;
const LINE_H: i32 = 9;
const TEXT_POS: Point = Point::new(4, 2);
const DIVIDER_Y: i32 = 49;
const FOOTER_Y: i32 = 52;

pub struct LongConfirm {
    /// Empty while closed.
    paragraphs: Vec<&'static str, MAX_PARAGRAPHS>,
    scroll: usize,
    repeat: HoldRepeat,
}

impl LongConfirm {
    pub const fn new() -> Self {
        Self { paragraphs: Vec::new(), scroll: 0, repeat: HoldRepeat::new() }
    }

    /// Show `paragraphs`, with a blank line between each.
    pub fn open(&mut self, paragraphs: impl IntoIterator<Item = &'static str>) {
        self.close();
        for p in paragraphs {
            let _ = self.paragraphs.push(p);
        }
    }

    pub fn is_open(&self) -> bool {
        !self.paragraphs.is_empty()
    }

    pub fn close(&mut self) {
        self.paragraphs.clear();
        self.scroll = 0;
        self.repeat.reset();
    }

    fn lines(&self) -> Vec<&'static str, MAX_LINES> {
        let mut lines = Vec::new();
        for (i, &p) in self.paragraphs.iter().enumerate() {
            if i > 0 {
                let _ = lines.push("");
            }
            for line in wrap::<MAX_LINES>(p, CPL) {
                let _ = lines.push(line);
            }
        }
        lines
    }

    /// Returns `Confirmed` or `Cancelled` once, closing the prompt.
    pub fn handle_input(&mut self, buttons: &mut Buttons, dt: f32) -> ConfirmResult {
        if !self.is_open() {
            return ConfirmResult::Pending;
        }
        let max_scroll = self.lines().len().saturating_sub(VISIBLE);
        if buttons.was_just_pressed(Button::B) {
            self.close();
            return ConfirmResult::Cancelled;
        }
        // Before scrolling, so A counts only if the end was already on screen.
        if buttons.was_just_pressed(Button::A) && self.scroll >= max_scroll {
            self.close();
            return ConfirmResult::Confirmed;
        }
        if let Some(step) = self.repeat.poll(buttons, Button::Down, Button::Up, dt) {
            // dir is +1 for Up, which scrolls toward the top.
            self.scroll = if step.dir > 0 {
                self.scroll.saturating_sub(1)
            } else {
                (self.scroll + 1).min(max_scroll)
            };
        }
        ConfirmResult::Pending
    }

    pub fn draw(&self, renderer: &mut Renderer) {
        if !self.is_open() {
            return;
        }
        renderer.fill_rect_off(Point::new(0, 0), Size::new(128, 64));
        renderer.draw_rect(Point::new(0, 0), Size::new(128, 64), false);

        let lines = self.lines();
        for (i, line) in lines.iter().skip(self.scroll).take(VISIBLE).enumerate() {
            renderer.draw_text(line, TEXT_POS + Point::new(0, i as i32 * LINE_H));
        }
        Scrollbar::new(123, 3, 44, 6).draw(renderer, lines.len(), VISIBLE, self.scroll);

        renderer.draw_rect(Point::new(0, DIVIDER_Y), Size::new(128, 1), true);
        let footer = if self.scroll + VISIBLE >= lines.len() {
            t!("[A]Yes [B]No")
        } else {
            t!("[Down]More [B]No")
        };
        let w = footer.chars().count() as i32 * CHAR_W;
        renderer.draw_text(footer, Point::new((128 - w) / 2, FOOTER_Y));
    }
}

impl Default for LongConfirm {
    fn default() -> Self {
        Self::new()
    }
}
