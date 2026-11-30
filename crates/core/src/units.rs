//! Unit tables and conversion behind the Converter tool.
//!
//! A unit is a name, a symbol and one `f64`. In a linear category that
//! number is how many of the category's base unit make one of it (metres,
//! square metres, litres, kilograms, seconds, millilitres), so converting
//! is `v * from / to`. Temperature needs offsets, so its three units are
//! worked through Celsius by index instead (keeping 32 °F -> 0 °C exact);
//! in the number-base category the `f64` is the radix and the value is a
//! whole number shown in each base.

use heapless::String;
use crate::t;

use crate::calc;

/// Longest formatted value: 32 binary digits.
pub const MAX_TEXT: usize = 32;
/// Number-base values are whole numbers in `0..=BASE_MAX`.
pub const BASE_MAX: u32 = u32::MAX;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind {
    Linear,
    Temperature,
    Base,
}

pub struct Unit {
    pub name: &'static str,
    pub sym: &'static str,
    /// Base units per one of this; the radix in [`Kind::Base`]; unused
    /// for temperature.
    pub factor: f64,
}

pub struct Category {
    pub name: &'static str,
    pub kind: Kind,
    pub units: &'static [Unit],
    /// Starting units and value.
    pub from: u8,
    pub to: u8,
    pub value: f64,
}

const fn u(name: &'static str, sym: &'static str, factor: f64) -> Unit {
    Unit { name, sym, factor }
}

const LENGTH: &[Unit] = &[
    u(t!("Millimetres"), "mm", 0.001),
    u(t!("Centimetres"), "cm", 0.01),
    u(t!("Metres"), "m", 1.0),
    u(t!("Kilometres"), "km", 1000.0),
    u(t!("Inches"), "in", 0.0254),
    u(t!("Feet"), "ft", 0.3048),
    u(t!("Yards"), "yd", 0.9144),
    u(t!("Miles"), "mi", 1609.344),
    u(t!("Nautical miles"), "nmi", 1852.0),
];

const TEMPERATURE: &[Unit] = &[
    u(t!("Celsius"), "°C", 0.0),
    u(t!("Fahrenheit"), "°F", 0.0),
    u(t!("Kelvin"), "K", 0.0),
];

const AREA: &[Unit] = &[
    u(t!("Square cm"), "cm²", 0.0001),
    u(t!("Square metres"), "m²", 1.0),
    u(t!("Hectares"), "ha", 10_000.0),
    u(t!("Square km"), "km²", 1_000_000.0),
    u(t!("Square inches"), "in²", 0.00064516),
    u(t!("Square feet"), "ft²", 0.09290304),
    u(t!("Square yards"), "yd²", 0.83612736),
    u(t!("Acres"), "ac", 4046.8564224),
    u(t!("Square miles"), "mi²", 2_589_988.110336),
];

const VOLUME: &[Unit] = &[
    u(t!("Millilitres"), "mL", 0.001),
    u(t!("Litres"), "L", 1.0),
    u(t!("Cubic metres"), "m³", 1000.0),
    u(t!("Cubic inches"), "in³", 0.016387064),
    u(t!("Cubic feet"), "ft³", 28.316846592),
    u(t!("Fl. ounces (US)"), "fl oz", 0.0295735295625),
    u(t!("Pints (US)"), "pt", 0.473176473),
    u(t!("Quarts (US)"), "qt", 0.946352946),
    u(t!("Gallons (US)"), "gal", 3.785411784),
    u(t!("Fl. ounces (UK)"), "fl oz", 0.0284130625),
    u(t!("Pints (UK)"), "pt", 0.56826125),
    u(t!("Gallons (UK)"), "gal", 4.54609),
];

const WEIGHT: &[Unit] = &[
    u(t!("Milligrams"), "mg", 0.000001),
    u(t!("Grams"), "g", 0.001),
    u(t!("Kilograms"), "kg", 1.0),
    u(t!("Tonnes"), "t", 1000.0),
    u(t!("Ounces"), "oz", 0.028349523125),
    u(t!("Pounds"), "lb", 0.45359237),
    u(t!("Stone"), "st", 6.35029318),
    u(t!("Tons (US)"), "ton", 907.18474),
];

const DAY: f64 = 86_400.0;

const TIME: &[Unit] = &[
    u(t!("Milliseconds"), "ms", 0.001),
    u(t!("Seconds"), "s", 1.0),
    u(t!("Minutes"), "min", 60.0),
    u(t!("Hours"), "h", 3600.0),
    u(t!("Days"), t!("sym: d"), DAY),
    u(t!("Weeks"), t!("sym: wk"), 7.0 * DAY),
    // Gregorian averages: 365.2425 days a year, a twelfth of that a month.
    u(t!("Months"), t!("sym: mo"), 30.436875 * DAY),
    u(t!("Years"), t!("sym: yr"), 365.2425 * DAY),
];

const COOKING: &[Unit] = &[
    u(t!("Millilitres"), "mL", 1.0),
    u(t!("Litres"), "L", 1000.0),
    u(t!("Teaspoons"), t!("sym: tsp"), 5.0),
    u(t!("Tablespoons"), t!("sym: tbsp"), 15.0),
    u(t!("Tablespoons (AU)"), t!("sym: tbsp"), 20.0),
    u(t!("Cups"), t!("sym: cup"), 250.0),
    u(t!("Teaspoons (US)"), t!("sym: tsp"), 4.92892159375),
    u(t!("Tablespoons (US)"), t!("sym: tbsp"), 14.78676478125),
    u(t!("Cups (US)"), t!("sym: cup"), 236.5882365),
    u(t!("Fl. ounces (US)"), "fl oz", 29.5735295625),
];

