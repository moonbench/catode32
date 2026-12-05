//! Unit converter tool, over the tables in [`crate::units`].
//!
//! Layout (128x64), five 13px rows:
//!   y=0   category, with a rule under it   (row 0)
//!   y=13  unit converted from              (row 1)
//!   y=26  value                            (row 2)
//!   y=39  unit converted to                (row 3)
//!   y=52  = result
//!
//! Up/Down picks a row and Left/Right changes it: the category, either
//! unit, or the value (held, it speeds up). A on the value opens a number
//! pad to type an exact one; A on a unit swaps the two units. Each
//! category keeps its own units and value while you flip between them.
//! Menu 2 opens the options (Exit), from the number pad too.

use embedded_graphics::prelude::{Point, Size};
use heapless::{String, Vec};

use crate::{
    context::GameContext,
    input::{Button, Buttons},
    render::Renderer,
    scene::{Scene, SceneId},
    scenes::tool,
    ui::{
        menu::{Menu, MenuItem, MenuResult},
        repeat::HoldRepeat,
    },
    units::{digit_char, Category, Kind, CATEGORIES, MAX_TEXT},
};

const ROWS: usize = 4;
const VALUE_ROW: usize = 2;
const ROW_H: i32 = 13;
const BAR_H: u32 = 12;
const RESULT_Y: i32 = 52;
const CHAR_W: i32 = 6;
const SMALL_W: i32 = 4;
const LINE_CHARS: usize = 21;
/// Widest text that leaves room for the `<` `>` hints.
const ARROW_ROOM: i32 = 112;

/// Held Left/Right steps by 1, then by 10 and 100 the longer it's held.
const FAST_AFTER: f32 = 2.0;
const FASTER_AFTER: f32 = 4.0;

/// Keys sit centred in the space below the typed value.
const PAD_AREA_TOP: i32 = 26;
const PAD_ROW_H: i32 = 12;
const PAD_MAX_KEYS: usize = 18;
const PAD_MAX_COLS: usize = 7;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum PadKey {
    Digit(u32),
    Dot,
    Sign,
    Del,
    Ok,
}

impl PadKey {
    fn label(self) -> &'static str {
        const DIGITS: [&str; 16] =
            ["0", "1", "2", "3", "4", "5", "6", "7", "8", "9", "A", "B", "C", "D", "E", "F"];
        match self {
            PadKey::Digit(d) => DIGITS[d as usize & 15],
            PadKey::Dot => ".",
            PadKey::Sign => "±",
            PadKey::Del => "<-",
            PadKey::Ok => "OK",
        }
    }
}

/// The pad for typing in `unit`: its digits, a point and sign for
/// decimal values, then delete and OK.
pub fn pad_keys(cat: &Category, unit: usize) -> Vec<PadKey, PAD_MAX_KEYS> {
    let mut keys = Vec::new();
    for d in 0..cat.digits(unit) {
        let _ = keys.push(PadKey::Digit(d));
    }
    if cat.kind != Kind::Base {
        let _ = keys.push(PadKey::Dot);
        let _ = keys.push(PadKey::Sign);
    }
    let _ = keys.push(PadKey::Del);
    let _ = keys.push(PadKey::Ok);
    keys
}

/// Columns that fill the pad's rows exactly (every pad's key count has a
/// divisor between 4 and 7).
pub fn pad_cols(keys: usize) -> usize {
    (1..=PAD_MAX_COLS).rev().find(|c| keys % c == 0).unwrap_or(1)
}

/// What the player is typing on the number pad.
pub struct Entry {
    pub text: String<MAX_TEXT>,
    max: usize,
}

impl Entry {
    pub fn new(max: usize) -> Self {
        Self { text: String::new(), max: max.min(MAX_TEXT) }
    }

