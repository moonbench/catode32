//! Desktop simulator for catode32.
//!
//! Drives `catode32-core` (built with the `desktop` feature) inside an
//! SDL2 window via `embedded-graphics-simulator`. Each game frame:
//!
//! 1. Pump SDL events; map arrow / A / S / Q / W keys onto the
//!    `Button` indices used by `catode32_core::input`.
//! 2. Call `Game::tick()` to run one frame of game logic + drawing.
//! 3. Blit the in-memory 128x64 framebuffer to the `SimulatorDisplay`,
//!    with the board's RGB LED drawn over the screen's bottom-right corner
//!    while lit. The window keeps the device screen's 2:1 shape.
//! 4. `Window::update()` and wait out the rest of the frame to land near
//!    12 FPS, firing queued LED changes (metronome beats, Morse) on time
//!    as they fall due.
//!
//! ESC or closing the window saves the game, then quits.
//!
//! The lit-pixel and background colors can be overridden at launch with
//! `--fg RRGGBB` / `--bg RRGGBB` (see `USAGE`). `--hwtest` opens the
//! hardware test instead of the game (on a board: A+B+Left+Right held at
//! power-on); it never touches the save.

use std::path::Path;
use std::process;
use std::thread;
use std::time::{Duration, Instant};

use catode32_core::{
    game::Game,
    hwtest::Standalone,
    input::{set_desktop_button, ButtonPin, Buttons},
    led::Led,
    platform::{analog::Analog, rng::Rng},
    render::Renderer,
    storage,
};

use embedded_graphics::{
    pixelcolor::Rgb888,
    prelude::{DrawTarget, Point, Primitive, Size},
    primitives::{Circle, PrimitiveStyle},
    Drawable, Pixel,
};
use embedded_graphics_simulator::{
    sdl2::Keycode, OutputSettingsBuilder, SimulatorDisplay, SimulatorEvent, Window,
};

const WIDTH: u32 = 128;
const HEIGHT: u32 = 64;
const SCALE: u32 = 8;
const FPS: u64 = 12;
const FRAME_MS: u64 = 1000 / FPS;
/// LED diameter, in screen pixels.
const LED_SIZE: u32 = 5;
/// How often the frame wait checks for due LED changes.
const LED_POLL: Duration = Duration::from_millis(2);

/// Default "lit pixel" tint.
const DEFAULT_FG: Rgb888 = Rgb888::new(35, 165, 204);
/// Default background (a near-black charcoal, not pure 0,0,0 so the off
/// pixels read as "screen, not void").
const DEFAULT_BG: Rgb888 = Rgb888::new(10, 10, 10);

const USAGE: &str = "\
Usage: catode32-desktop [--fg RRGGBB] [--bg RRGGBB] [--hwtest]

Options:
  --fg RRGGBB   Lit pixel color (default 23A5CC)
  --bg RRGGBB   Background color (default 0A0A0A)
  --hwtest      Open the hardware test instead of the game (no save is
                loaded or written; hold Q+W for 3 s or press ESC to quit)
  -h, --help    Print this help

Colors are 6-digit hex, with or without a leading '#'.";

/// Colors used to blit the 1-bit framebuffer to the window.
struct Palette {
    fg: Rgb888,
    bg: Rgb888,
}

/// What the command line asked for.
struct Options {
    palette: Palette,
    hwtest: bool,
}

/// Parse `RRGGBB` or `#RRGGBB` (any case) into a color.
fn parse_hex(s: &str) -> Option<Rgb888> {
    let hex = s.strip_prefix('#').unwrap_or(s);
    if hex.len() != 6 || !hex.bytes().all(|b| b.is_ascii_hexdigit()) {
        return None;
    }
    let channel = |i: usize| u8::from_str_radix(&hex[i..i + 2], 16).ok();
    Some(Rgb888::new(channel(0)?, channel(2)?, channel(4)?))
}

/// Print an error plus usage to stderr and exit with status 2.
fn usage_error(msg: &str) -> ! {
    eprintln!("error: {msg}\n\n{USAGE}");
    process::exit(2);
}

