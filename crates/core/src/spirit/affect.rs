//! Short-lived feelings stirred by surprise, and how they lean on what the
//! cat does next.
//!
//! - **Excitement:** a good surprise (you came back after a long time, you
//!   came when it was waiting for you). Fades over minutes. Leans toward
//!   zoomies, play and talking.
//! - **Alarm:** a bad surprise (somewhere strange, woken at an hour nobody
//!   ever comes). Fades fast. Leans toward startling and hiding.
//! - **Interest:** something new and learnable (a new place, a new toy).
//!   Fades over half an hour. Leans toward investigating, sniffing and
//!   watching.
//!
//! RAM only: a reboot is a fresh moment. The cat's lasting mood is phase 3.
//! All leaning goes through [`priority_scale`], which multiplies a
//! behaviour's priority (lower wins) and is clamped so these feelings tip
//! choices without ever deciding them outright.

#[cfg(not(feature = "desktop"))]
use micromath::F32Ext;

use crate::behavior::BehaviorId;
use crate::context::GameContext;

/// Half-lives, in real seconds.
pub const EXCITEMENT_HALF_LIFE: f32 = 600.0;
pub const ALARM_HALF_LIFE: f32 = 300.0;
pub const INTEREST_HALF_LIFE: f32 = 1800.0;

/// Range of [`priority_scale`].
pub const SCALE_MIN: f32 = 0.75;
pub const SCALE_MAX: f32 = 1.3;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Affect {
    pub excitement: f32,
    pub alarm: f32,
    pub interest: f32,
    /// Real seconds until thunder may startle the cat again
    /// (`behaviors::startled::thunder`).
    pub thunder_rest: f32,
}

impl Affect {
    pub const fn new() -> Self {
        Self {
            excitement: 0.0,
            alarm: 0.0,
            interest: 0.0,
            thunder_rest: 0.0,
        }
    }

    pub fn decay(&mut self, real_dt: f32) {
        fn fade(v: &mut f32, dt: f32, half_life: f32) {
            if *v > 0.0 {
                *v *= (0.5f32).powf(dt / half_life);
                if *v < 0.001 {
                    *v = 0.0;
                }
            }
        }
        fade(&mut self.excitement, real_dt, EXCITEMENT_HALF_LIFE);
        fade(&mut self.alarm, real_dt, ALARM_HALF_LIFE);
        fade(&mut self.interest, real_dt, INTEREST_HALF_LIFE);
        self.thunder_rest = (self.thunder_rest - real_dt).max(0.0);
    }

    pub fn excite(&mut self, amount: f32) {
        self.excitement = (self.excitement + amount).clamp(0.0, 1.0);
        detail!(Spirit, "excited: +{:.2}, now {:.2}", amount, self.excitement);
    }
    pub fn alarm(&mut self, amount: f32) {
        self.alarm = (self.alarm + amount).clamp(0.0, 1.0);
        detail!(Spirit, "alarmed: +{:.2}, now {:.2}", amount, self.alarm);
    }
    pub fn interest(&mut self, amount: f32) {
        self.interest = (self.interest + amount).clamp(0.0, 1.0);
        detail!(Spirit, "interested: +{:.2}, now {:.2}", amount, self.interest);
    }
}

/// How the cat's inner state leans on behaviour `id`: a multiplier on its
/// priority (lower wins, so below 1 makes it more likely). The surprise
/// feelings here, its mood, its habits and what's on its mind
/// (`brain::lean`) together, clamped.
pub fn priority_scale(id: BehaviorId, ctx: &GameContext) -> f32 {
    let [surprise, mood, habits, brain] = leans(id, ctx);
    let lean = surprise.1 + mood.1 + habits.1 + brain.1;
    (1.0 - lean).clamp(SCALE_MIN, SCALE_MAX)
}

/// Each part of [`priority_scale`]'s lean on `id`, named for the log.
pub fn leans(id: BehaviorId, ctx: &GameContext) -> [(&'static str, f32); 4] {
    let a = &ctx.spirit.affect;
    [
        ("surprise", surprise_lean(id, a, ctx.spirit.curiosity.fascination) + overwhelm_lean(id, ctx)),
        ("mood", super::mood::lean(id, ctx)),
        ("habit", super::habits::lean(id, ctx)),
        ("brain", super::brain::lean(id, ctx)),
    ]
}

/// Excitement, alarm, and interest (or fascination with a place it's
/// learning, whichever is stronger).
fn surprise_lean(id: BehaviorId, a: &Affect, fascination: f32) -> f32 {
    let interest = a.interest.max(fascination);
    match id {
        BehaviorId::Zoomies | BehaviorId::Playing => 0.35 * a.excitement,
        BehaviorId::Vocalizing => 0.25 * a.excitement,
        BehaviorId::Startled => 0.4 * a.alarm,
        BehaviorId::Hiding => 0.3 * a.alarm,
        BehaviorId::Investigating | BehaviorId::Sniffing => 0.3 * interest,
        BehaviorId::Observing => 0.2 * interest,
        // Hard to settle down excited or alarmed.
        BehaviorId::Sleeping | BehaviorId::Napping | BehaviorId::Lounging => {
            -0.25 * a.excitement.max(a.alarm)
        }
        _ => 0.0,
    }
}

/// Overwhelmed (`curiosity`): a timid cat hides and paces, a bold one sits
/// back and watches; neither goes poking about or settles easily.
fn overwhelm_lean(id: BehaviorId, ctx: &GameContext) -> f32 {
    let ov = ctx.spirit.curiosity.overwhelm;
    if ov <= 0.0 {
        return 0.0;
    }
    let bold = (ctx.courage / 100.0).clamp(0.0, 1.0);
    let timid = 1.0 - bold;
    ov * match id {
        BehaviorId::Hiding => 0.35 * timid,
        BehaviorId::Pacing => 0.25 * timid,
        BehaviorId::Observing => 0.3 * bold,
        BehaviorId::Investigating | BehaviorId::Sniffing => -0.2,
        BehaviorId::Sleeping | BehaviorId::Napping | BehaviorId::Lounging => -0.15,
        _ => 0.0,
    }
}
