//! Board configuration: which pins the display, buttons and LED use, what
//! kind of LED the board has, and the display's I2C speed.
//!
//! The chip comes from the board feature (`c3`, `c6` or `h2`), and each chip
//! has a default board (see `DEFAULTS` below). Dev boards differ, so any
//! setting can be overridden at build time with an environment variable:
//!
//! | Variable | Setting |
//! |---|---|
//! | `CATODE32_PIN_SDA`, `CATODE32_PIN_SCL` | Display I2C pins |
//! | `CATODE32_PIN_UP`, `_DOWN`, `_LEFT`, `_RIGHT` | D-pad buttons |
//! | `CATODE32_PIN_A`, `_B`, `_MENU1`, `_MENU2` | Other buttons |
//! | `CATODE32_PIN_LED` | Status LED |
//! | `CATODE32_LED_KIND` | `ws2812` (RGB), `pwm-low` (one colour, lit when the pin is low), `pwm-high`, or `none` |
//! | `CATODE32_I2C_KHZ` | Display bus speed, default 400 |
//!
//! Buttons connect their pin to ground; the firmware turns on the internal
//! pull-ups. Set overrides in the shell (`CATODE32_PIN_UP=13 cargo run
//! --release`), with `cargo --config 'env.CATODE32_PIN_UP="13"'`, or in the
//! `[env]` table of a `.cargo/config.toml` outside this repo (a parent
//! directory or `~/.cargo/config.toml`), so a custom board needs no changes
//! to the source.
//!
//! Checks, per chip: a pin that doesn't exist, a pin used twice, or a pin
//! wired to the flash or the native USB port is an error. A button on a
//! strapping pin (holding it during a reset can change how the chip boots)
//! or a layout where no button can wake the chip from deep sleep is a
//! warning. Which buttons wake it follows from the pins: only the chip's
//! low-power pins can.
//!
//! Writes `$OUT_DIR/board_config.rs`, included by `src/board.rs`, and sets
//! the cfgs `rgb_led` (colour LED tools exist) and one of `led_ws2812`,
//! `led_pwm` or `led_none`.

use std::{env, fmt::Write as _, fs, path::Path, process};

/// What a chip's GPIOs can be used for. From esp-hal's chip metadata
/// (`esp-metadata-generated`) and the datasheets.
struct Chip {
    name: &'static str,
    /// GPIOs that exist on the chip.
    gpios: &'static [u8],
    /// Wired to the SPI flash (or its supply). Using one crashes the chip.
    flash: &'static [u8],
    /// "May be reserved for SPI flash" on some packages.
    maybe_flash: &'static [u8],
    /// Native USB D-/D+. Using one breaks flashing and logs over USB.
    usb: &'static [u8],
    /// Sampled at reset to pick the boot mode.
    strapping: &'static [u8],
    /// Low-power pads: the only pins that can wake the chip from deep sleep.
    wake: &'static [u8],
    default: Board,
}

#[derive(Clone, Copy, PartialEq)]
enum LedKind {
    Ws2812,
    PwmLow,
    PwmHigh,
    None,
}

impl LedKind {
    fn parse(s: &str) -> Option<Self> {
        Some(match s {
            "ws2812" => LedKind::Ws2812,
            "pwm-low" => LedKind::PwmLow,
            "pwm-high" => LedKind::PwmHigh,
            "none" => LedKind::None,
            _ => return None,
        })
    }

    fn name(self) -> &'static str {
        match self {
            LedKind::Ws2812 => "ws2812",
            LedKind::PwmLow => "pwm-low",
            LedKind::PwmHigh => "pwm-high",
            LedKind::None => "none",
        }
    }
}

#[derive(Clone, Copy)]
struct Board {
    sda: u8,
    scl: u8,
    /// In `Buttons` order: see `BUTTONS`.
    buttons: [u8; 8],
    led: u8,
    led_kind: LedKind,
    i2c_khz: u32,
}

