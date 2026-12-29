//! The cat's hidden inner state: how it feels, moment to moment and over
//! the day. Never shown as a number or a word; it only leaks out through
//! what the cat does.
//!
//! Two layers, after the psychology of core affect (Russell, Barrett):
//!
//! - **Core affect**, fast (minutes): *valence* (−1 unpleasant .. +1
//!   pleasant) and *arousal* (0 drowsy .. 1 keyed up). Valence drifts
//!   toward how the cat's life is going right now (its needs, the weather
//!   against its favourite, company on a playdate, its mood, what's on its
//!   mind) and is nudged
//!   by care. Arousal drifts toward its energy and playfulness, and sinks
//!   while it sleeps. The surprise feelings ([`super::affect`]) ride on
//!   top: excitement lifts both, alarm darkens valence and lifts arousal.
//! - **Mood**, slow (hours): the running colour of valence. A good day
//!   leaves a good mood that colours the next hours; a rough one lingers.
//!
//! And the **weather of the mind**: a slow random drift (an
//! Ornstein–Uhlenbeck process on hours, drawn from the cat's stirred RNG),
//! so now and then it's a little bright or a little wistful for no reason
//! anyone can see.
//!
//! What leaks out ([`lean`], used by `affect::priority_scale`, and the idle
//! poses and pacing in `behaviors::idle`):
//!
//! | feels      | valence | arousal | leans toward               |
//! |------------|---------|---------|----------------------------|
//! | elated     | +       | high    | zoomies, play, talking     |
//! | content    | +       | low     | lounging, grooming, naps   |
//! | distressed | −       | high    | pacing, hiding, crying out |
//! | glum       | −       | low     | sulking, naps; less play   |

#[cfg(not(feature = "desktop"))]
use micromath::F32Ext;

use crate::behavior::BehaviorId;
use crate::care_memory::CareKind;
use crate::context::GameContext;

/// Real seconds between mood updates.
pub const TICK_SECS: f32 = 5.0;
/// Half-lives, in real seconds.
pub const CORE_HALF_LIFE: f32 = 10.0 * 60.0;
/// Arousal settles faster asleep.
pub const ASLEEP_AROUSAL_HALF_LIFE: f32 = 2.0 * 60.0;
pub const MOOD_HALF_LIFE: f32 = 6.0 * 3600.0;
/// Time scale and spread of the weather of the mind.
pub const DRIFT_TAU: f32 = 2.0 * 3600.0;
pub const DRIFT_SD: f32 = 0.15;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Mood {
    /// Core valence, −1..1, before the surprise feelings.
    pub valence: f32,
    /// Core arousal, 0..1, before the surprise feelings.
    pub arousal: f32,
    /// Slow mood, −1..1.
    pub mood: f32,
    /// Weather of the mind, about ±[`DRIFT_SD`].
    pub drift: f32,
    /// Real seconds toward the next tick (RAM only).
    acc: f32,
    /// The last feeling logged, and real seconds before the next may be
    /// (RAM only).
    logged: &'static str,
    log_rest: f32,
}

/// Least real seconds between logged feelings, so one hovering between two
/// doesn't fill the log.
const LOG_REST_SECS: f32 = 600.0;

impl Mood {
    pub const fn new() -> Self {
        Self {
            valence: 0.0,
            arousal: 0.35,
            mood: 0.0,
            drift: 0.0,
            acc: 0.0,
            logged: "",
            log_rest: 0.0,
        }
    }

    /// Rebuild from saved values.
    pub fn from_saved(valence: f32, arousal: f32, mood: f32, drift: f32) -> Self {
        Self {
            valence: valence.clamp(-1.0, 1.0),
            arousal: arousal.clamp(0.0, 1.0),
            mood: mood.clamp(-1.0, 1.0),
            drift: drift.clamp(-1.0, 1.0),
            acc: 0.0,
            logged: "",
            log_rest: 0.0,
        }
    }
}

impl Default for Mood {
    fn default() -> Self {
        Self::new()
    }
}

/// −1..1 from a 0..100 stat, 50 being neither.
fn centred(v: f32) -> f32 {
    ((v - 50.0) / 50.0).clamp(-1.0, 1.0)
}

/// How life is going right now, by the cat's needs: −1..1.
fn condition(ctx: &GameContext) -> f32 {
    let needs = 0.25 * centred(ctx.fullness)
        + 0.15 * centred(ctx.comfort)
        + 0.2 * centred(ctx.affection)
        + 0.1 * centred(ctx.cleanliness)
        + 0.15 * centred(ctx.fulfillment)
        + 0.15 * centred(ctx.energy);
    (needs - 0.08 * ctx.sickness).clamp(-1.0, 1.0)
}

