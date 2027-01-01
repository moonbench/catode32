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
    ui::{confirm::ConfirmResult, scroll::PageScroll, scrollbar::Scrollbar, wrap},
};

const MAX_PARAGRAPHS: usize = 6;
const MAX_LINES: usize = 64;
/// Characters per line.
pub const CPL: usize = 19;
const VISIBLE: usize = 5;
const LINE_H: i32 = 9;
const TEXT_POS: Point = Point::new(4, 2);
const DIVIDER_Y: i32 = 49;
const FOOTER_Y: i32 = 52;

pub struct LongConfirm {
    /// Empty while closed.
    paragraphs: Vec<&'static str, MAX_PARAGRAPHS>,
    scroll: PageScroll,
}

impl LongConfirm {
    pub const fn new() -> Self {
        Self { paragraphs: Vec::new(), scroll: PageScroll::new() }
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
        self.scroll.reset();
    }

    fn lines(&self) -> Vec<&'static str, MAX_LINES> {
        let mut lines = Vec::new();
        for (i, &p) in self.paragraphs.iter().enumerate() {
            if i > 0 {
                let _ = lines.push("");
            }
            for line in wrap::lines(p, CPL) {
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
        self.scroll.set_lines(self.lines().len(), VISIBLE);
        if buttons.was_just_pressed(Button::B) {
            self.close();
            return ConfirmResult::Cancelled;
        }
        // Before scrolling, so A counts only if the end was already on screen.
        if buttons.was_just_pressed(Button::A) && self.scroll.at_end() {
            self.close();
            return ConfirmResult::Confirmed;
        }
        self.scroll.update(buttons, dt);
        ConfirmResult::Pending
    }

    pub fn draw(&self, renderer: &mut Renderer) {
        if !self.is_open() {
            return;
        }
        renderer.fill_rect_off(Point::new(0, 0), Size::new(128, 64));
        renderer.draw_rect(Point::new(0, 0), Size::new(128, 64), false);

        let lines = self.lines();
        let scroll = self.scroll.at();
        for (i, line) in lines.iter().skip(scroll).take(VISIBLE).enumerate() {
            renderer.draw_text(line, TEXT_POS + Point::new(0, i as i32 * LINE_H));
        }
        Scrollbar::new(123, 3, 44, 6).draw(renderer, lines.len(), VISIBLE, scroll);

        renderer.draw_rect(Point::new(0, DIVIDER_Y), Size::new(128, 1), true);
        let footer = if scroll + VISIBLE >= lines.len() {
            t!("[A]Yes [B]No")
        } else {
            t!("[Down]More [B]No")
        };
        renderer.draw_text_centered(footer, 64, FOOTER_Y);
    }
}

impl Default for LongConfirm {
    fn default() -> Self {
        Self::new()
    }
}