/// Button names in `Buttons` order, with their env var suffix and the
/// `crate::input::Button` variant.
const BUTTONS: [(&str, &str); 8] = [
    ("UP", "Up"),
    ("DOWN", "Down"),
    ("LEFT", "Left"),
    ("RIGHT", "Right"),
    ("A", "A"),
    ("B", "B"),
    ("MENU1", "Menu1"),
    ("MENU2", "Menu2"),
];

const fn range<const N: usize>(start: u8) -> [u8; N] {
    let mut out = [0; N];
    let mut i = 0;
    while i < N {
        out[i] = start + i as u8;
        i += 1;
    }
    out
}

const C3: Chip = Chip {
    name: "ESP32-C3",
    gpios: &range::<22>(0),
    // GPIO11 is VDD_SPI, the flash supply, unless an eFuse is burned.
    flash: &[11, 12, 13, 14, 15, 16, 17],
    maybe_flash: &[],
    usb: &[18, 19],
    strapping: &[2, 8, 9],
    wake: &[0, 1, 2, 3, 4, 5],
    // C3 SuperMini. SDA/SCL are the UART0 RX/TX pins, free because the
    // board talks over native USB. The ROM boot log still goes out on
    // GPIO21, but with SDA idle-high on GPIO20 it can never form an I2C
    // start condition. Blue LED on GPIO8, lit when low.
    default: Board {
        sda: 20,
        scl: 21,
        buttons: [0, 1, 3, 4, 5, 6, 7, 10],
        led: 8,
        led_kind: LedKind::PwmLow,
        i2c_khz: 400,
    },
};

const C6: Chip = Chip {
    name: "ESP32-C6",
    gpios: &range::<31>(0),
    flash: &[24, 25, 26, 27, 28, 29, 30],
    maybe_flash: &[],
    usb: &[12, 13],
    strapping: &[4, 5, 8, 9, 15],
    wake: &[0, 1, 2, 3, 4, 5, 6, 7],
    // WS2812 RGB LED on GPIO8.
    default: Board {
        sda: 4,
        scl: 7,
        buttons: [14, 18, 20, 19, 1, 0, 3, 2],
        led: 8,
        led_kind: LedKind::Ws2812,
        i2c_khz: 400,
    },
};

const H2: Chip = Chip {
    name: "ESP32-H2",
    // GPIO15-21 are the flash pins and aren't exposed as GPIOs.
    gpios: &[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 22, 23, 24, 25, 26, 27],
    flash: &[],
    maybe_flash: &[6, 7],
    usb: &[26, 27],
    strapping: &[8, 9, 25],
    wake: &[7, 8, 9, 10, 11, 12, 13, 14],
    // H2 SuperMini. Display and A/B/Menu down the GPIO0-5 side, the D-pad
    // on the other. GPIO13 is skipped: the board may have an LED on it.
    // WS2812 RGB LED on GPIO8.
    default: Board {
        sda: 4,
        scl: 5,
        buttons: [10, 11, 12, 14, 1, 0, 3, 2],
        led: 8,
        led_kind: LedKind::Ws2812,
        i2c_khz: 400,
    },
};