/// Read `--fg` / `--bg` overrides and `--hwtest` from the command line.
fn parse_args() -> Options {
    let mut palette = Palette {
        fg: DEFAULT_FG,
        bg: DEFAULT_BG,
    };
    let mut hwtest = false;
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        if arg == "-h" || arg == "--help" {
            println!("{USAGE}");
            process::exit(0);
        }
        if arg == "--hwtest" {
            hwtest = true;
            continue;
        }
        let (flag, inline_value) = match arg.split_once('=') {
            Some((flag, value)) => (flag.to_string(), Some(value.to_string())),
            None => (arg, None),
        };
        let slot = match flag.as_str() {
            "--fg" => &mut palette.fg,
            "--bg" => &mut palette.bg,
            _ => usage_error(&format!("unknown argument '{flag}'")),
        };
        let value = inline_value
            .or_else(|| args.next())
            .unwrap_or_else(|| usage_error(&format!("{flag} needs a color value")));
        *slot = parse_hex(&value)
            .unwrap_or_else(|| usage_error(&format!("invalid color '{value}' for {flag}")));
    }
    Options { palette, hwtest }
}

/// Map an SDL keycode onto the firmware-side button index.
/// Arrows for the d-pad, A=A, S=B, Q=MENU1, W=MENU2.
fn button_index(key: Keycode) -> Option<usize> {
    match key {
        Keycode::Up => Some(0),
        Keycode::Down => Some(1),
        Keycode::Left => Some(2),
        Keycode::Right => Some(3),
        Keycode::A => Some(4),
        Keycode::S => Some(5),
        Keycode::Q => Some(6),
        Keycode::W => Some(7),
        _ => None,
    }
}

/// What the window loop drives: the game, or the hardware test.
trait App {
    /// One frame. Returns true to quit.
    fn tick(&mut self) -> bool;
    fn renderer(&self) -> &Renderer;
    fn led(&self) -> &Led;
    /// Apply LED changes queued for now (the game's metronome, Morse...).
    fn apply_due_led_cues(&mut self) {}
    /// On ESC or closing the window.
    fn quit(&mut self) {}
}

impl App for Game {
    fn tick(&mut self) -> bool {
        Game::tick(self);
        false
    }
    fn renderer(&self) -> &Renderer {
        Game::renderer(self)
    }
    fn led(&self) -> &Led {
        Game::led(self)
    }
    fn apply_due_led_cues(&mut self) {
        Game::apply_due_led_cues(self);
    }
    fn quit(&mut self) {
        // Save before exiting.
        self.save();
    }
}

impl App for Standalone {
    fn tick(&mut self) -> bool {
        Standalone::tick(self)
    }
    fn renderer(&self) -> &Renderer {
        Standalone::renderer(self)
    }
    fn led(&self) -> &Led {
        Standalone::led(self)
    }
}

fn main() {
    // Before anything else, so `--help` / bad flags exit without touching
    // the save file.
    let options = parse_args();
    let palette = &options.palette;

    let renderer = Renderer::new();
    let buttons = Buttons::new([
        ButtonPin::new(0),
        ButtonPin::new(1),
        ButtonPin::new(2),
        ButtonPin::new(3),
        ButtonPin::new(4),
        ButtonPin::new(5),
        ButtonPin::new(6),
        ButtonPin::new(7),
    ]);
    let led = Led::new();

    if options.hwtest {
        // No `storage::init`: the test never reads or writes the save.
        let mut test = Standalone::new(renderer, buttons, led, Analog::new());
        run(&mut test, palette, "catode32 hardware test");
    } else {
        // The player's own save, in the folder the app was started from.
        storage::init(Path::new("."));
        let mut game = Game::new(renderer, buttons, Rng::new(), Analog::new(), led);
        run(&mut game, palette, "catode32");
    }
}