    pub fn press(&mut self, key: PadKey) {
        let digits = self.text.chars().filter(|c| c.is_ascii_alphanumeric()).count();
        match key {
            PadKey::Digit(d) => {
                if digits < self.max {
                    let _ = self.text.push(digit_char(d));
                }
            }
            PadKey::Dot => {
                if !self.text.contains('.') {
                    if digits == 0 {
                        let _ = self.text.push('0');
                    }
                    let _ = self.text.push('.');
                }
            }
            PadKey::Sign => {
                let mut s: String<MAX_TEXT> = String::new();
                match self.text.strip_prefix('-') {
                    Some(rest) => {
                        let _ = s.push_str(rest);
                    }
                    None => {
                        let _ = s.push('-');
                        let _ = s.push_str(&self.text);
                    }
                }
                self.text = s;
            }
            PadKey::Del => {
                self.text.pop();
            }
            PadKey::Ok => {}
        }
    }
}

struct Pad {
    entry: Entry,
    keys: Vec<PadKey, PAD_MAX_KEYS>,
    key: usize,
}

#[derive(Clone, Copy)]
struct Slot {
    from: usize,
    to: usize,
    value: f64,
}

#[derive(Clone, Copy)]
enum ConverterAction {
    Exit,
}

const OPTIONS_ITEMS: &[MenuItem<ConverterAction>] = &[tool::exit_item(ConverterAction::Exit)];

pub struct ConverterScene {
    cat: usize,
    slots: [Slot; CATEGORIES.len()],
    row: usize,
    repeat: HoldRepeat,
    pad: Option<Pad>,
    options_menu: Menu<ConverterAction>,
    menu_active: bool,
}

impl Default for ConverterScene {
    fn default() -> Self {
        Self::new()
    }
}

impl ConverterScene {
    pub fn new() -> Self {
        let mut slots = [Slot { from: 0, to: 0, value: 0.0 }; CATEGORIES.len()];
        for (slot, cat) in slots.iter_mut().zip(CATEGORIES) {
            *slot = Slot { from: cat.from as usize, to: cat.to as usize, value: cat.value };
        }
        Self {
            cat: 0,
            slots,
            row: 0,
            repeat: HoldRepeat::new(),
            pad: None,
            options_menu: Menu::new(OPTIONS_ITEMS),
            menu_active: false,
        }
    }

    fn handle_menu(&mut self, ctx: &mut GameContext, buttons: &mut Buttons) -> Option<SceneId> {
        match self.options_menu.handle_input(buttons, false) {
            MenuResult::Continue => {}
            MenuResult::Closed => self.menu_active = false,
            MenuResult::Action(ConverterAction::Exit) => {
                self.menu_active = false;
                return Some(tool::exit_scene(ctx));
            }
        }
        None
    }