const BASES: &[Unit] = &[
    u(t!("Binary"), "", 2.0),
    u(t!("Octal"), "", 8.0),
    u(t!("Decimal"), "", 10.0),
    u(t!("Hexadecimal"), "", 16.0),
];

pub const CATEGORIES: &[Category] = &[
    Category { name: t!("Length"), kind: Kind::Linear, units: LENGTH, from: 2, to: 5, value: 1.0 },
    Category { name: t!("Temperature"), kind: Kind::Temperature, units: TEMPERATURE, from: 0, to: 1, value: 20.0 },
    Category { name: t!("Area"), kind: Kind::Linear, units: AREA, from: 1, to: 5, value: 1.0 },
    Category { name: t!("Volume"), kind: Kind::Linear, units: VOLUME, from: 1, to: 8, value: 1.0 },
    Category { name: t!("Weight"), kind: Kind::Linear, units: WEIGHT, from: 2, to: 5, value: 1.0 },
    Category { name: t!("Time"), kind: Kind::Linear, units: TIME, from: 3, to: 2, value: 1.0 },
    Category { name: t!("Cooking"), kind: Kind::Linear, units: COOKING, from: 5, to: 0, value: 1.0 },
    Category { name: t!("Number base"), kind: Kind::Base, units: BASES, from: 2, to: 3, value: 255.0 },
];

impl Category {
    /// `v` in unit `from`, expressed in unit `to`.
    pub fn convert(&self, from: usize, to: usize, v: f64) -> f64 {
        match self.kind {
            Kind::Linear => v * self.units[from].factor / self.units[to].factor,
            Kind::Temperature => from_celsius(to, to_celsius(from, v)),
            Kind::Base => v,
        }
    }

    /// `v` as unit `unit` shows it: digits in that radix for number bases,
    /// otherwise [`calc::format_number`].
    pub fn format(&self, unit: usize, v: f64) -> String<MAX_TEXT> {
        let mut s = String::new();
        match self.kind {
            Kind::Base => push_radix(&mut s, clamp_base(v), self.units[unit].factor as u32),
            _ => {
                let _ = s.push_str(&calc::format_number(v));
            }
        }
        s
    }

    /// Keys the number pad offers when typing a value in `unit`.
    pub fn digits(&self, unit: usize) -> u32 {
        match self.kind {
            Kind::Base => self.units[unit].factor as u32,
            _ => 10,
        }
    }

    /// Longest entry worth typing in `unit`.
    pub fn max_entry(&self, unit: usize) -> usize {
        match self.kind {
            Kind::Base => radix_len(BASE_MAX, self.digits(unit)),
            _ => calc::MAX_RESULT,
        }
    }

    /// Parse typed text in `unit`; `None` when it isn't a number.
    pub fn parse(&self, unit: usize, text: &str) -> Option<f64> {
        match self.kind {
            Kind::Base => parse_radix(text, self.digits(unit)).map(|n| n as f64),
            _ => calc::evaluate(text).ok(),
        }
    }

    /// Nudge `v` by `delta`, keeping number-base values whole and in range.
    pub fn step(&self, v: f64, delta: f64) -> f64 {
        match self.kind {
            Kind::Base => clamp_base(v + delta) as f64,
            _ => {
                let n = v + delta;
                // Stepping 0.1 down by 1 lands on float noise like
                // -0.9000000000000000222; that's fine, format trims it.
                if n == 0.0 { 0.0 } else { n }
            }
        }
    }

    /// The value carried into this category's number type.
    pub fn normalise(&self, v: f64) -> f64 {
        match self.kind {
            Kind::Base => clamp_base(v) as f64,
            _ => v,
        }
    }
}

fn to_celsius(unit: usize, v: f64) -> f64 {
    match unit {
        0 => v,
        1 => (v - 32.0) * 5.0 / 9.0,
        _ => v - 273.15,
    }
}

fn from_celsius(unit: usize, c: f64) -> f64 {
    match unit {
        0 => c,
        1 => c * 9.0 / 5.0 + 32.0,
        _ => c + 273.15,
    }
}

fn clamp_base(v: f64) -> u32 {
    if v.is_nan() || v <= 0.0 {
        0
    } else if v >= BASE_MAX as f64 {
        BASE_MAX
    } else {
        v as u32
    }
}

const DIGITS: &[u8; 16] = b"0123456789ABCDEF";

fn push_radix(s: &mut String<MAX_TEXT>, mut n: u32, radix: u32) {
    let mut buf = [0u8; 32];
    let mut i = buf.len();
    loop {
        i -= 1;
        buf[i] = DIGITS[(n % radix) as usize];
        n /= radix;
        if n == 0 {
            break;
        }
    }
    for &b in &buf[i..] {
        let _ = s.push(b as char);
    }
}

fn radix_len(mut n: u32, radix: u32) -> usize {
    let mut len = 1;
    while n >= radix {
        n /= radix;
        len += 1;
    }
    len
}

/// Digit `d` of the number pad, as typed.
pub fn digit_char(d: u32) -> char {
    DIGITS[d as usize & 15] as char
}

/// Digits in `radix`; too big a number is capped at [`BASE_MAX`].
fn parse_radix(text: &str, radix: u32) -> Option<u32> {
    if text.is_empty() {
        return None;
    }
    let mut n: u64 = 0;
    for c in text.chars() {
        let d = c.to_digit(radix)?;
        n = (n * radix as u64 + d as u64).min(BASE_MAX as u64 + 1);
    }
    Some(n.min(BASE_MAX as u64) as u32)
}
