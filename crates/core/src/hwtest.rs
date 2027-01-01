//! Hardware test: one screen that checks the display, every button and the
//! LED, for a freshly soldered board.
//!
//! Two ways in:
//!
//! - Hold A+B+Left+Right while the board powers on or resets. The firmware
//!   runs [`Standalone`] instead of the game: no save is loaded or written
//!   and no radio comes up, so it is safe on a board that already has a
//!   cat. Hold Menu1+Menu2 for 3 s to reset into a normal boot, or cut the
//!   power. A wake from hibernation never opens it.
//! - Debug > Hardware test, in builds with the Debug menu
//!   (`scenes::debug_hwtest_scene`).
//!
//! The screen draws the buttons in the board's layout. A button is dotted
//! until it has been pressed (released, then pressed: a button stuck low
//! never counts), solid once it has, and filled while held. Behind them a
//! band sweeps down the rows, then across the columns, then the whole
//! panel lights and goes dark, to show dead or stuck pixels and lines. The
//! LED runs through a pattern for its kind: red, green, blue, white, a fade
//! and a hue wheel in colour; a fade on a single-colour LED.

use embedded_graphics::prelude::{Point, Size};

use crate::{
    board::{DISPLAY_HEIGHT, DISPLAY_WIDTH},
    input::{Button, Buttons},
    led::{Led, LedLatch},
    platform::{
        analog::Analog,
        persist,
        time::{Duration, Instant},
    },
    render::{small_text_width, Renderer},
};

const fn bit(button: Button) -> u8 {
    1 << button as u8
}

/// Held while the board starts to open the test.
const BOOT_COMBO: u8 = bit(Button::A) | bit(Button::B) | bit(Button::Left) | bit(Button::Right);
/// Held for [`EXIT_HOLD_MS`] to leave.
const EXIT_COMBO: u8 = bit(Button::Menu1) | bit(Button::Menu2);
const EXIT_HOLD_MS: u32 = 3000;
const ALL_BUTTONS: u8 = 0xFF;

/// How often the battery voltage is re-read.
const BATTERY_EVERY_MS: u32 = 1000;

const W: i32 = DISPLAY_WIDTH as i32;
const H: i32 = DISPLAY_HEIGHT as i32;

/// Thickness of the sweeping band, and how far it moves each frame, so
/// every row and column is lit on some frame.
const BAND: i32 = 2;
const ROW_FRAMES: u32 = (H / BAND) as u32;
const COL_FRAMES: u32 = (W / BAND) as u32;
const FLASH_FRAMES: u32 = 6;
const SWEEP_FRAMES: u32 = ROW_FRAMES + COL_FRAMES + 2 * FLASH_FRAMES;

/// Whether the board is starting with A+B+Left+Right held. Call once, right
/// after the buttons are set up. Busy-waits ~50 µs for the pull-ups to
/// settle (the scheduler isn't running yet), then needs two matching reads.
pub fn boot_requested(buttons: &Buttons) -> bool {
    if persist::woke_from_deep_sleep() {
        return false;
    }
    let settle = Instant::now();
    while settle.elapsed() < Duration::from_micros(50) {}
    let held = |b: &Buttons| b.pressed_mask() & BOOT_COMBO == BOOT_COMBO;
    held(buttons) && held(buttons)
}

/// What [`HwTest::update`] asks of its caller.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Outcome {
    Continue,
    /// Menu1+Menu2 were held long enough: leave the test.
    Exit,
}

pub struct HwTest {
    /// Buttons down this frame.
    held: u8,
    /// Buttons seen going from released to pressed.
    seen: u8,
    /// Frame counter for the pixel sweep.
    frame: u32,
    /// Position in the LED pattern.
    led_ms: u32,
    led_latch: LedLatch,
    exit_ms: u32,
    battery_mv: Option<u16>,
    /// Counts down to the next battery read.
    battery_ms: u32,
}

