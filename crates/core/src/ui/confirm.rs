//! Reusable yes/no confirmation dialog.
//!
//! A 120x40 framed box anchored at (4, 12) with an inner fill so it sits
//! cleanly on top of whatever the host scene is drawing. Body text wraps to
//! 14 chars wide with up to 3 lines visible at a time (vertical scroll
//! arrows appear when the message overflows).
//!
//! Controls: A confirms, B cancels, Up/Down scroll long messages.

use embedded_graphics::prelude::{Point, Size};
use heapless::String;

use crate::{
    input::{Button, Buttons},
    render::Renderer,
    t,
    ui::{scroll::draw_arrows, wrap},
};

const VISIBLE: usize = 3;
const WRAP_CHARS: usize = 14;
/// Bytes of text the dialog holds.
const TEXT_CAP: usize = 128;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ConfirmResult {
    /// No A/B yet. Caller keeps drawing the dialog.
    Pending,
    /// User pressed A. The dialog auto-closes; caller should run the action.
    Confirmed,
    /// User pressed B. The dialog auto-closes; caller should drop the action.
    Cancelled,
}

pub struct Confirm {
    text: String<TEXT_CAP>,
    scroll: usize,
    open: bool,
}

impl Confirm {
    pub const fn new() -> Self {
        Self {
            text: String::new(),
            scroll: 0,
            open: false,
        }
    }

    pub fn is_open(&self) -> bool {
        self.open
    }

    /// Show the dialog with `text` (word-wrapped to fit the box). Existing
    /// content is discarded.
    pub fn open(&mut self, text: &str) {
        self.close();
        let _ = self.text.push_str(&text[..text.floor_char_boundary(TEXT_CAP)]);
        self.open = true;
    }

    fn lines(&self) -> impl Iterator<Item = &str> {
        wrap::lines(&self.text, WRAP_CHARS)
    }

    /// Force-close the dialog without firing a result. Useful when the host
    /// scene needs to abort (e.g. on scene change).
    pub fn close(&mut self) {
        self.open = false;
        self.text.clear();
        self.scroll = 0;
    }

    pub fn handle_input(&mut self, buttons: &mut Buttons) -> ConfirmResult {
        if !self.open {
            return ConfirmResult::Pending;
        }
        if buttons.was_just_pressed(Button::A) {
            self.close();
            return ConfirmResult::Confirmed;
        }
        if buttons.was_just_pressed(Button::B) {
            self.close();
            return ConfirmResult::Cancelled;
        }
        let max_scroll = self.lines().count().saturating_sub(VISIBLE);
        if buttons.was_just_pressed(Button::Up) && self.scroll > 0 {
            self.scroll -= 1;
        }
        if buttons.was_just_pressed(Button::Down) && self.scroll < max_scroll {
            self.scroll += 1;
        }
        ConfirmResult::Pending
    }

    pub fn draw(&self, renderer: &mut Renderer) {
        if !self.open {
            return;
        }
        // Outer border + filled-off interior.
        renderer.fill_rect_off(Point::new(5, 13), Size::new(118, 38));
        renderer.draw_rect(Point::new(4, 12), Size::new(120, 40), false);

        let total = self.lines().count();
        let can_scroll = total > VISIBLE;
        let visible = total.min(VISIBLE);
        let y_start = if can_scroll {
            14
        } else {
            14 + (28 - visible as i32 * 8) / 2
        };

        for (i, line) in self.lines().skip(self.scroll).take(VISIBLE).enumerate() {
            renderer.draw_text(line, Point::new(8, y_start + i as i32 * 8));
        }
        draw_arrows(renderer, 116, (14, 32), self.scroll > 0, self.scroll + VISIBLE < total);

        renderer.draw_text(t!("[A]Yes [B]No"), Point::new(20, 42));
    }
}