fn main() {
    println!("cargo::rerun-if-changed=build.rs");
    println!("cargo::rustc-check-cfg=cfg(rgb_led, led_ws2812, led_pwm, led_none)");

    let feature = |name: &str| env::var_os(format!("CARGO_FEATURE_{name}")).is_some();
    if feature("DESKTOP") {
        // The simulator draws an RGB LED beside the screen.
        println!("cargo::rustc-cfg=rgb_led");
        return;
    }
    let chips: Vec<&Chip> = [("C3", &C3), ("C6", &C6), ("H2", &H2)]
        .into_iter()
        .filter(|(f, _)| feature(f))
        .map(|(_, c)| c)
        .collect();
    let out = Path::new(&env::var("OUT_DIR").unwrap()).join("board_config.rs");
    let &[chip] = chips.as_slice() else {
        // `board.rs` reports the feature mix-up; leave an empty config so
        // that message isn't buried under missing-file errors.
        fs::write(out, "").unwrap();
        return;
    };

    let mut errors = Vec::new();
    let mut overridden = Vec::new();
    let mut board = chip.default;
    let mut pin = |var: &str, slot: &mut u8| {
        let key = format!("CATODE32_PIN_{var}");
        println!("cargo::rerun-if-env-changed={key}");
        if let Ok(v) = env::var(&key) {
            match v.trim().strip_prefix("GPIO").unwrap_or(v.trim()).parse() {
                Ok(n) => {
                    *slot = n;
                    overridden.push(var.to_string());
                }
                Err(_) => errors.push(format!("{key}={v:?} isn't a GPIO number")),
            }
        }
    };
    pin("SDA", &mut board.sda);
    pin("SCL", &mut board.scl);
    for (i, (var, _)) in BUTTONS.iter().enumerate() {
        pin(var, &mut board.buttons[i]);
    }
    pin("LED", &mut board.led);

    println!("cargo::rerun-if-env-changed=CATODE32_LED_KIND");
    if let Ok(v) = env::var("CATODE32_LED_KIND") {
        match LedKind::parse(v.trim()) {
            Some(k) => {
                board.led_kind = k;
                overridden.push("LED_KIND".into());
            }
            None => errors.push(format!(
                "CATODE32_LED_KIND={v:?}: use ws2812, pwm-low, pwm-high or none"
            )),
        }
    }
    println!("cargo::rerun-if-env-changed=CATODE32_I2C_KHZ");
    if let Ok(v) = env::var("CATODE32_I2C_KHZ") {
        match v.trim().parse() {
            Ok(k) if (1..=1000).contains(&k) => {
                board.i2c_khz = k;
                overridden.push("I2C_KHZ".into());
            }
            _ => errors.push(format!("CATODE32_I2C_KHZ={v:?}: use a speed in kHz, 1-1000")),
        }
    }

    // Every pin in use, with what it's for.
    let mut used: Vec<(&str, u8)> = vec![("SDA", board.sda), ("SCL", board.scl)];
    for (i, (var, _)) in BUTTONS.iter().enumerate() {
        used.push((var, board.buttons[i]));
    }
    if board.led_kind != LedKind::None {
        used.push(("LED", board.led));
    }

    let mut warnings = Vec::new();
    for (i, &(what, n)) in used.iter().enumerate() {
        let name = chip.name;
        if !chip.gpios.contains(&n) {
            errors.push(format!("{what}: {name} has no GPIO{n}"));
        } else if chip.flash.contains(&n) {
            errors.push(format!("{what}: GPIO{n} is wired to the flash on the {name}"));
        } else if chip.usb.contains(&n) {
            errors.push(format!(
                "{what}: GPIO{n} is the {name}'s USB port; using it breaks flashing over USB"
            ));
        } else if chip.maybe_flash.contains(&n) {
            warnings.push(format!("{what}: GPIO{n} may be wired to the flash on some {name} modules"));
        }
        if let Some(&(other, _)) = used[..i].iter().find(|&&(_, m)| m == n) {
            errors.push(format!("{other} and {what} both use GPIO{n}"));
        }
    }
    for (i, (var, _)) in BUTTONS.iter().enumerate() {
        let n = board.buttons[i];
        if chip.strapping.contains(&n) {
            warnings.push(format!(
                "{var}: GPIO{n} is a strapping pin; holding the button during a reset may \
                 change how the chip boots"
            ));
        }
    }

    let wake: Vec<usize> = (0..BUTTONS.len())
        .filter(|&i| chip.wake.contains(&board.buttons[i]))
        .collect();
    if wake.is_empty() {
        let pins: Vec<String> = chip.wake.iter().map(|n| n.to_string()).collect();
        warnings.push(format!(
            "no button can wake the {} from deep sleep (only GPIO {} can); \
             it will only wake with the reset button",
            chip.name,
            pins.join(", ")
        ));
    }

    for w in &warnings {
        println!("cargo::warning=board config: {w}");
    }
    if !errors.is_empty() {
        eprintln!("\nBoard configuration for the {} is invalid:", chip.name);
        for e in &errors {
            eprintln!("  - {e}");
        }
        eprintln!("\nSee crates/core/build.rs for the CATODE32_* settings.\n");
        process::exit(1);
    }

    let cfg = match board.led_kind {
        LedKind::Ws2812 => "led_ws2812",
        LedKind::PwmLow | LedKind::PwmHigh => "led_pwm",
        LedKind::None => "led_none",
    };
    println!("cargo::rustc-cfg={cfg}");
    if board.led_kind == LedKind::Ws2812 {
        println!("cargo::rustc-cfg=rgb_led");
    }

    fs::write(out, generate(chip, &board, &wake, &overridden)).unwrap();
}

