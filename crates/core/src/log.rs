//! The debug log: what the cat, the player and the device are doing, for a
//! developer reading the serial output (or the desktop app's terminal).
//!
//! Every line is `d12 14:35 [Tag] text`: the cat's clock (`--` until a save
//! is loaded), what it's about, and what happened. Three macros write them:
//!
//! - `log!(Tag, "...")`: something worth knowing happened.
//! - `warn!(Tag, "...")`: something went wrong (the text is red).
//! - `detail!(Tag, "...")`: the workings behind it. Compiled out unless
//!   built with `CATODE32_LOG=verbose`.
//!
//! Name things by their `Debug` names, not their `t!` labels, which change
//! with the build's language. Never draw from `ctx.rng` for a log line, and
//! log nothing that repeats every frame or on a timer except as `detail!`.
//!
//! The tag is a bare name from [`Tag`]. The macros are in scope everywhere in
//! core; other crates `use catode32_core::log;`.

use core::fmt;
use core::sync::atomic::{AtomicU32, Ordering};

/// Built with `CATODE32_LOG=verbose`.
pub const VERBOSE: bool = cfg!(verbose_log);

/// What a line is about.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Tag {
    // The device.
    Boot,
    Power,
    Sleep,
    Save,
    Radio,
    Ble,
    Social,
    // The player, and what's on screen.
    Scene,
    Player,
    Game,
    Tool,
    Store,
    // The cat.
    Cat,
    Pick,
    Stats,
    Care,
    Health,
    // Its inner life.
    Spirit,
    Mood,
    Mind,
    Brain,
    Dream,
    // The world.
    World,
    Plant,
    /// The Debug menu.
    Debug,
}

impl Tag {
    /// ANSI colour, by group.
    const fn colour(self) -> u8 {
        match self {
            Tag::Boot | Tag::Power | Tag::Sleep | Tag::Save | Tag::Radio | Tag::Ble | Tag::Social => 34,
            Tag::Scene | Tag::Player | Tag::Game | Tag::Tool | Tag::Store => 33,
            Tag::Cat | Tag::Pick | Tag::Stats | Tag::Care | Tag::Health => 32,
            Tag::Spirit | Tag::Mood | Tag::Mind | Tag::Brain | Tag::Dream => 35,
            Tag::World | Tag::Plant => 36,
            Tag::Debug => 37,
        }
    }
}

const NO_CLOCK: u32 = u32::MAX;
/// The cat's clock, in game minutes since its day 0. Kept here so code
/// without a `GameContext` (storage, Bluetooth) can log too.
static CLOCK: AtomicU32 = AtomicU32::new(NO_CLOCK);

/// Tell the log what time it is for the cat.
pub fn set_clock(day: u32, hour: u8, minute: u8) {
    let t = day.saturating_mul(1440).saturating_add(hour as u32 * 60 + minute as u32);
    CLOCK.store(t.min(NO_CLOCK - 1), Ordering::Relaxed);
}

struct Clock;

impl fmt::Display for Clock {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match CLOCK.load(Ordering::Relaxed) {
            NO_CLOCK => f.write_str("--"),
            t => write!(f, "d{} {:02}:{:02}", t / 1440, t / 60 % 24, t % 60),
        }
    }
}

/// Whether lines go anywhere, for code that does work to build one.
pub fn on() -> bool {
    #[cfg(feature = "desktop")]
    return !crate::sim_hooks::log_quiet();
    #[cfg(not(feature = "desktop"))]
    true
}

/// Print one line. A single `println!`, so lines from the Bluetooth thread
/// can't land in the middle of it. Not inlined: call sites stay small.
#[inline(never)]
pub fn line(tag: Tag, text: fmt::Arguments<'_>) {
    println!("{} \x1b[{}m[{:?}]\x1b[0m {}", Clock, tag.colour(), tag, text);
}

/// The same, for something that went wrong.
#[inline(never)]
pub fn warn_line(tag: Tag, text: fmt::Arguments<'_>) {
    println!("{} \x1b[{}m[{:?}]\x1b[0m \x1b[31m{}\x1b[0m", Clock, tag.colour(), tag, text);
}

/// Prints something through a closure, to put a line together straight into
/// the output without a buffer.
pub struct Show<F: Fn(&mut fmt::Formatter<'_>) -> fmt::Result>(pub F);

impl<F: Fn(&mut fmt::Formatter<'_>) -> fmt::Result> fmt::Display for Show<F> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        (self.0)(f)
    }
}

#[macro_export]
macro_rules! log {
    ($tag:ident, $($arg:tt)*) => {
        $crate::log::line($crate::log::Tag::$tag, ::core::format_args!($($arg)*))
    };
}

#[macro_export]
macro_rules! warn {
    ($tag:ident, $($arg:tt)*) => {
        $crate::log::warn_line($crate::log::Tag::$tag, ::core::format_args!($($arg)*))
    };
}

#[macro_export]
macro_rules! detail {
    ($tag:ident, $($arg:tt)*) => {
        if $crate::log::VERBOSE {
            $crate::log::line($crate::log::Tag::$tag, ::core::format_args!($($arg)*))
        }
    };
}