pub(crate) fn asleep(ctx: &GameContext) -> bool {
    matches!(ctx.current_behavior_name, Some("sleeping") | Some("napping"))
}

/// Where core valence is heading.
fn valence_target(ctx: &GameContext) -> f32 {
    let m = &ctx.spirit.mood;
    let mut t = 0.6 * condition(ctx) + 0.25 * m.mood + m.drift + (ctx.serenity - 50.0) / 250.0;
    // Its favourite weather is a small joy.
    if crate::behaviors::common::fav_weather_bonus(ctx).0 > 0.0 {
        t += 0.1;
    }
    // Company: sociable cats light up on a playdate; shy ones less so.
    if ctx.visit.is_some() {
        t += (ctx.sociability - 45.0) / 300.0;
    }
    // What's on its mind.
    t += super::brain::mood_pull(ctx);
    t.clamp(-1.0, 1.0)
}

/// Where core arousal is heading.
fn arousal_target(ctx: &GameContext) -> f32 {
    if asleep(ctx) {
        return 0.05;
    }
    (0.35 + 0.25 * centred(ctx.energy) + 0.15 * centred(ctx.playfulness) + 0.4 * urgency(ctx))
        .clamp(0.0, 1.0)
}

/// 0..1: how hard an unmet bodily need nags. Hunger and discomfort stir
/// a cat up (sickness does the opposite, so it isn't here).
fn urgency(ctx: &GameContext) -> f32 {
    const NAGS_BELOW: f32 = 35.0;
    let deficit = |v: f32| ((NAGS_BELOW - v) / NAGS_BELOW).clamp(0.0, 1.0);
    deficit(ctx.fullness).max(0.7 * deficit(ctx.comfort))
}

fn approach(v: &mut f32, target: f32, dt: f32, half_life: f32) {
    let keep = (0.5f32).powf(dt / half_life);
    *v = target + (*v - target) * keep;
}

/// A rough standard normal from three uniforms (sum of uniforms).
fn normal(rng: &mut u32) -> f32 {
    let s = crate::rand::rand_f32(rng) + crate::rand::rand_f32(rng) + crate::rand::rand_f32(rng);
    (s - 1.5) * 2.0
}

/// Advance by `real_dt` real seconds. Works in [`TICK_SECS`] steps.
pub fn advance(ctx: &mut GameContext, real_dt: f32) {
    ctx.spirit.mood.acc += real_dt;
    while ctx.spirit.mood.acc >= TICK_SECS {
        ctx.spirit.mood.acc -= TICK_SECS;
        tick(ctx, TICK_SECS);
    }
}

fn tick(ctx: &mut GameContext, dt: f32) {
    let vt = valence_target(ctx);
    let at = arousal_target(ctx);
    let arousal_half_life = if asleep(ctx) { ASLEEP_AROUSAL_HALF_LIFE } else { CORE_HALF_LIFE };
    // The weather of the mind: mean-reverting, with a random push sized so
    // it spreads to about ±DRIFT_SD.
    let push = DRIFT_SD * (2.0 * dt / DRIFT_TAU).sqrt() * normal(&mut ctx.rng);
    let felt = valence(ctx);

    let m = &mut ctx.spirit.mood;
    approach(&mut m.valence, vt, dt, CORE_HALF_LIFE);
    approach(&mut m.arousal, at, dt, arousal_half_life);
    approach(&mut m.mood, felt, dt, MOOD_HALF_LIFE);
    m.drift = (m.drift * (1.0 - dt / DRIFT_TAU) + push).clamp(-0.5, 0.5);
    log_feeling(ctx, dt);
}

/// Log how it feels when that has changed.
fn log_feeling(ctx: &mut GameContext, dt: f32) {
    let m = &mut ctx.spirit.mood;
    m.log_rest = (m.log_rest - dt).max(0.0);
    if m.log_rest > 0.0 {
        return;
    }
    let now = feeling(ctx);
    let was = core::mem::replace(&mut ctx.spirit.mood.logged, now);
    if now == was {
        return;
    }
    ctx.spirit.mood.log_rest = LOG_REST_SECS;
    log!(
        Mood, "feels {} (valence {:+.2}, arousal {:.2}; mood {:+.2}, drift {:+.2})",
        now, valence(ctx), arousal(ctx), ctx.spirit.mood.mood, ctx.spirit.mood.drift
    );
}