    fn category(&self) -> &'static Category {
        &CATEGORIES[self.cat]
    }

    fn slot(&mut self) -> &mut Slot {
        &mut self.slots[self.cat]
    }

    /// The selected value as text, in the unit it's typed in.
    pub fn value_text(&self) -> String<MAX_TEXT> {
        let s = self.slots[self.cat];
        self.category().format(s.from, s.value)
    }

    /// The converted answer as text.
    pub fn result_text(&self) -> String<MAX_TEXT> {
        let s = self.slots[self.cat];
        let cat = self.category();
        cat.format(s.to, cat.convert(s.from, s.to, s.value))
    }

    fn open_pad(&mut self) {
        let cat = self.category();
        let from = self.slots[self.cat].from;
        let keys = pad_keys(cat, from);
        let key = 1.min(keys.len() - 1);
        self.pad = Some(Pad { entry: Entry::new(cat.max_entry(from)), keys, key });
    }

    /// Take the typed value if `accept` and it parses; the pad closes
    /// either way.
    fn close_pad(&mut self, accept: bool) {
        if let Some(pad) = self.pad.take() {
            if accept {
                let cat = self.category();
                let from = self.slots[self.cat].from;
                if let Some(v) = cat.parse(from, &pad.entry.text) {
                    self.slot().value = cat.normalise(v);
                }
            }
        }
    }

    fn update_pad(&mut self, buttons: &mut Buttons) {
        let Some(pad) = self.pad.as_mut() else { return };
        let n = pad.keys.len();
        let cols = pad_cols(n);
        let rows = n / cols;
        let (mut r, mut c) = (pad.key / cols, pad.key % cols);
        if buttons.was_just_pressed(Button::Left) {
            c = (c + cols - 1) % cols;
        }
        if buttons.was_just_pressed(Button::Right) {
            c = (c + 1) % cols;
        }
        if buttons.was_just_pressed(Button::Up) {
            r = (r + rows - 1) % rows;
        }
        if buttons.was_just_pressed(Button::Down) {
            r = (r + 1) % rows;
        }
        pad.key = r * cols + c;

        // B deletes, and backs out once there's nothing left to delete.
        let mut close = None;
        if buttons.was_just_pressed(Button::B) {
            if pad.entry.text.is_empty() {
                close = Some(false);
            } else {
                pad.entry.press(PadKey::Del);
            }
        } else if buttons.was_just_pressed(Button::A) {
            match pad.keys[pad.key] {
                PadKey::Ok => close = Some(true),
                key => pad.entry.press(key),
            }
        }
        if let Some(accept) = close {
            self.close_pad(accept);
        }
    }

    fn change(&mut self, dir: i32) {
        let cat = self.category();
        let n = cat.units.len();
        let turn = |i: usize, len: usize| (i as i32 + dir).rem_euclid(len as i32) as usize;
        match self.row {
            0 => {
                self.cat = turn(self.cat, CATEGORIES.len());
            }
            1 => {
                let s = self.slot();
                s.from = turn(s.from, n);
            }
            _ => {
                let s = self.slot();
                s.to = turn(s.to, n);
            }
        }
    }

    fn draw_pad(&self, r: &mut Renderer, pad: &Pad) {
        let cat = self.category();
        let unit = &cat.units[self.slots[self.cat].from];
        r.draw_rect(Point::new(0, 0), Size::new(128, BAR_H - 1), true);
        draw_centred(r, unit.name, 1, true);

        let mut shown: String<{ MAX_TEXT + 1 }> = String::new();
        let _ = shown.push_str(&pad.entry.text);
        let _ = shown.push('_');
        let len = shown.chars().count() as i32;
        if len <= LINE_CHARS as i32 {
            r.draw_text(&shown, Point::new(127 - len * CHAR_W, 14));
        } else {
            r.draw_text_small(&shown, Point::new(128 - len * SMALL_W, 16));
        }

        let cols = pad_cols(pad.keys.len());
        let w = 128 / cols as i32;
        let left = (128 - w * cols as i32) / 2;
        let rows = (pad.keys.len() / cols) as i32;
        let top = PAD_AREA_TOP + (64 - PAD_AREA_TOP - rows * PAD_ROW_H) / 2;
        for (i, key) in pad.keys.iter().enumerate() {
            let x = left + (i % cols) as i32 * w;
            let y = top + (i / cols) as i32 * PAD_ROW_H;
            let label = key.label();
            let p = Point::new(x + (w - label.chars().count() as i32 * CHAR_W) / 2, y + 1);
            if i == pad.key {
                r.draw_rect(Point::new(x + 1, y), Size::new(w as u32 - 2, PAD_ROW_H as u32 - 1), true);
                r.draw_text_inverted(label, p);
            } else {
                r.draw_text(label, p);
            }
        }
    }
}

/// `text` then ` sym`, when there is a symbol.
fn with_symbol(prefix: &str, text: &str, sym: &str) -> String<48> {
    let mut s = String::new();
    let _ = s.push_str(prefix);
    let _ = s.push_str(text);
    if !sym.is_empty() {
        let _ = s.push(' ');
        let _ = s.push_str(sym);
    }
    s
}

