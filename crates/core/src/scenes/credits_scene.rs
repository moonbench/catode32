//! Credits scene, a scrollable acknowledgements page.
//!
//! Up/Down scroll (hold to keep scrolling), B or Menu2 returns to the last main scene. Paragraphs are
//! wrapped on-device at 18 chars per line inside a padded text column. The
//! title draws as an inverted bar, dividers as solid lines, and pre-formatted
//! text (the cat ASCII) passes through verbatim as `Raw` blocks.

use embedded_graphics::prelude::{Point, Size};
use heapless::Vec;

use crate::{
    context::GameContext,
    input::{Button, Buttons},
    render::{text_width, Renderer, CHAR_W},
    scene::{Scene, SceneId},
    ui::{scroll::PageScroll, wrap},
};

const LINE_H: i32 = 10;
/// 64 / LINE_H = 6 lines on screen at a time.
const VISIBLE: usize = 6;
/// Left edge of the text column.
const PAD_X: i32 = 4;
/// 18 chars x 6 px = 108 px, so the column spans x=4..111, clear of the
/// scroll arrows at x=119.
const CPL: usize = 18;
const COL_W: i32 = CPL as i32 * CHAR_W;
const LINES_CAP: usize = 128;

enum Block {
    /// Word-wrapped paragraph.
    Paragraph(&'static str),
    /// Pre-formatted line, passed through verbatim.
    Raw(&'static str),
    /// Inverted full-width title bar with centred text.
    Title(&'static str),
    /// Solid horizontal divider across the text column.
    Rule,
    /// One blank spacer line.
    Blank,
}

/// One 10 px row of the built page.
enum Line {
    Text(&'static str),
    Title(&'static str),
    Rule,
}

const BLOCKS: &[Block] = &[
    Block::Title("Catode32"),
    Block::Blank,
    Block::Paragraph("Thank you for playing with this virtual pet!"),
    Block::Rule,
    Block::Blank,
    Block::Paragraph("Code & Design:"),
    Block::Paragraph("Moonbench"),
    Block::Rule,
    Block::Blank,
    Block::Paragraph(
        "This pet was inspired by my two wonderful cats. My sweet, very intelligent, wonderful tortoiseshell girl, Bean, and her cute, rambunctious, love-filled black sister, Juno.",
    ),
    Block::Blank,
    Block::Paragraph(
        "I started to create the art for this project shortly after adopting Bean, and was finally inspired to make the toy into reality after adopting Juno.",
    ),
    Block::Blank,
    Block::Paragraph(
        "Their sweet personalities inspired the pet in this virtual toy. It wouldn't exist without them.",
    ),
    Block::Blank,
    Block::Rule,
    Block::Blank,
    Block::Paragraph(
        "I want to give thanks to my friends and family who helped test this and who provided their encouragment and support.",
    ),
    Block::Rule,
    Block::Blank,
    Block::Paragraph(
        "I also want to give thanks to the open-source community for the projects that this was built upon.",
    ),
    Block::Blank,
    Block::Paragraph(
        "In that spirit, the source code for this pet is available. Just search for \"catode32\".",
    ),
    Block::Rule,
    Block::Blank,
    Block::Paragraph(
        "If you have the time and space, then I hope you will consider adopting a real pet from your local animal shelter, and give them lots of love too!",
    ),
    Block::Rule,
    Block::Blank,
    Block::Blank,
    Block::Raw("  |\\          /|"),
    Block::Raw("  | \\________/ |"),
    Block::Raw("  |            |"),
    Block::Raw("  |  /\\    /\\  |"),
    Block::Raw(" ===          ==="),
    Block::Raw("   \\   ,__,   /"),
    Block::Raw("    \\________/"),
    Block::Blank,
    Block::Rule,
    Block::Blank,
    Block::Raw("Catode32 - 2026"),
    Block::Raw(concat!("v", env!("CARGO_PKG_VERSION"))),
];

pub struct CreditsScene {
    lines: Vec<Line, LINES_CAP>,
    scroll: PageScroll,
}

impl CreditsScene {
    pub fn new() -> Self {
        Self {
            lines: Vec::new(),
            scroll: PageScroll::new(),
        }
    }

    fn push(&mut self, line: Line) {
        let _ = self.lines.push(line);
    }

    fn build(&mut self) {
        self.lines.clear();
        for block in BLOCKS {
            match *block {
                Block::Paragraph(text) => {
                    for line in wrap::lines(text, CPL) {
                        self.push(Line::Text(line));
                    }
                }
                Block::Raw(text) => self.push(Line::Text(text)),
                Block::Title(text) => self.push(Line::Title(text)),
                Block::Rule => self.push(Line::Rule),
                Block::Blank => self.push(Line::Text("")),
            }
        }
        self.scroll.set_lines(self.lines.len(), VISIBLE);
    }
}

impl Scene for CreditsScene {
    fn enter(&mut self, _ctx: &mut GameContext) {
        self.scroll.reset();
        self.build();
    }

    fn update(
        &mut self,
        ctx: &mut GameContext,
        buttons: &mut Buttons,
        dt: f32,
    ) -> Option<SceneId> {
        if buttons.was_just_pressed(Button::B) || buttons.was_just_pressed(Button::Menu2) {
            return Some(ctx.last_main_scene);
        }
        self.scroll.update(buttons, dt);
        None
    }

    fn draw(&self, _ctx: &GameContext, renderer: &mut Renderer, _dt_ms: u64) {
        for (i, line) in self.lines.iter().skip(self.scroll.at()).take(VISIBLE).enumerate() {
            let y = i as i32 * LINE_H;
            match line {
                Line::Text(text) => renderer.draw_text(text, Point::new(PAD_X, y)),
                Line::Title(text) => {
                    renderer.draw_rect(Point::new(0, y), Size::new(128, 11), true);
                    renderer.draw_text_inverted(text, Point::new(64 - text_width(text) / 2, y + 1));
                }
                Line::Rule => renderer.draw_line(
                    Point::new(PAD_X, y + 4),
                    Point::new(PAD_X + COL_W - 1, y + 4),
                ),
            }
        }
        self.scroll.draw_arrows(renderer);
    }
}
