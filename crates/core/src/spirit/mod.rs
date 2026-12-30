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
//! - [`expect`] and [`rhythm`]: how the cat learns what to expect, of a
//!   quantity and of the hours of the day.
//! - [`visits`]: the player's comings and goings, the greeting a visit gets,
//!   and waiting for the player at the usual hour.
//! - [`novelty`]: new places, and new things at home.
//! - [`curiosity`]: curiosity as learning progress: fascinated by a place
//!   it's learning, overwhelmed by one it can't, drawn to stale rooms.
//! - [`habits`] and [`moments`]: path dependence: leanings, likings and
//!   favourite spots learned from how things went, and the few moments
//!   that stood out (dreamt of, remembered a year on; coming home kept
//!   for life).
//! - [`affect`]: the excitement, alarm and interest that surprise stirs,
//!   and how they lean on behaviour choice ([`affect::priority_scale`]).
//! - [`mood`]: the hidden inner state: core affect (valence, arousal), a
//!   slow mood, and the weather of the mind.
//! - [`mind`]: the problems it really works out while it thinks hard, and
//!   its lifelong hunt for a better hash.
//! - [`brain`] and [`senses`]: a few neurons that learn, fuzzily, which
//!   kinds of thing go together in this cat's life.
//!
//! Saved in the pet section (`save_v1`, `pet::SPIRIT_*`). A save without
//! them loads as a fresh, neutral spirit.

pub mod affect;
pub mod brain;
pub mod clock;
pub mod curiosity;
pub mod entropy;
pub mod expect;
pub mod habits;
pub mod mind;
pub mod moments;
pub mod mood;
pub mod novelty;
pub mod rhythm;
pub mod senses;
pub mod visits;

pub use affect::priority_scale;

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
    /// The pool after each of the last few stirs (RAM only, debug page).
    pub stir_log: entropy::StirLog,
    /// Clock reading at the last RTC mark (RAM only).
    marked_at: u32,
    /// Short-lived feelings (RAM only).
    pub affect: affect::Affect,
    /// Core affect, mood and the weather of the mind. Saved.
    pub mood: mood::Mood,
    /// The player's visits: last seen, usual gap, usual hours. Saved.
    pub visits: visits::Visits,
    /// What places usually hold. Saved.
    pub place: novelty::PlaceSense,
    /// Fascination, overwhelm, and how stale each room is (RAM only).
    pub curiosity: curiosity::Curiosity,
    /// Leanings, likings and favourite spots. Saved.
    pub habits: habits::Habits,
    /// The moments that stood out. Saved.
    pub moments: moments::Moments,
    /// What it's thinking about, and its hash records. Records saved.
    pub mind: mind::Mind,
    /// What goes with what, as a few neurons see it. Kept cells saved.
    pub brain: brain::Brain,
    /// The real day habits were last faded to. Saved with habits; `None`
    /// until known (then nothing fades for days not lived here). Moments
    /// keep their own, in game days (`moments::Moments::rolled`).
    pub faded_day: Option<u32>,
    /// Things the cat has had. Saved.
    pub seen: novelty::Seen,
    /// The greeting the next wake reaction should give (RAM only).
    pub greeting: Option<visits::Greeting>,
    /// Last greeting and visit gap, for the debug page (RAM only).
    pub last_greeting: Option<visits::Greeting>,
    pub last_gap: u32,
    /// Waiting for the player right now (RAM only; `IdleBehavior` reads it).
    pub waiting: bool,
    /// Clock seconds when it last considered waiting (RAM only).
    pub waited_at: u32,
}

impl Spirit {
    pub const fn new() -> Self {
        Self {
            clock: clock::RealClock::new(),
            pool: 0,
            stirs: 0,
            last_stir: entropy::Source::None,
            stir_log: entropy::StirLog::new(),
            marked_at: 0,
            affect: affect::Affect::new(),
            mood: mood::Mood::new(),
            visits: visits::Visits::new(),
            place: novelty::PlaceSense::new(),
            curiosity: curiosity::Curiosity::new(),
            habits: habits::Habits::new(),
            moments: moments::Moments::new(),
            mind: mind::Mind::new(),
            brain: brain::Brain::new(),
            faded_day: None,
            seen: novelty::Seen::new(),
            greeting: None,
            last_greeting: None,
            last_gap: 0,
            waiting: false,
            waited_at: 0,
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
    let sp = &mut ctx.spirit;
    sp.clock.advance(real_dt);
    sp.affect.decay(real_dt);
    let day = sp.clock.day();
    if sp.visits.rhythm.day() != day {
        sp.visits.rhythm.roll_to(day);
    }
    match sp.faded_day {
        Some(d) if d < day => {
            sp.habits.fade(day - d);
            sp.brain.fade(day - d);
            sp.faded_day = Some(day);
        }
        Some(_) => {}
        None => sp.faded_day = Some(day),
    }
    moments::advance(ctx);
    moments::watch(ctx);
    curiosity::advance(ctx, real_dt);
    mood::advance(ctx, real_dt);
    brain::advance(ctx, real_dt);
}

/// A new cat moved in: a fresh inner life. The device's sense of real time
/// carries on (it's the same room, the same player); the entropy pool is
/// kept too, since it only ever gains. Everything learned starts over: a
/// new cat has to learn its person's hours for itself.
pub fn reset_for_new_pet(ctx: &mut GameContext) {
    let clock = ctx.spirit.clock;
    let pool = ctx.spirit.pool;
    ctx.spirit = Spirit::new();
    ctx.spirit.clock = clock;
    ctx.spirit.pool = pool;
    ctx.spirit.visits.rhythm.clear(clock.day());
}

/// Real seconds between RTC marks from the game loop.
const MARK_EVERY_SECS: u32 = 5;

/// Mark the clock against the RTC timer (RTC RAM, no flash), so the next
/// boot can measure how long the device was off, and note the brain's cells
/// beside it. Called after each save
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
        brain::note(ctx);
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
    moments::ensure_adoption(ctx);
    brain::recall(ctx);
    let day = ctx.spirit.clock.day();
    if gap == clock::BootGap::Unknown {
        ctx.spirit.visits.lose_track(day);
    } else {
        ctx.spirit.visits.rhythm.roll_to(day);
    }
    log!(
        Spirit, "clock resumed at {} s ({:?}); continuous for {} s",
        ctx.spirit.clock.secs(),
        gap,
        ctx.spirit.clock.continuous_secs()
    );
    mark_clock(ctx);
    gap
}