fn generate(chip: &Chip, b: &Board, wake: &[usize], overridden: &[String]) -> String {
    let mut s = String::new();
    let list = |v: &mut dyn Iterator<Item = String>| v.collect::<Vec<_>>().join(", ");

    let mut summary = format!("{}: SDA={} SCL={}", chip.name, b.sda, b.scl);
    for (i, (var, _)) in BUTTONS.iter().enumerate() {
        write!(summary, " {}={}", var, b.buttons[i]).unwrap();
    }
    match b.led_kind {
        LedKind::None => summary.push_str(" LED=none"),
        k => write!(summary, " LED={}@{}", k.name(), b.led).unwrap(),
    }
    write!(summary, " I2C={}kHz", b.i2c_khz).unwrap();
    if !overridden.is_empty() {
        write!(summary, " (overridden: {})", overridden.join(", ")).unwrap();
    }

    writeln!(s, "// Generated by crates/core/build.rs from the chip's default board and").unwrap();
    writeln!(s, "// any CATODE32_* overrides. Don't edit.").unwrap();
    writeln!(s).unwrap();
    writeln!(s, "/// The board config in one line, for the boot log.").unwrap();
    writeln!(s, "pub const SUMMARY: &str = {summary:?};").unwrap();
    writeln!(s, "pub const I2C_FREQ_KHZ: u32 = {};", b.i2c_khz).unwrap();
    writeln!(s, "/// Whether the (PWM) LED lights when its pin is low.").unwrap();
    writeln!(s, "#[allow(dead_code)]").unwrap();
    writeln!(s, "pub const LED_ACTIVE_LOW: bool = {};", b.led_kind == LedKind::PwmLow).unwrap();
    writeln!(s, "/// Buttons on low-power pins: the ones that can wake the chip from deep").unwrap();
    writeln!(s, "/// sleep. `DEEP_WAKE_PINS` holds their GPIOs, in the same order.").unwrap();
    writeln!(
        s,
        "pub const DEEP_WAKE_BUTTONS: [crate::input::Button; {}] = [{}];",
        wake.len(),
        list(&mut wake.iter().map(|&i| format!("crate::input::Button::{}", BUTTONS[i].1)))
    )
    .unwrap();
    writeln!(
        s,
        "pub const DEEP_WAKE_PINS: [u8; {}] = [{}];",
        wake.len(),
        list(&mut wake.iter().map(|&i| b.buttons[i].to_string()))
    )
    .unwrap();
    writeln!(s).unwrap();
    writeln!(s, "/// Moves this board's pins out of `Peripherals` as a `BoardPins`.").unwrap();
    writeln!(s, "macro_rules! take_board_pins {{").unwrap();
    writeln!(s, "    ($p:ident) => {{").unwrap();
    writeln!(s, "        $crate::board::BoardPins {{").unwrap();
    writeln!(s, "            sda: $p.GPIO{}.into(),", b.sda).unwrap();
    writeln!(s, "            scl: $p.GPIO{}.into(),", b.scl).unwrap();
    writeln!(
        s,
        "            buttons: [{}],",
        list(&mut b.buttons.iter().map(|n| format!("$p.GPIO{n}.into()")))
    )
    .unwrap();
    if b.led_kind != LedKind::None {
        writeln!(s, "            led: $p.GPIO{}.into(),", b.led).unwrap();
    }
    writeln!(s, "        }}").unwrap();
    writeln!(s, "    }};").unwrap();
    writeln!(s, "}}").unwrap();
    writeln!(s, "pub(crate) use take_board_pins;").unwrap();
    s
}