impl HwTest {
    /// Starts as if every button were held, so one already down (the boot
    /// combo, the button that opened the Debug menu item) has to be let go
    /// and pressed again to count.
    pub fn new() -> Self {
        Self {
            held: ALL_BUTTONS,
            seen: 0,
            frame: 0,
            led_ms: 0,
            led_latch: LedLatch::new(),
            exit_ms: 0,
            battery_mv: None,
            battery_ms: 0,
        }
    }

    /// One frame. `radio_on` says whether a radio is up (it shares the
    /// ADC with the battery reading on some chips).
    pub fn update(
        &mut self,
        buttons: &Buttons,
        led: &mut Led,
        analog: Option<&mut Analog>,
        radio_on: bool,
        dt_ms: u32,
    ) -> Outcome {
        let now = buttons.pressed_mask();
        self.seen |= now & !self.held;
        self.held = now;

        self.frame = (self.frame + 1) % SWEEP_FRAMES;

        self.led_ms = (self.led_ms + dt_ms) % led_pattern::CYCLE_MS;
        self.led_latch.show(led, led_pattern::at(self.led_ms).0);

        if self.battery_ms == 0 {
            self.battery_mv = analog.and_then(|a| a.battery_mv(radio_on));
            self.battery_ms = BATTERY_EVERY_MS;
        }
        self.battery_ms = self.battery_ms.saturating_sub(dt_ms);

        if now & EXIT_COMBO == EXIT_COMBO {
            self.exit_ms += dt_ms;
            if self.exit_ms >= EXIT_HOLD_MS {
                return Outcome::Exit;
            }
        } else {
            self.exit_ms = 0;
        }
        Outcome::Continue
    }

    /// Turn the LED off on the way out.
    pub fn finish(&mut self, led: &mut Led) {
        self.led_latch.forget();
        self.led_latch.off(led);
    }

    pub fn draw(&self, r: &mut Renderer) {
        r.clear();
        if !self.draw_sweep(r) {
            return;
        }
        self.draw_status(r);
        for &(button, shape) in &WIDGETS {
            let state = if self.held & bit(button) != 0 {
                Look::Held
            } else if self.seen & bit(button) != 0 {
                Look::Seen
            } else {
                Look::Untested
            };
            shape.draw(r, button, state);
        }
    }

    /// Draw this frame's band. Returns false during the full-screen
    /// flashes, which cover everything.
    fn draw_sweep(&self, r: &mut Renderer) -> bool {
        let f = self.frame;
        if f < ROW_FRAMES {
            r.draw_rect(Point::new(0, f as i32 * BAND), Size::new(W as u32, BAND as u32), true);
        } else if f < ROW_FRAMES + COL_FRAMES {
            let x = (f - ROW_FRAMES) as i32 * BAND;
            r.draw_rect(Point::new(x, 0), Size::new(BAND as u32, H as u32), true);
        } else if f < ROW_FRAMES + COL_FRAMES + FLASH_FRAMES {
            r.draw_rect(Point::zero(), Size::new(W as u32, H as u32), true);
            return false;
        } else {
            return false;
        }
        true
    }

    /// The text at the top left: title, key count, LED step, battery and
    /// the exit hint (or its progress bar). Each line is cleared just
    /// behind itself, so the sweep shows around it.
    fn draw_status(&self, r: &mut Renderer) {
        use core::fmt::Write as _;

        text(r, "HW TEST", Point::new(1, 0), false);

        let mut keys: heapless::String<12> = heapless::String::new();
        let count = self.seen.count_ones();
        if count == 8 {
            let _ = keys.push_str("KEYS OK");
        } else {
            let _ = write!(keys, "KEYS {}/8", count);
        }
        text(r, &keys, Point::new(48, 2), true);

        let mut led: heapless::String<16> = heapless::String::new();
        let _ = write!(led, "LED {}", led_pattern::at(self.led_ms).1);
        text(r, &led, Point::new(1, 11), true);

        if let Some(mv) = self.battery_mv {
            let mut bat: heapless::String<8> = heapless::String::new();
            let _ = write!(bat, "{}.{:02}V", mv / 1000, (mv % 1000) / 10);
            text(r, &bat, Point::new(60, 11), true);
        }

        if self.exit_ms == 0 {
            text(r, "HOLD M1+M2: EXIT", Point::new(1, 18), true);
        } else {
            let width = 62;
            let fill = self.exit_ms.min(EXIT_HOLD_MS) * width / EXIT_HOLD_MS;
            r.fill_rect_off(Point::new(0, 17), Size::new(width + 2, 7));
            r.draw_rect(Point::new(1, 18), Size::new(width, 5), false);
            r.draw_rect(Point::new(1, 18), Size::new(fill, 5), true);
        }
    }
}