/// The window loop, until ESC, the window closing, or the app quitting.
fn run(app: &mut impl App, palette: &Palette, title: &str) {
    let mut sim_display = SimulatorDisplay::<Rgb888>::new(Size::new(WIDTH, HEIGHT));
    let output = OutputSettingsBuilder::new().scale(SCALE).build();
    let mut window = Window::new(title, &output);
    // Prime the window so `events()` has a valid SDL window to pump from
    // on the first iteration.
    window.update(&sim_display);

    // Buttons that received both KeyDown and KeyUp in a single pump are
    // held pressed across one tick and released afterwards, so brief taps
    // that land entirely within a frame still register.
    let mut pending_release = [false; 8];

    'outer: loop {
        let frame_start = Instant::now();

        let mut pressed_this_frame = [false; 8];
        let mut released_this_frame = [false; 8];

        for ev in window.events() {
            match ev {
                SimulatorEvent::Quit => break 'outer,
                SimulatorEvent::KeyDown { keycode, .. } => {
                    if keycode == Keycode::Escape {
                        break 'outer;
                    }
                    if let Some(idx) = button_index(keycode) {
                        pressed_this_frame[idx] = true;
                    }
                }
                SimulatorEvent::KeyUp { keycode, .. } => {
                    if let Some(idx) = button_index(keycode) {
                        released_this_frame[idx] = true;
                    }
                }
                _ => {}
            }
        }

        for idx in 0..8 {
            if pressed_this_frame[idx] {
                set_desktop_button(idx, true);
                if released_this_frame[idx] {
                    pending_release[idx] = true;
                }
            } else if released_this_frame[idx] {
                set_desktop_button(idx, false);
            }
        }

        let done = app.tick();

        for idx in 0..8 {
            if pending_release[idx] {
                set_desktop_button(idx, false);
                pending_release[idx] = false;
            }
        }

        let mut led = app.led().rgb();
        present(app.renderer(), led, &mut sim_display, palette);
        window.update(&sim_display);
        if done {
            return;
        }

        // Wait out the frame, redrawing whenever a queued LED change fires.
        let frame_end = frame_start + Duration::from_millis(FRAME_MS);
        loop {
            app.apply_due_led_cues();
            if app.led().rgb() != led {
                led = app.led().rgb();
                present(app.renderer(), led, &mut sim_display, palette);
                window.update(&sim_display);
            }
            let now = Instant::now();
            if now >= frame_end {
                break;
            }
            thread::sleep(LED_POLL.min(frame_end - now));
        }
    }

    app.quit();
}

fn blit(renderer: &Renderer, target: &mut SimulatorDisplay<Rgb888>, palette: &Palette) {
    let fb = renderer.framebuffer();
    let invert = fb.invert();
    let fg = palette.fg;

    let _ = target.clear(palette.bg);
    let pixels = (0..HEIGHT as i32).flat_map(|y| {
        (0..WIDTH as i32).filter_map(move |x| {
            let lit = fb.pixel(x as usize, y as usize) ^ invert;
            if lit {
                Some(Pixel(Point::new(x, y), fg))
            } else {
                None
            }
        })
    });
    let _ = target.draw_iter(pixels);
}

/// Draw the screen, then the LED over its bottom-right corner if lit.
/// Re-blitting the framebuffer on every LED change uncovers the pixels
/// beneath when the LED goes off.
fn present(
    renderer: &Renderer,
    rgb: (u8, u8, u8),
    target: &mut SimulatorDisplay<Rgb888>,
    palette: &Palette,
) {
    blit(renderer, target, palette);
    if rgb == (0, 0, 0) {
        return;
    }
    let (r, g, b) = rgb;
    let top_left = Point::new((WIDTH - LED_SIZE - 1) as i32, (HEIGHT - LED_SIZE - 1) as i32);
    let _ = Circle::new(top_left, LED_SIZE)
        .into_styled(PrimitiveStyle::with_fill(Rgb888::new(lift(r), lift(g), lift(b))))
        .draw(target);
}

/// Brighten a channel for the screen. A real LED driven at a low level
/// still glows clearly, but the same value as a pixel colour is near black.
fn lift(c: u8) -> u8 {
    ((c as f32 / 255.0).sqrt() * 255.0).round() as u8
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_hex_accepts_valid_colors() {
        assert_eq!(parse_hex("23a5cc"), Some(Rgb888::new(35, 165, 204)));
        assert_eq!(parse_hex("#23A5CC"), Some(Rgb888::new(35, 165, 204)));
        assert_eq!(parse_hex("0a0A0a"), Some(Rgb888::new(10, 10, 10)));
        assert_eq!(parse_hex("#ffffff"), Some(Rgb888::new(255, 255, 255)));
    }

    #[test]
    fn parse_hex_rejects_invalid_colors() {
        assert_eq!(parse_hex(""), None);
        assert_eq!(parse_hex("#"), None);
        assert_eq!(parse_hex("fff"), None);
        assert_eq!(parse_hex("1234567"), None);
        assert_eq!(parse_hex("zzzzzz"), None);
        assert_eq!(parse_hex("##123456"), None);
        assert_eq!(parse_hex("+12345"), None);
    }
}