/// How pleasant things feel right now, −1..1: core valence with the
/// surprise feelings on top.
pub fn valence(ctx: &GameContext) -> f32 {
    let a = &ctx.spirit.affect;
    let c = &ctx.spirit.curiosity;
    let timid = 1.0 - (ctx.courage / 100.0).clamp(0.0, 1.0);
    (ctx.spirit.mood.valence + 0.4 * a.excitement - 0.5 * a.alarm + 0.1 * a.interest.max(c.fascination)
        - 0.3 * timid * c.overwhelm)
        .clamp(-1.0, 1.0)
}

/// How keyed up it is right now, 0..1.
pub fn arousal(ctx: &GameContext) -> f32 {
    let a = &ctx.spirit.affect;
    let c = &ctx.spirit.curiosity;
    (ctx.spirit.mood.arousal
        + 0.5 * a.excitement.max(a.alarm)
        + 0.2 * a.interest.max(c.fascination)
        + 0.35 * c.overwhelm)
        .clamp(0.0, 1.0)
}

/// The four ways of feeling (each 0..1, at most two non-zero).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Quadrants {
    pub elated: f32,
    pub content: f32,
    pub distressed: f32,
    pub glum: f32,
}

pub fn quadrants(ctx: &GameContext) -> Quadrants {
    let v = valence(ctx);
    let a = arousal(ctx);
    let pos = v.max(0.0);
    let neg = (-v).max(0.0);
    let hi = ((a - 0.5) * 2.0).max(0.0);
    let lo = ((0.5 - a) * 2.0).max(0.0);
    Quadrants {
        elated: pos * hi,
        content: pos * lo,
        distressed: neg * hi,
        glum: neg * lo,
    }
}

/// Plain name of the strongest feeling (debug page, balance report).
pub fn feeling(ctx: &GameContext) -> &'static str {
    let q = quadrants(ctx);
    let strongest = q.elated.max(q.content).max(q.distressed).max(q.glum);
    if strongest < 0.05 {
        "calm"
    } else if strongest == q.elated {
        "elated"
    } else if strongest == q.content {
        "content"
    } else if strongest == q.distressed {
        "distressed"
    } else {
        "glum"
    }
}

/// How the cat's feelings lean on behaviour `id`, as a share of its
/// priority to take off (negative adds). Combined and clamped in
/// `affect::priority_scale`.
pub fn lean(id: BehaviorId, ctx: &GameContext) -> f32 {
    let q = quadrants(ctx);
    let pos = valence(ctx).max(0.0);
    match id {
        BehaviorId::Zoomies | BehaviorId::Playing => 0.3 * q.elated - 0.2 * q.glum,
        BehaviorId::Vocalizing => 0.2 * q.elated + 0.25 * q.distressed,
        BehaviorId::Pacing => 0.3 * q.distressed,
        BehaviorId::Hiding => 0.2 * q.distressed,
        BehaviorId::Lounging | BehaviorId::SelfGrooming => 0.3 * q.content,
        BehaviorId::Napping => 0.2 * q.content + 0.2 * q.glum,
        BehaviorId::Sulking => 0.35 * q.glum - 0.2 * pos,
        _ => 0.0,
    }
}

/// The player cared for the cat (`fresh` is how new this kind of care is,
/// 0..1, from `care_memory`): a lift in how it feels right now.
pub fn on_care(ctx: &mut GameContext, kind: CareKind, fresh: f32) {
    let (lift, rouse) = match kind {
        CareKind::Affection => (0.25, 0.0),
        CareKind::Play => (0.2, 0.2),
        CareKind::Minigame => (0.1, 0.15),
        CareKind::Feed => (0.12, 0.0),
        CareKind::Groom => (0.1, 0.0),
        CareKind::Attention => (0.1, 0.05),
        CareKind::Train => (0.06, 0.1),
        CareKind::Vacation => (0.3, 0.1),
        // Good for it, but nobody enjoys the vet.
        CareKind::Vet => (-0.1, 0.2),
        CareKind::Store | CareKind::OwnPlay => (0.0, 0.0),
    };
    let m = &mut ctx.spirit.mood;
    m.valence = (m.valence + lift * fresh).clamp(-1.0, 1.0);
    m.arousal = (m.arousal + rouse * fresh).clamp(0.0, 1.0);
}
