//! Curiosity as learning progress.
//!
//! What draws a curious mind isn't what's new, it's what it is *getting
//! better at*: a world it can learn. Raw novelty would leave the cat
//! mesmerised by noise (the "noisy TV"); learning progress doesn't.
//!
//! **Places.** Each scan says what share of what it heard is brand new and
//! what share the cat has heard before but is still learning
//! ([`places::strangeness`]). A new place that stays put is mostly being
//! learned for its first few scans, until `places` takes its sources as
//! familiar: the cat is *fascinated*, and it fades as the place becomes
//! known. A place where everything is new every time (a busy street, a
//! crowd of phones) can't be learned: scan after scan of far more newness
//! than the cat is used to, and nothing being learned, is *overwhelm*.
//! Timid cats hide and pace; bold ones sit and watch. A cat that lives
//! somewhere busy gets used to it, since "used to" is the place sense's
//! running expectation of newness.
//!
//! **Rooms.** What the cat knows of a room grows stale while it's
//! elsewhere (plants grow, the weather turns, things move). A curious cat
//! is drawn to the rooms it hasn't checked for a while and has a sniff
//! around when it gets there: going where there's most to learn.
//!
//! RAM only: a reboot is a fresh moment, and the rooms count as just seen.

#[cfg(not(feature = "desktop"))]
use micromath::F32Ext;

use crate::context::GameContext;
use crate::places::Strangeness;
use crate::scene::SceneId;

/// Half-lives, in real seconds. Scans come about hourly, so these carry a
/// feeling from one scan to the next.
pub const FASCINATION_HALF_LIFE: f32 = 90.0 * 60.0;
pub const OVERWHELM_HALF_LIFE: f32 = 90.0 * 60.0;
/// Share of a scan being learned that makes a place worth learning.
pub const LEARNING_COUNTS: f32 = 0.25;
/// How much more newness than usual, two scans running, overwhelms.
pub const OVERWHELM_EXCESS: f32 = 0.3;
/// What the cat knows of a room is half stale after this long away.
pub const ROOM_STALE_HALF_LIFE: f32 = 3.0 * 3600.0;

/// The rooms the cat lives in and patrols.
const ROOMS: [SceneId; 8] = [
    SceneId::Inside,
    SceneId::Bedroom,
    SceneId::Kitchen,
    SceneId::Outside,
    SceneId::Treehouse,
    SceneId::Garage,
    SceneId::Bathroom,
    SceneId::Study,
];

fn room_index(scene: SceneId) -> Option<usize> {
    ROOMS.iter().position(|r| *r == scene)
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Curiosity {
    /// Drawn in by a place it's learning, 0..1.
    pub fascination: f32,
    /// Too much newness and nothing to learn from it, 0..1.
    pub overwhelm: f32,
    /// How far the last scan's newness was above usual.
    prev_excess: f32,
    /// The last scan, for the debug page.
    pub last: Option<Strangeness>,
    /// The room it's in, once known.
    room: Option<SceneId>,
    /// Clock seconds when it was last in each of [`ROOMS`].
    room_seen: [u32; ROOMS.len()],
}

impl Curiosity {
    pub const fn new() -> Self {
        Self {
            fascination: 0.0,
            overwhelm: 0.0,
            prev_excess: 0.0,
            last: None,
            room: None,
            room_seen: [0; ROOMS.len()],
        }
    }
}

fn unit(v: f32) -> f32 {
    (v / 100.0).clamp(0.0, 1.0)
}

/// A scan finished. `usual_new` is the share of newness the cat has come
/// to expect (before this scan is learned). Called from `novelty::on_scan`.
pub fn on_scan(ctx: &mut GameContext, st: Strangeness, usual_new: f32) {
    let curious = unit(ctx.curiosity);
    let c = &mut ctx.spirit.curiosity;
    c.last = Some(st);

    let was = c.fascination;
    if st.learning >= LEARNING_COUNTS {
        c.fascination = c.fascination.max(st.learning * (0.3 + 0.7 * curious));
    }

    // One strange scan could be the first of a place worth learning; two
    // running with nothing learned can't be.
    let excess = (st.new - usual_new).max(0.0);
    if excess >= OVERWHELM_EXCESS && c.prev_excess >= OVERWHELM_EXCESS && st.learning < LEARNING_COUNTS {
        let was = c.overwhelm;
        c.overwhelm = was.max((1.5 * excess).min(1.0));
        if was < 0.2 {
            log!(Spirit, "overwhelmed: everything here is new, and nothing sticks ({:.2})", c.overwhelm);
        }
    }
    c.prev_excess = excess;
    // A new place it's coming to know is something to remember.
    let now = c.fascination;
    if was < 0.1 && now >= 0.2 {
        log!(Spirit, "fascinated by this place ({:.2})", now);
        super::moments::happened(ctx, super::moments::Kind::NewPlace, 0.3 + 0.5 * now);
    }
}

/// Fade the feelings and follow the cat from room to room. Called from
/// `spirit::advance`.
pub fn advance(ctx: &mut GameContext, real_dt: f32) {
    let now = ctx.spirit.clock.secs();
    let scene = ctx.last_main_scene;
    let curious = unit(ctx.curiosity);
    let sp = &mut ctx.spirit;
    let c = &mut sp.curiosity;
    c.fascination *= (0.5f32).powf(real_dt / FASCINATION_HALF_LIFE);
    c.overwhelm *= (0.5f32).powf(real_dt / OVERWHELM_HALF_LIFE);

    let Some(i) = room_index(scene) else {
        return;
    };
    match c.room {
        // First look after boot: it knows its rooms well enough.
        None => c.room_seen = [now; ROOMS.len()],
        Some(r) if r != scene => {
            let stale = staleness(c.room_seen[i], now);
            sp.affect.interest(0.3 * stale * curious);
        }
        _ => {}
    }
    c.room = Some(scene);
    c.room_seen[i] = now;
}

/// How stale what it knows of a room seen at `seen` is at `now`, 0..1.
fn staleness(seen: u32, now: u32) -> f32 {
    let away = now.saturating_sub(seen) as f32;
    1.0 - (0.5f32).powf(away / ROOM_STALE_HALF_LIFE)
}

/// How stale `room` is now (0 for rooms it doesn't patrol).
pub fn room_staleness(ctx: &GameContext, room: SceneId) -> f32 {
    let c = &ctx.spirit.curiosity;
    match (room_index(room), c.room) {
        (Some(i), Some(_)) => staleness(c.room_seen[i], ctx.spirit.clock.secs()),
        _ => 0.0,
    }
}

/// Weight multiplier for walking to `room`: curious cats go where there's
/// most to catch up on; every cat a little more to rooms it has come to
/// like (`habits`), and to the kind of place on its mind (`brain`).
pub fn patrol_weight(ctx: &GameContext, room: SceneId) -> f32 {
    (1.0 + 0.8 * unit(ctx.curiosity) * room_staleness(ctx, room))
        * (1.0 + 0.6 * super::habits::room_liking(ctx, room))
        * (1.0 + 0.5 * super::brain::room_pull(ctx, room))
}

/// Extra chance of heading to another room: fascinated by a new place, it
/// goes to see the rest of it.
pub fn roam_chance(ctx: &GameContext) -> f32 {
    0.12 * ctx.spirit.curiosity.fascination
}
