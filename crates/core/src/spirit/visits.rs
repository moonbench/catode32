//! The player's comings and goings, as the cat comes to expect them.
//!
//! Every button press tells the cat its person is here
//! ([`on_player_active`]). A press after [`VISIT_GAP_SECS`] of nobody is a
//! *visit*, and the cat weighs it against what it expected:
//!
//! - **How long you were gone**, against the gaps it's used to (an
//!   [`Expectation`] of the gap's log, so 2 h vs 4 h counts like 8 h vs
//!   16 h).
//! - **What hour you came**, against the [`Rhythm`] of your usual visits.
//!
//! What it makes of that becomes the [`Greeting`] it gives you
//! (`behavior::wake_greeting`): a reunion after a long time, a sulk after a
//! long time unloved, a sleepy stretch for the usual morning visit, a
//! startle when woken at an hour nobody ever comes.
//!
//! Knowing your hours, the cat sometimes *waits* for you: when a visit is
//! due and the screen is off, it may sit facing out of the screen for a
//! while ([`anticipate`]), so some mornings you find it already looking at
//! you. Gentle on purpose: only at hours it truly expects you, only
//! sometimes, more for loyal and loved cats, and not again for a while.

#[cfg(not(feature = "desktop"))]
use micromath::F32Ext;

use super::clock::{DAY_SECS, HOUR_SECS};
use super::expect::Expectation;
use super::rhythm::Rhythm;
use crate::context::GameContext;

/// Real seconds without a press after which the next press is a visit.
/// Longer than the screen's sleep timeout, so a visit always finds the
/// screen asleep.
pub const VISIT_GAP_SECS: u32 = 10 * 60;
/// Real seconds after a press during which the player counts as here.
pub const PRESENT_SECS: u32 = 5 * 60;
/// Real seconds of unbroken time-keeping before the cat trusts its sense of
/// your hours.
pub const ROUTINE_TRUST_SECS: u32 = 3 * DAY_SECS;
/// A gap this many standard deviations past the usual is a long absence.
pub const LONG_ABSENCE_Z: f32 = 1.5;
/// ...and it has to be at least this long, too.
pub const LONG_ABSENCE_MIN_SECS: u32 = 3 * HOUR_SECS;
/// A gap this many standard deviations short of the usual is a surprise
/// early return.
pub const EARLY_Z: f32 = -1.5;
/// Real seconds between two waits (or two thoughts of waiting).
pub const WAIT_COOLDOWN_SECS: u32 = 20 * 60;
/// A wait older than this is over, whatever happened to it.
pub const WAIT_STALE_SECS: u32 = 20 * 60;

/// What the cat makes of a visit.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Greeting {
    /// Nothing out of the ordinary.
    Plain,
    /// You came when it expected you (or waited for you).
    Expected,
    /// You came back much sooner than usual.
    Early,
    /// You were gone much longer than usual, and it missed you.
    Reunion,
    /// You were gone much longer than usual, and it felt it.
    Sulk,
    /// Woken at an hour nobody ever comes.
    Startle,
}

impl Greeting {
    pub fn label(self) -> &'static str {
        match self {
            Greeting::Plain => "plain",
            Greeting::Expected => "expected",
            Greeting::Early => "early",
            Greeting::Reunion => "reunion",
            Greeting::Sulk => "sulk",
            Greeting::Startle => "startle",
        }
    }
}

/// What the cat knows of the player's visits. Saved.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Visits {
    /// Clock seconds at the player's last press; 0 when unknown.
    pub last_seen: u32,
    /// The usual gap between visits: log2 of the gap in minutes.
    pub gap: Expectation,
    /// The hours the player usually comes.
    pub rhythm: Rhythm,
}

/// Default gap: about four hours, give or take a factor of three.
pub const fn default_gap() -> Expectation {
    Expectation::new(7.9, 1.5, 0.5)
}

impl Visits {
    pub const fn new() -> Self {
        Self {
            last_seen: 0,
            gap: default_gap(),
            rhythm: Rhythm::new(),
        }
    }

    /// The cat lost track of time: its hours start over, and how long ago
    /// the player was here is unknown.
    pub fn lose_track(&mut self, day: u32) {
        self.rhythm.clear(day);
        self.last_seen = 0;
    }
}

impl Default for Visits {
    fn default() -> Self {
        Self::new()
    }
}

/// How bonded the cat is to its person, 0..1, from loyalty and affection.
pub fn bond(ctx: &GameContext) -> f32 {
    (((ctx.loyalty + ctx.affection) * 0.5 - 30.0) / 60.0).clamp(0.0, 1.0)
}

/// Whether the player has pressed something in the last few minutes.
pub fn player_here(ctx: &GameContext) -> bool {
    let v = &ctx.spirit.visits;
    v.last_seen != 0 && ctx.spirit.clock.secs().saturating_sub(v.last_seen) < PRESENT_SECS
}

