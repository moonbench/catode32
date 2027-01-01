use embedded_graphics::prelude::{Point, Size};
use heapless::String;

use crate::{
    render::{Renderer, CHAR_W},
    ui::{scroll::draw_arrows, wrap},
};

const LINE_HEIGHT: i32 = 10;
/// Bytes of text a popup holds. The longest, a pet's adoption profile and
/// the stat descriptions, are about half this.
const TEXT_CAP: usize = 512;

pub struct Popup {
    pub x: i32,
    pub y: i32,
    pub width: u32,
    pub height: u32,
    pub padding: i32,
    text: String<TEXT_CAP>,
    scroll_offset: usize,
    wrap: bool,
    center: bool,
}

impl Popup {
    pub fn new(x: i32, y: i32, width: u32, height: u32) -> Self {
        Self {
            x,
            y,
            width,
            height,
            padding: 4,
            text: String::new(),
            scroll_offset: 0,
            wrap: false,
            center: false,
        }
    }

    pub fn set_text(&mut self, text: &str, wrap: bool, center: bool) {
        self.wrap = wrap;
        self.center = center;
        self.scroll_offset = 0;
        self.text.clear();
        let _ = self.text.push_str(&text[..text.floor_char_boundary(TEXT_CAP)]);
    }

    fn lines(&self) -> impl Iterator<Item = &str> {
        let max = if self.wrap {
            ((self.width as i32 - self.padding * 2) / CHAR_W).max(1) as usize
        } else {
            usize::MAX
        };
        wrap::lines(&self.text, max)
    }

    pub fn scroll_up(&mut self) {
        if self.scroll_offset > 0 {
            self.scroll_offset -= 1;
        }
    }

    pub fn scroll_down(&mut self) {
        if self.scroll_offset < self.max_scroll() {
            self.scroll_offset += 1;
        }
    }

    pub fn visible_lines(&self) -> usize {
        let content_height = self.height as i32 - self.padding * 2;
        (content_height / LINE_HEIGHT).max(0) as usize
    }

    /// Show a short wrapped, centred message, in the middle of the screen and
    /// as tall as it needs.
    pub fn set_notice(&mut self, text: &str) {
        self.set_text(text, true, true);
        self.fit_height(24, 32);
    }

    /// Resize the box to show every line of the current text (never shorter
    /// than `min_height`), centred on `center_y` and kept on screen.
    pub fn fit_height(&mut self, min_height: u32, center_y: i32) {
        let needed = self.padding * 2 + self.lines().count() as i32 * LINE_HEIGHT;
        let height = needed.max(min_height as i32);
        self.height = height as u32;
        self.y = (center_y - height / 2).max(0);
    }

    pub fn can_scroll(&self) -> bool {
        self.max_scroll() > 0
    }

    pub fn max_scroll(&self) -> usize {
        self.lines().count().saturating_sub(self.visible_lines())
    }

    pub fn draw(&self, renderer: &mut Renderer, show_scroll_indicators: bool) {
        let (width, height) = (self.width as i32, self.height as i32);
        let corner = Point::new(self.x, self.y);
        renderer.fill_rect_off(corner, Size::new(self.width, self.height));
        renderer.draw_rect(corner, Size::new(self.width, self.height), false);

        for (i, line) in self.lines().skip(self.scroll_offset).take(self.visible_lines()).enumerate() {
            let y = self.y + self.padding + i as i32 * LINE_HEIGHT;
            if self.center {
                renderer.draw_text_centered(line, self.x + width / 2, y);
            } else {
                renderer.draw_text(line, Point::new(self.x + self.padding, y));
            }
        }

        if show_scroll_indicators {
            let (above, below) = (self.scroll_offset > 0, self.scroll_offset < self.max_scroll());
            draw_arrows(renderer, self.x + width - 12, (self.y + 2, self.y + height - 10), above, below);
        }
    }
}