/// Centre `text` on the row at `y`; long text drops to the small font.
/// Returns the text's width.
fn draw_centred(r: &mut Renderer, text: &str, y: i32, inverted: bool) -> i32 {
    let len = text.chars().count() as i32;
    if len <= LINE_CHARS as i32 {
        let w = len * CHAR_W;
        let p = Point::new((128 - w) / 2, y);
        if inverted {
            r.draw_text_inverted(text, p);
        } else {
            r.draw_text(text, p);
        }
        w
    } else {
        let w = len * SMALL_W;
        let p = Point::new((128 - w) / 2, y + 2);
        if inverted {
            r.draw_text_small_inverted(text, p);
        } else {
            r.draw_text_small(text, p);
        }
        w
    }
}

impl Scene for ConverterScene {
    fn update(&mut self, ctx: &mut GameContext, buttons: &mut Buttons, dt: f32) -> Option<SceneId> {
        if self.menu_active {
            return self.handle_menu(ctx, buttons);
        }
        if buttons.was_just_pressed(Button::Menu2) {
            self.menu_active = true;
            self.options_menu.reset_to(OPTIONS_ITEMS);
            self.repeat.reset();
            return None;
        }
        if self.pad.is_some() {
            self.update_pad(buttons);
            return None;
        }

        if buttons.was_just_pressed(Button::Up) {
            self.row = (self.row + ROWS - 1) % ROWS;
            self.repeat.reset();
        }
        if buttons.was_just_pressed(Button::Down) {
            self.row = (self.row + 1) % ROWS;
            self.repeat.reset();
        }

        if self.row == VALUE_ROW {
            if let Some(step) = self.repeat.poll(buttons, Button::Left, Button::Right, dt) {
                let size = if step.held >= FASTER_AFTER {
                    100.0
                } else if step.held >= FAST_AFTER {
                    10.0
                } else {
                    1.0
                };
                let cat = self.category();
                let s = self.slot();
                s.value = cat.step(s.value, step.dir as f64 * size);
            }
            if buttons.was_just_pressed(Button::A) {
                self.open_pad();
            }
        } else {
            if buttons.was_just_pressed(Button::Left) {
                self.change(-1);
            }
            if buttons.was_just_pressed(Button::Right) {
                self.change(1);
            }
            if self.row != 0 && buttons.was_just_pressed(Button::A) {
                let s = self.slot();
                core::mem::swap(&mut s.from, &mut s.to);
            }
        }
        None
    }

    fn draw(&self, _ctx: &GameContext, r: &mut Renderer, _dt_ms: u64) {
        if self.menu_active {
            self.options_menu.draw(r);
            return;
        }
        if let Some(pad) = self.pad.as_ref() {
            self.draw_pad(r, pad);
            return;
        }

        let cat = self.category();
        let s = self.slots[self.cat];
        let from = &cat.units[s.from];
        let to = &cat.units[s.to];
        let value = with_symbol("", &self.value_text(), from.sym);

        for row in 0..ROWS {
            let y = row as i32 * ROW_H;
            let text = match row {
                0 => cat.name,
                1 => from.name,
                2 => value.as_str(),
                _ => to.name,
            };
            let selected = row == self.row;
            if selected {
                r.draw_rect(Point::new(0, y), Size::new(128, BAR_H), true);
            }
            let w = draw_centred(r, text, y + 1, selected);
            if selected && w <= ARROW_ROOM {
                r.draw_text_inverted("<", Point::new(1, y + 1));
                r.draw_text_inverted(">", Point::new(122, y + 1));
            }
        }
        r.draw_line(Point::new(0, BAR_H as i32), Point::new(127, BAR_H as i32));

        let result = with_symbol("= ", &self.result_text(), to.sym);
        draw_centred(r, &result, RESULT_Y + 1, false);
    }
}
