//! The cat's inner life.
//!
//! Everything here is about what goes on *inside* the cat, as opposed to
//! its needs and stats: its sense of real time, the real-world randomness
//! woven through its choices, and (in later phases) what it expects of its
//! world, how surprise and curiosity move it, its mood, its habits and the
//! moments it remembers. None of it is ever shown as numbers or text in the
//! game; it only leaks out through what the cat does. The Spirit debug page
//! shows the hidden values.
//!
//! - [`clock`]: real time as the cat lives it, continuous across sleep,
//!   deep sleep and resets where the hardware allows.
//! - [`entropy`]: real-world randomness (radio noise, the room's signal
//!   strengths, the timing of the player's touch) folded into the behaviour
//!   RNG throughout the cat's life, not only at adoption.
//!
//! Saved in the pet section (`save_v1`, `pet::SPIRIT_CORE`). A save without
//! it loads as a fresh, neutral spirit.

pub mod clock;
pub mod entropy;

use crate::context::GameContext;
use crate::platform::{persist, time};

pub struct Spirit {
    pub clock: clock::RealClock,
    /// Entropy pool: everything real the cat has ever been stirred by,
    /// folded together. Saved, so each boot continues the same thread.
    pub pool: u64,
    /// How many times real-world entropy has been stirred in since boot.
    /// RAM only, for the debug page.
    pub stirs: u32,
    /// What last stirred it, for the debug page.
    pub last_stir: entropy::Source,
    /// Clock reading at the last RTC mark (RAM only).
    marked_at: u32,
}

impl Spirit {
    pub const fn new() -> Self {
        Self {
            clock: clock::RealClock::new(),
            pool: 0,
            stirs: 0,
            last_stir: entropy::Source::None,
            marked_at: 0,
        }
    }
}

impl Default for Spirit {
    fn default() -> Self {
        Self::new()
    }
}

/// Advance the inner life by `real_dt` seconds of real time (not scaled by
/// `time_speed`). Called from `TimeSystem::advance`, so the game loop, the
/// screen-off sleep steps and the balance simulator all drive it the same
/// way.
pub fn advance(ctx: &mut GameContext, real_dt: f32) {
    ctx.spirit.clock.advance(real_dt);
}

/// A new cat moved in: a fresh inner life. The device's sense of real time
/// carries on (it's the same room, the same player); the entropy pool is
/// kept too, since it only ever gains.
pub fn reset_for_new_pet(ctx: &mut GameContext) {
    let clock = ctx.spirit.clock;
    let pool = ctx.spirit.pool;
    ctx.spirit = Spirit::new();
    ctx.spirit.clock = clock;
    ctx.spirit.pool = pool;
}

/// Real seconds between RTC marks from the game loop.
const MARK_EVERY_SECS: u32 = 5;

/// Mark the clock against the RTC timer (RTC RAM, no flash), so the next
/// boot can measure how long the device was off. Called after each save
/// and, through [`maybe_mark_clock`], every few seconds. Does nothing
/// without an RTC (desktop), so the simulator never touches the record,
/// and nothing while storage is locked: the mark belongs to the unreadable
/// cat being kept, not to the empty context on screen.
pub fn mark_clock(ctx: &mut GameContext) {
    if crate::storage::is_locked() {
        return;
    }
    if let Some(rtc) = time::rtc_us() {
        persist::clock_mark_set(ctx.spirit.clock.secs(), rtc);
        ctx.spirit.marked_at = ctx.spirit.clock.secs();
    }
}

/// [`mark_clock`], if the last mark is a few seconds old.
pub fn maybe_mark_clock(ctx: &mut GameContext) {
    let secs = ctx.spirit.clock.secs();
    if secs.wrapping_sub(ctx.spirit.marked_at) >= MARK_EVERY_SECS {
        mark_clock(ctx);
    }
}

/// At boot, after the save (if any) is loaded: account for the time the
/// device spent off. Without a save the clock still picks up the device's
/// time from the mark, so a new cat lives in the same days as the last.
pub fn resume_after_boot(ctx: &mut GameContext) -> clock::BootGap {
    let saved = ctx.spirit.clock.secs();
    let gap = match (persist::clock_mark_peek(), time::rtc_us()) {
        (Some((mark_secs, mark_rtc)), Some(now)) => {
            match clock::gap_from_rtc(saved, mark_secs, mark_rtc, now) {
                Some(s) => clock::BootGap::Known(s),
                None => clock::BootGap::Unknown,
            }
        }
        _ => clock::BootGap::Unknown,
    };
    ctx.spirit.clock.resume(gap);
    println!(
        "[Spirit] Clock resumed at {} s ({:?}); continuous for {} s",
        ctx.spirit.clock.secs(),
        gap,
        ctx.spirit.clock.continuous_secs()
    );
    mark_clock(ctx);
    gap
}