/// `s` at `at` on a cleared 1-px margin, in the 4x6 font if `small`, else
/// the 6x10 one.
fn text(r: &mut Renderer, s: &str, at: Point, small: bool) {
    let (w, h) = if small { (4, 6) } else { (6, 10) };
    let len = s.chars().count() as u32;
    r.fill_rect_off(at - Point::new(1, 1), Size::new(len * w + 1, h + 1));
    if small {
        r.draw_text_small(s, at);
    } else {
        r.draw_text(s, at);
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Look {
    /// Not pressed yet: dotted outline.
    Untested,
    /// Pressed at some point: solid outline.
    Seen,
    /// Down right now: filled.
    Held,
}

#[derive(Clone, Copy)]
enum Shape {
    /// A d-pad key: a square with an arrow.
    Arrow { x: i32, y: i32 },
    /// A or B: a circle with its letter.
    Round { cx: i32, cy: i32 },
    /// Menu1 or Menu2: a wide box with its name.
    Wide { x: i32, y: i32, label: &'static str },
}

const KEY: i32 = 13;
const ROUND_R: i32 = 9;
const WIDE_W: i32 = 37;
const WIDE_H: i32 = 11;

/// Laid out like the board: d-pad bottom left, A and B bottom right,
/// the menu buttons stacked top right.
const WIDGETS: [(Button, Shape); 8] = [
    (Button::Up, Shape::Arrow { x: 21, y: 24 }),
    (Button::Left, Shape::Arrow { x: 8, y: 37 }),
    (Button::Right, Shape::Arrow { x: 34, y: 37 }),
    (Button::Down, Shape::Arrow { x: 21, y: 50 }),
    (Button::A, Shape::Round { cx: 113, cy: 37 }),
    (Button::B, Shape::Round { cx: 94, cy: 50 }),
    (Button::Menu1, Shape::Wide { x: 89, y: 0, label: "MENU 1" }),
    (Button::Menu2, Shape::Wide { x: 89, y: 13, label: "MENU 2" }),
];

impl Shape {
    fn draw(self, r: &mut Renderer, button: Button, look: Look) {
        let ink = look != Look::Held;
        match self {
            Shape::Arrow { x, y } => {
                box_shape(r, x, y, KEY, KEY, look);
                arrow(r, Point::new(x + KEY / 2, y + KEY / 2), button, ink);
            }
            Shape::Round { cx, cy } => {
                let c = Point::new(cx, cy);
                r.draw_circle_filled_color(c, ROUND_R + 1, false);
                match look {
                    Look::Held => r.draw_circle_filled(c, ROUND_R),
                    Look::Seen => r.draw_circle_outline(c, ROUND_R),
                    Look::Untested => dotted_circle(r, c, ROUND_R),
                }
                let label = if button == Button::A { "A" } else { "B" };
                let at = Point::new(cx - 2, cy - 4);
                if ink {
                    r.draw_text(label, at);
                } else {
                    r.draw_text_inverted(label, at);
                }
            }
            Shape::Wide { x, y, label } => {
                box_shape(r, x, y, WIDE_W, WIDE_H, look);
                let at = Point::new(x + (WIDE_W - small_text_width(label)) / 2 + 1, y + 3);
                if ink {
                    r.draw_text_small(label, at);
                } else {
                    r.draw_text_small_inverted(label, at);
                }
            }
        }
    }
}

/// A `w`×`h` box at (`x`, `y`) on a cleared margin, drawn for `look`.
fn box_shape(r: &mut Renderer, x: i32, y: i32, w: i32, h: i32, look: Look) {
    r.fill_rect_off(Point::new(x - 1, y - 1), Size::new(w as u32 + 2, h as u32 + 2));
    match look {
        Look::Held => r.draw_rect(Point::new(x, y), Size::new(w as u32, h as u32), true),
        Look::Seen => r.draw_rect(Point::new(x, y), Size::new(w as u32, h as u32), false),
        Look::Untested => {
            for i in 0..w {
                if i % 2 == 0 {
                    r.draw_pixel(Point::new(x + i, y), true);
                    r.draw_pixel(Point::new(x + w - 1 - i, y + h - 1), true);
                }
            }
            for j in 0..h {
                if j % 2 == 0 {
                    r.draw_pixel(Point::new(x, y + h - 1 - j), true);
                    r.draw_pixel(Point::new(x + w - 1, y + j), true);
                }
            }
        }
    }
}

/// Every other step of the midpoint circle, for the untested look.
fn dotted_circle(r: &mut Renderer, c: Point, radius: i32) {
    let mut x = radius;
    let mut y = 0;
    let mut err = 1 - radius;
    while x >= y {
        if y % 2 == 0 {
            for (dx, dy) in [(x, y), (-x, y), (x, -y), (-x, -y), (y, x), (-y, x), (y, -x), (-y, -x)] {
                r.draw_pixel(Point::new(c.x + dx, c.y + dy), true);
            }
        }
        y += 1;
        if err < 0 {
            err += 2 * y + 1;
        } else {
            x -= 1;
            err += 2 * (y - x) + 1;
        }
    }
}

/// A 7-wide arrowhead on a short shaft, centred on `c`, pointing the way
/// `dir` (a d-pad button) does.
fn arrow(r: &mut Renderer, c: Point, dir: Button, on: bool) {
    // Drawn pointing up in (dx, dy), then turned.
    let mut dot = |dx: i32, dy: i32| {
        let (x, y) = match dir {
            Button::Down => (dx, -dy),
            Button::Left => (dy, dx),
            Button::Right => (-dy, dx),
            _ => (dx, dy),
        };
        r.draw_pixel(Point::new(c.x + x, c.y + y), on);
    };
    for i in 0..4 {
        for dx in -i..=i {
            dot(dx, i - 4);
        }
    }
    for dy in 0..=4 {
        dot(0, dy);
    }
}

/// The LED's repeating pattern: the colour at a point in the cycle and a
/// short name for the screen.
mod led_pattern {
    type Rgb = (u8, u8, u8);

    /// A fade step: `level` 0-255 through a square law, so it looks even.
    fn fade(level: u32) -> Rgb {
        let v = ((level * level + 127) / 255) as u8;
        (v, v, v)
    }

    /// Fade up over `ms`, then back down over the same time, at `t`.
    fn up_down(t: u32, ms: u32) -> (Rgb, &'static str) {
        if t < ms {
            (fade(t * 255 / ms), "FADE UP")
        } else {
            (fade((2 * ms - t) * 255 / ms), "FADE DOWN")
        }
    }

    #[cfg(rgb_led)]
    mod pattern {
        use super::{up_down, Rgb};

        const SOLID: u32 = 600;
        const FADE: u32 = 1000;
        const WHEEL: u32 = 3000;
        const GAP: u32 = 400;
        pub const CYCLE_MS: u32 = 4 * SOLID + 2 * FADE + WHEEL + GAP;

        /// Fully saturated colour at `h` of 0-1535 around the wheel.
        fn hue(h: u32) -> Rgb {
            let f = (h % 256) as u8;
            match h / 256 {
                0 => (255, f, 0),
                1 => (255 - f, 255, 0),
                2 => (0, 255, f),
                3 => (0, 255 - f, 255),
                4 => (f, 0, 255),
                _ => (255, 0, 255 - f),
            }
        }

        pub fn at(t: u32) -> (Rgb, &'static str) {
            const SOLIDS: [(Rgb, &str); 4] = [
                ((255, 0, 0), "RED"),
                ((0, 255, 0), "GREEN"),
                ((0, 0, 255), "BLUE"),
                ((255, 255, 255), "WHITE"),
            ];
            if t < 4 * SOLID {
                return SOLIDS[(t / SOLID) as usize];
            }
            let t = t - 4 * SOLID;
            if t < 2 * FADE {
                return up_down(t, FADE);
            }
            let t = t - 2 * FADE;
            if t < WHEEL {
                return (hue(t * 1536 / WHEEL), "RAINBOW");
            }
            ((0, 0, 0), "OFF")
        }
    }

    #[cfg(led_pwm)]
    mod pattern {
        use super::{up_down, Rgb};

        const FADE: u32 = 1000;
        const FULL: u32 = 600;
        const GAP: u32 = 400;
        pub const CYCLE_MS: u32 = 2 * FADE + FULL + GAP;

        pub fn at(t: u32) -> (Rgb, &'static str) {
            if t < 2 * FADE {
                return up_down(t, FADE);
            }
            if t < 2 * FADE + FULL {
                return ((255, 255, 255), "ON");
            }
            ((0, 0, 0), "OFF")
        }
    }

    #[cfg(led_none)]
    mod pattern {
        use super::Rgb;

        pub const CYCLE_MS: u32 = 1000;

        pub fn at(_t: u32) -> (Rgb, &'static str) {
            ((0, 0, 0), "NONE")
        }
    }

    pub use pattern::{at, CYCLE_MS};
}

/// The test on its own, for the boot combo: owns the screen, buttons and
/// LED, with no game behind it.
pub struct Standalone {
    renderer: Renderer,
    buttons: Buttons,
    led: Led,
    analog: Analog,
    test: HwTest,
    last_frame: Option<Instant>,
}

impl Standalone {
    pub fn new(renderer: Renderer, buttons: Buttons, led: Led, analog: Analog) -> Self {
        Self { renderer, buttons, led, analog, test: HwTest::new(), last_frame: None }
    }

    /// One frame: update and draw. Returns true when the player asked to
    /// leave (the LED is already off).
    pub fn tick(&mut self) -> bool {
        let now = Instant::now();
        let dt_ms = self.last_frame.map_or(0, |t| {
            (now.duration_since_epoch() - t.duration_since_epoch()).as_millis() as u32
        });
        self.last_frame = Some(now);
        let outcome =
            self.test.update(&self.buttons, &mut self.led, Some(&mut self.analog), false, dt_ms);
        self.test.draw(&mut self.renderer);
        self.renderer.flush();
        if outcome == Outcome::Exit {
            self.test.finish(&mut self.led);
            return true;
        }
        false
    }

    /// The screen, for the desktop simulator to show.
    pub fn renderer(&self) -> &Renderer {
        &self.renderer
    }

    /// The simulated LED, for the desktop simulator to show.
    #[cfg(feature = "desktop")]
    pub fn led(&self) -> &Led {
        &self.led
    }

    /// The firmware's loop: 12 FPS until the player leaves, then a reset
    /// into a normal boot. Needs the scheduler running (frames idle on it).
    #[cfg(not(feature = "desktop"))]
    pub fn run(mut self) -> ! {
        use crate::platform::{power::software_reset, time::delay_until, watchdog};

        const FRAME: Duration = Duration::from_millis(1000 / 12);
        loop {
            let start = Instant::now();
            watchdog::feed();
            if self.tick() {
                crate::log!(Boot, "exit: resetting into a normal boot");
                software_reset();
            }
            delay_until(start + FRAME);
        }
    }
}