/// Whether the cat trusts what it has learned about the player's hours.
pub fn knows_routine(ctx: &GameContext) -> bool {
    ctx.spirit.clock.continuous_secs() >= ROUTINE_TRUST_SECS && ctx.spirit.visits.rhythm.has_routine()
}

/// The player pressed something. Call on every press (and once on a wake).
pub fn on_player_active(ctx: &mut GameContext) {
    let now = ctx.spirit.clock.secs().max(1);
    let last = ctx.spirit.visits.last_seen;
    if last != 0 && now.saturating_sub(last) >= VISIT_GAP_SECS {
        visit(ctx, now - last);
    }
    ctx.spirit.visits.last_seen = now;
}

/// A visit after `gap` real seconds away: compare, learn, appraise.
fn visit(ctx: &mut GameContext, gap: u32) {
    let hour = ctx.spirit.clock.hour();
    let day = ctx.spirit.clock.day();
    let routine = knows_routine(ctx);
    let usual_hour = ctx.spirit.visits.rhythm.expects_near(hour);
    let odd_hour = routine && !usual_hour;

    let x = (gap as f32 / 60.0).max(1.0).log2();
    // Curious cats revise their expectations faster.
    let alpha = 0.1 + 0.1 * (ctx.curiosity / 100.0).clamp(0.0, 1.0);
    let z = ctx.spirit.visits.gap.observe(x, alpha);
    ctx.spirit.visits.rhythm.credit(day, hour);

    let waited = ctx.spirit.waiting
        && ctx.spirit.clock.secs().saturating_sub(ctx.spirit.waited_at) <= WAIT_STALE_SECS;
    let bond = bond(ctx);
    let courage = (ctx.courage / 100.0).clamp(0.0, 1.0);
    let neglected = ctx.affection < 35.0 || ctx.fulfillment < 30.0;
    let affect = &mut ctx.spirit.affect;

    let greeting = if z >= LONG_ABSENCE_Z && gap >= LONG_ABSENCE_MIN_SECS {
        if neglected {
            Greeting::Sulk
        } else {
            affect.excite(0.4 + 0.4 * bond);
            super::moments::happened(ctx, super::moments::Kind::Reunion, 0.2 + 0.2 * bond + 0.1 * z);
            Greeting::Reunion
        }
    } else if waited {
        affect.excite(0.3 + 0.3 * bond);
        Greeting::Expected
    } else if odd_hour {
        let timid = 1.0 - courage;
        affect.alarm(0.5 * timid);
        if courage < 0.4 && crate::rand::rand_bool(&mut ctx.rng, timid) {
            Greeting::Startle
        } else {
            Greeting::Plain
        }
    } else if usual_hour && routine {
        Greeting::Expected
    } else if z <= EARLY_Z {
        affect.excite(0.2);
        Greeting::Early
    } else {
        Greeting::Plain
    };

    log!(
        Spirit, "the player is back after {} min (z {:.2}) at hour {}: {}",
        gap / 60,
        z,
        hour,
        greeting.label()
    );
    ctx.spirit.greeting = Some(greeting);
    ctx.spirit.last_greeting = Some(greeting);
    ctx.spirit.last_gap = gap;
    ctx.pending_wake_greeting = true;
}

/// Whether the cat starts waiting for the player now (screen off, a visit
/// due). Sets the waiting flag that `IdleBehavior` reads.
pub fn anticipate(ctx: &mut GameContext) -> bool {
    let now = ctx.spirit.clock.secs();
    if ctx.spirit.waiting {
        // A wait that never got going (pre-empted before Idle started)
        // mustn't block waiting for good.
        if now.saturating_sub(ctx.spirit.waited_at) > WAIT_STALE_SECS {
            ctx.spirit.waiting = false;
        }
        return false;
    }
    if ctx.visit.is_some() || player_here(ctx) || !knows_routine(ctx) {
        return false;
    }
    let hour = ctx.spirit.clock.hour();
    let minute = (now % HOUR_SECS) / 60;
    let rhythm = &ctx.spirit.visits.rhythm;
    let due = rhythm.expects(hour) || (minute >= 40 && rhythm.expects((hour + 1) % 24));
    if !due {
        return false;
    }
    let waited_at = ctx.spirit.waited_at;
    if waited_at != 0 && now.saturating_sub(waited_at) < WAIT_COOLDOWN_SECS {
        return false;
    }
    if ctx.sickness >= 2.0 || ctx.energy < 25.0 || ctx.fullness < 25.0 {
        return false;
    }
    let p = 0.1 + 0.3 * bond(ctx);
    if !crate::rand::rand_bool(&mut ctx.rng, p) {
        // Don't reroll on every pick this hour.
        ctx.spirit.waited_at = now.max(1);
        return false;
    }
    log!(Spirit, "waiting for the player (hour {})", hour);
    ctx.spirit.waiting = true;
    ctx.spirit.waited_at = now.max(1);
    true
}
