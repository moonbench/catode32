//! Credits scene, a scrollable acknowledgements page.
//!
//! Up/Down scroll (hold to keep scrolling), B or Menu2 returns to the last main scene. Paragraphs are
//! wrapped on-device at 18 chars per line inside a padded text column. The
//! title draws as an inverted bar, dividers as solid lines, and pre-formatted
//! text (the cat ASCII) passes through verbatim as `Raw` blocks.

use core::fmt::Write;

use embedded_graphics::prelude::{Point, Size};
use heapless::{String, Vec};

use crate::{
    assets::icons,
    context::GameContext,
    input::{Button, Buttons},
    render::{Renderer, SpriteOpts},
    scene::{Scene, SceneId},
    ui::repeat::HoldRepeat,
};

const LINE_H: i32 = 10;
/// 64 / LINE_H = 6 lines on screen at a time.
const VISIBLE: usize = 6;
/// Left edge of the text column.
const PAD_X: i32 = 4;
/// 18 chars x 6 px = 108 px, so the column spans x=4..111, clear of the
/// scroll arrows at x=119.
const CPL: usize = 18;
const CHAR_W: i32 = 6;
const COL_W: i32 = CPL as i32 * CHAR_W;
const LINE_CAP: usize = 24;
const LINES_CAP: usize = 128;

const YEAR: &str = "2026";

enum Block {
    /// Word-wrapped paragraph. Newlines inside are paragraph breaks (each
    /// wrapped independently).
    Paragraph(&'static str),
    /// Pre-formatted line(s), passed through verbatim. Split on '\n'.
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
    Text(String<LINE_CAP>),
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
        "This pet was inspired by my two wonderful cats. My sweet and very intelligent tortoiseshell girl, Bean, and her cute, rambunctious, black sister, Juno.",
    ),
    Block::Blank,
    Block::Paragraph(
        "I started to create the art for this project shortly after adopting Bean, and was finally inspired to make the toy into reality after adopting Juno.",
    ),
    Block::Blank,
    Block::Paragraph(
        "Their sweet personalities inspired the pet in this virtual toy. It wouldn't exist without them and their love.",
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
    Block::Raw("   |\\          /|"),
    Block::Raw("   | \\________/ |"),
    Block::Raw("   |            |"),
    Block::Raw("   |  /\\    /\\  |"),
    Block::Raw("   ==          =="),
    Block::Raw("    \\   ,__,   /"),
    Block::Raw("     \\________/"),
    Block::Blank,
    Block::Rule,
    Block::Blank,
];

pub struct CreditsScene {
    lines: Vec<Line, LINES_CAP>,
    scroll: usize,
    max_scroll: usize,
    repeat: HoldRepeat,
}

impl CreditsScene {
    pub fn new() -> Self {
        Self {
            lines: Vec::new(),
            scroll: 0,
            max_scroll: 0,
            repeat: HoldRepeat::new(),
        }
    }

    fn build(&mut self) {
        self.lines.clear();
        for block in BLOCKS {
            match block {
                Block::Paragraph(text) => wrap_paragraph(&mut self.lines, text, CPL),
                Block::Raw(text) => {
                    for raw in text.split('\n') {
                        push_truncated(&mut self.lines, raw);
                    }
                }
                Block::Title(text) => {
                    let _ = self.lines.push(Line::Title(*text));
                }
                Block::Rule => {
                    let _ = self.lines.push(Line::Rule);
                }
                Block::Blank => {
                    let _ = self.lines.push(Line::Text(String::new()));
                }
            }
            if self.lines.is_full() {
                break;
            }
        }

        // Footer: "Catode32 - YEAR" + "vX.Y.Z" from Cargo.
        let mut footer: String<LINE_CAP> = String::new();
        let _ = write!(&mut footer, "Catode32 - {YEAR}");
        let _ = self.lines.push(Line::Text(footer));
        let mut version: String<LINE_CAP> = String::new();
        let _ = write!(&mut version, "v{}", env!("CARGO_PKG_VERSION"));
        let _ = self.lines.push(Line::Text(version));

        self.max_scroll = self.lines.len().saturating_sub(VISIBLE);
    }
}

impl Scene for CreditsScene {
    fn enter(&mut self, _ctx: &mut GameContext) {
        self.scroll = 0;
        self.repeat.reset();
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
        if let Some(step) = self.repeat.poll(buttons, Button::Down, Button::Up, dt) {
            // dir is +1 for Up, which scrolls toward the top.
            if step.dir > 0 {
                self.scroll = self.scroll.saturating_sub(1);
            } else if self.scroll < self.max_scroll {
                self.scroll += 1;
            }
        }
        None
    }

    fn draw(&self, _ctx: &GameContext, renderer: &mut Renderer, _dt_ms: u64) {
        let total = self.lines.len();
        for i in 0..VISIBLE {
            let idx = self.scroll + i;
            if idx >= total {
                break;
            }
            let y = (i as i32) * LINE_H;
            match &self.lines[idx] {
                Line::Text(text) => renderer.draw_text(text.as_str(), Point::new(PAD_X, y)),
                Line::Title(text) => {
                    renderer.draw_rect(Point::new(0, y), Size::new(128, 11), true);
                    let w = text.chars().count() as i32 * CHAR_W;
                    renderer.draw_text_inverted(text, Point::new((128 - w) / 2, y + 1));
                }
                Line::Rule => renderer.draw_line(
                    Point::new(PAD_X, y + 4),
                    Point::new(PAD_X + COL_W - 1, y + 4),
                ),
            }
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

fn push_truncated(out: &mut Vec<Line, LINES_CAP>, text: &str) {
    let mut s: String<LINE_CAP> = String::new();
    for c in text.chars().take(LINE_CAP) {
        if s.push(c).is_err() {
            break;
        }
    }
    let _ = out.push(Line::Text(s));
}

/// Greedy word-wrap to `cpl` chars per line. Words longer than the line are
/// hyphenated by emitting `cpl - 1` chars followed by '-' and continuing.
fn wrap_paragraph(out: &mut Vec<Line, LINES_CAP>, text: &str, cpl: usize) {
    let cpl = cpl.min(LINE_CAP);
    let mut current: String<LINE_CAP> = String::new();
    for raw_word in text.split(' ') {
        let mut word = raw_word;
        while word.len() > cpl && cpl > 1 {
            if !current.is_empty() {
                let _ = out.push(Line::Text(current.clone()));
                current.clear();
            }
            let mut frag: String<LINE_CAP> = String::new();
            for c in word.chars().take(cpl - 1) {
                let _ = frag.push(c);
            }
            let _ = frag.push('-');
            let _ = out.push(Line::Text(frag));
            word = &word[cpl - 1..];
        }
        let needs_space = !current.is_empty();
        let extra = if needs_space { 1 } else { 0 } + word.len();
        if current.len() + extra <= cpl {
            if needs_space {
                let _ = current.push(' ');
            }
            let _ = current.push_str(word);
        } else {
            if !current.is_empty() {
                let _ = out.push(Line::Text(current.clone()));
                current.clear();
            }
            let _ = current.push_str(word);
        }
    }
    if !current.is_empty() {
        let _ = out.push(Line::Text(current));
    }
}
