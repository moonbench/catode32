//! Care memory: how the player's care, over time, sets where the cat's
//! stats sit.
//!
//! **Slow stats** (fulfillment, intelligence, maturity, affection, fitness,
//! serenity) and personality traits (courage, curiosity, loyalty,
//! sociability, manners) don't jump when the player cares for the cat. Care instead
//! builds up a memory per stat, and each stat drifts toward a target set by
//! that memory, closing part of the gap every real day.
//!
//! **Care levels** (comfort, focus, playfulness, cleanliness) still move
//! directly with care and with what the cat does all day, but where they
//! sit on average follows the care it's been getting: a cat left to itself
//! hovers around "meh", one cared for now and then is "okay", and one with
//! a daily routine of care is "very good". Its condition (sick, hungry,
//! lonely, dirty) drags every level down. The cat's own care can't lift
//! these much past their level (`SELF_CARE_ABOVE_LEVEL`).
//!
//! - **Sustained care wins.** The memory fades with a ~1 day half-life, so
//!   care in the morning one day and at bedtime the next counts the same, a
//!   busy weekend or road trip lifts the targets for a while, and days of
//!   neglect let them sink.
//! - **Spamming adds little.** Care of the same kind soon after the last
//!   counts less: ~10% a few minutes later, half after 3 hours, three
//!   quarters after 6.
//! - **The cat's own life counts a little, and only so far.** What its own
//!   behaviors would have done to a slow stat goes into a separate memory at
//!   `PET_WEIGHT`, which can lift a stat to "okay" at most
//!   (`OWN_MAX_SCORE`; serenity barely at all); only the player's care
//!   takes it higher. Fitness and
//!   intelligence count only the cat's own gains (resting isn't a loss of
//!   fitness: the memory fading already covers "not exercising");
//!   curiosity counts only gains, at half weight, and less the worse the
//!   cat feels (a sick cat that's startled isn't intrigued, just annoyed).
//! - **Maturity** grows alongside affection: a share of the affection the
//!   player gives also counts toward maturity.
//! - **Courage** grows with play, minigames, and affection; **curiosity**
//!   with play and minigames (`IMPLIED`) as well as the petting and games
//!   that already reward it.
//! - **Playing alone** has its own spam guard: batting a toy around twenty
//!   times a day counts like a few sessions.
//! - **Manners** come from supervision (training, play, games, attention,
//!   petting); left alone, the cat's manners slip, and its own mischief
//!   wears them down further.
//! - **Condition** drags every target down: a starving, sick, lonely, or
//!   filthy cat's affection, fulfillment, courage... all sink, however
//!   much it's petted.
//! - **Serenity** needs a settled life: fed, clean, healthy, loved, and a
//!   home with living plants rather than dead ones.
//! - **Slow to lose, quicker to win back:** slow stats climb toward a higher
//!   target faster than they sink toward a lower one. Fitness and
//!   intelligence build back more slowly, and personality traits drift
//!   slowest of all.
//!
//! The slow-stat care amounts are the rewards the game already gives (a
//! petting's +4 affection, a puzzle game's +3.5 intelligence...), so
//! "ideal" below is in those units. Care levels count care events. Nothing
//! here is saved; RAM only, updated four times a game hour. After a reboot
//! the memory starts out matching the cat's current stats, so nothing jumps.

#[cfg(not(feature = "desktop"))]
use micromath::F32Ext;

use crate::context::{GameContext, StatId};
use crate::needs::StatSource;

/// What kind of care the player gave, for the spam guard.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[repr(u8)]
pub enum CareKind {
    Feed,
    Affection,
    Groom,
    Play,
    Train,
    Attention,
    Minigame,
    Store,
    Vacation,
    /// A vet checkup (once a game day, gated by `checkup::boost_scale`).
    Vet,
    /// Not player care: the cat playing by itself (`take_own_care`).
    OwnPlay,
}
const KINDS: usize = 11;

/// How much of the cat's own behaviors' effect on a slow stat counts.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Own {
    /// Gains and losses, at `PET_WEIGHT`.
    All,
    /// Only gains: the memory fading already covers "not doing it".
    GainsOnly,
    /// Only gains, at `WELL_OWN_SCALE`, and less the worse the cat's
    /// condition (`needs::condition_loss`).
    GainsWhenWell,
}

/// One slow stat's tuning.
pub struct SlowStat {
    pub stat: StatId,
    /// What the cat's own behaviors contribute...
    pub own: Own,
    /// ...up to this care score (1.0 = ideal care).
    pub own_max: f32,
    /// Care per real day that holds the stat at its `range` "ideal" point.
    pub ideal_per_day: f32,
    /// Where the stat heads: [owing care, no care, ideal care, `BEST_AT`
    /// times ideal].
    pub range: [f32; 4],
    /// Share of the gap to the target closed per real day, rising and
    /// falling: slow to lose, quicker to win back.
    pub up_per_day: f32,
    pub down_per_day: f32,
}

/// Normal range: owing care -> 0, none -> `FLOOR`, ideal -> `GOOD`, more ->
/// `BEST`.
const UP: [f32; 4] = [0.0, FLOOR, GOOD, BEST];
/// Slow stats: lose about a third of the gap a day, win it back faster.
const SLOW_UP: f32 = 0.75;
const SLOW_DOWN: f32 = 0.33;
/// Fitness and intelligence take longer to build back up.
const BUILD_UP: f32 = 0.35;
const BUILD_DOWN: f32 = 0.25;
/// Personality traits drift slowest of all, both ways.
const TRAIT_UP: f32 = 0.25;
const TRAIT_DOWN: f32 = 0.15;

/// Ideal care, per stat (see the module docs for the units):
pub const SLOW_STATS: [SlowStat; 11] = [
    // Petting twice a day (~5 each) plus two meals (~2.5 each).
    SlowStat { stat: StatId::Affection, own: Own::All, own_max: OWN_MAX_SCORE, ideal_per_day: 15.0, range: UP, up_per_day: SLOW_UP, down_per_day: SLOW_DOWN },
    // Toy play (~2.5) or an active minigame (~4.5) every 2 days.
    SlowStat { stat: StatId::Fitness, own: Own::GainsOnly, own_max: OWN_MAX_SCORE, ideal_per_day: 1.5, range: UP, up_per_day: BUILD_UP, down_per_day: BUILD_DOWN },
    // Training (~4) or a puzzle minigame (~3.5) every 2 days.
    SlowStat { stat: StatId::Intelligence, own: Own::GainsOnly, own_max: OWN_MAX_SCORE, ideal_per_day: 1.75, range: UP, up_per_day: BUILD_UP, down_per_day: BUILD_DOWN },
    // Play every 2 days (~1.5) plus daily petting (~2) and some grooming.
    SlowStat { stat: StatId::Fulfillment, own: Own::All, own_max: OWN_MAX_SCORE, ideal_per_day: 3.5, range: UP, up_per_day: SLOW_UP, down_per_day: SLOW_DOWN },
    // Mostly from affection (`MATURITY_FROM_AFFECTION`); slower to move.
    SlowStat { stat: StatId::Maturity, own: Own::All, own_max: OWN_MAX_SCORE, ideal_per_day: 4.0, range: UP, up_per_day: 0.4, down_per_day: 0.15 },
    // Mostly from a settled life (`NEEDS_MET_SERENITY_PER_DAY`), plus
    // petting, grooming, and calm games.
    SlowStat { stat: StatId::Serenity, own: Own::All, own_max: SERENITY_OWN_MAX, ideal_per_day: 10.0, range: UP, up_per_day: SLOW_UP, down_per_day: SLOW_DOWN },
    // Confidence from play, games, and affection (`IMPLIED`): toy play and
    // a minigame every 2 days plus daily petting.
    SlowStat { stat: StatId::Courage, own: Own::All, own_max: OWN_MAX_SCORE, ideal_per_day: 3.0, range: UP, up_per_day: TRAIT_UP, down_per_day: TRAIT_DOWN },
    // Petting (~1.5-2 each), attention, exploring minigames, and play
    // (`IMPLIED`): daily petting plus play every 2 days.
    SlowStat { stat: StatId::Curiosity, own: Own::GainsWhenWell, own_max: OWN_MAX_SCORE, ideal_per_day: 2.5, range: UP, up_per_day: TRAIT_UP, down_per_day: TRAIT_DOWN },
    // Meals, petting, play, and training with the player: two meals and a
    // petting a day.
    SlowStat { stat: StatId::Loyalty, own: Own::All, own_max: OWN_MAX_SCORE, ideal_per_day: 1.5, range: UP, up_per_day: TRAIT_UP, down_per_day: TRAIT_DOWN },
    // Petting, grooming, and games together: daily petting plus grooming
    // every 2 days.
    SlowStat { stat: StatId::Sociability, own: Own::All, own_max: OWN_MAX_SCORE, ideal_per_day: 2.0, range: UP, up_per_day: TRAIT_UP, down_per_day: TRAIT_DOWN },
    // Supervision builds them: training, play, games, attention, and
    // petting (`IMPLIED`, plus training's own +manners). Unsupervised, they
    // slip; the cat's own mischief wears them down further. Ideal: a
    // petting a day and play or a game every couple of days. Its own range
    // (not `UP`) and swapped rates: manners slip faster than they recover.
    SlowStat { stat: StatId::Manners, own: Own::All, own_max: OWN_MAX_SCORE, ideal_per_day: 2.0, range: [0.0, 20.0, 60.0, 75.0], up_per_day: TRAIT_DOWN, down_per_day: TRAIT_UP },
];
const N: usize = SLOW_STATS.len();

/// Care that also counts toward a stat its reward doesn't name, so each
/// stat grows from what makes sense for it: (kind, stat, care per event).
pub const IMPLIED: &[(CareKind, StatId, f32)] = &[
    (CareKind::Play, StatId::Courage, 2.0),
    (CareKind::Minigame, StatId::Courage, 2.0),
    (CareKind::Affection, StatId::Courage, 1.5),
    (CareKind::Play, StatId::Curiosity, 1.0),
    (CareKind::Minigame, StatId::Curiosity, 1.0),
    (CareKind::Train, StatId::Manners, 2.0),
    (CareKind::Play, StatId::Manners, 1.0),
    (CareKind::Minigame, StatId::Manners, 1.0),
    (CareKind::Attention, StatId::Manners, 1.0),
    (CareKind::Affection, StatId::Manners, 0.5),
];

/// How much cleaning a petting or a scratch does, as a share of a groom:
/// some loose hair and dander comes away.
pub const PETTING_CLEAN_SHARE: f32 = 0.05;

/// Half-life of the memory (real hours).
pub const MEMORY_HALF_LIFE_H: f32 = 24.0;
/// Half-life of the spam guard (real hours).
pub const SPAM_HALF_LIFE_H: f32 = 3.0;
/// Share of the cat's own behaviors' slow-stat effects that count.
pub const PET_WEIGHT: f32 = 0.2;
/// The most the cat's own life can add to a slow stat's care score (1.0 =
/// ideal care): enough for "okay", never more.
pub const OWN_MAX_SCORE: f32 = 0.35;
/// Serenity is about the cat's world going well, not about napping a lot:
/// its own calm moments count for very little.
pub const SERENITY_OWN_MAX: f32 = 0.1;
/// Extra scale on `Own::GainsWhenWell` stats (curiosity).
pub const WELL_OWN_SCALE: f32 = 0.5;
/// Share of player-given affection that also counts toward maturity.
pub const MATURITY_FROM_AFFECTION: f32 = 0.25;
/// Serenity care per real day while loved, at home among living (not
/// dead) plants, and fed, clean, and healthy all day. Love and home weigh
/// most.
pub const NEEDS_MET_SERENITY_PER_DAY: f32 = 8.0;
/// Affection at which the cat feels loved, for serenity.
pub const SERENITY_LOVED: f32 = 40.0;
/// Share of the cat's condition (`needs::condition_loss`) taken off slow
/// stat and trait targets: a starving, sick cat's whole outlook sinks,
/// however much it's petted.
pub const CONDITION_ON_SLOW: f32 = 1.0;

/// Slow-stat targets: no care at all -> `FLOOR`, ideal care -> `GOOD`,
/// `BEST_AT` times ideal or more -> `BEST`. A cat whose own life drags a
/// stat down (memory below zero) can sink under the floor, to 0.
pub const FLOOR: f32 = 15.0;
pub const GOOD: f32 = 75.0;
pub const BEST: f32 = 95.0;
pub const BEST_AT: f32 = 1.5;

// --- Care levels ------------------------------------------------------------------

/// A stat whose everyday level follows recent care.
pub struct CareLevel {
    pub stat: StatId,
    /// Care events per real day that hold the level at `LEVEL_GOOD`.
    pub ideal_per_day: f32,
    /// What counts, per event: (kind, weight). Care of another kind counts
    /// 1.0 when it raised this stat (a spa visit's grooming...), except
    /// that petting cleans by `PETTING_CLEAN_SHARE`.
    pub from: &'static [(CareKind, f32)],
}

pub const CARE_LEVELS: [CareLevel; 4] = [
    // A petting a day, grooming every 2 days, and two meals.
    CareLevel {
        stat: StatId::Comfort,
        ideal_per_day: 2.5,
        from: &[(CareKind::Affection, 1.0), (CareKind::Groom, 1.0), (CareKind::Feed, 0.5)],
    },
    // Engaging its mind: training, games, play, and some attention. A game
    // or training session every 2 days plus daily petting and play.
    CareLevel {
        stat: StatId::Focus,
        ideal_per_day: 1.0,
        from: &[
            (CareKind::Train, 1.0),
            (CareKind::Minigame, 1.0),
            (CareKind::Play, 0.5),
            (CareKind::Attention, 0.5),
            (CareKind::Affection, 0.25),
        ],
    },
    // Play every 2 days plus a petting a day.
    CareLevel {
        stat: StatId::Playfulness,
        ideal_per_day: 1.0,
        from: &[(CareKind::Play, 1.0), (CareKind::Minigame, 1.0), (CareKind::Affection, 0.5)],
    },
    // Grooming every 2 days is okay; a bit every day is very good.
    CareLevel {
        stat: StatId::Cleanliness,
        ideal_per_day: 0.5,
        from: &[(CareKind::Groom, 1.0)],
    },
];
const L: usize = CARE_LEVELS.len();

/// Care-level targets: no care -> `LEVEL_ALONE`, ideal care ->
/// `LEVEL_GOOD`, `LEVEL_BEST_AT` times ideal or more -> `LEVEL_BEST`; then
/// scaled down by the cat's condition.
pub const LEVEL_ALONE: f32 = 40.0;
pub const LEVEL_GOOD: f32 = 70.0;
pub const LEVEL_BEST: f32 = 90.0;
pub const LEVEL_BEST_AT: f32 = 2.0;
/// Share of the gap to the level closed per real hour: the cat's day
/// swings these stats around, and this pulls them back to their level.
pub const LEVEL_PULL_PER_HOUR: f32 = 0.25;
/// The cat's own care can lift a care-level stat this far above its level.
pub const SELF_CARE_ABOVE_LEVEL: f32 = 10.0;

/// Update interval (real seconds): a quarter game hour.
pub const TICK_SECS: f32 = 225.0;

const SECS_PER_DAY: f32 = 86_400.0;

#[derive(Clone, Copy)]
pub struct CareMemory {
    ready: bool,
    /// Player care per `SLOW_STATS` entry, in care units.
    credit: [f32; N],
    /// The cat's own contribution per `SLOW_STATS` entry.
    own: [f32; N],
    /// Care events per `CARE_LEVELS` entry.
    level: [f32; L],
    /// Spam guard per `CareKind`, 0 (long ago) to 1 (just now).
    recent: [f32; KINDS],
    pending_secs: f32,
}

impl Default for CareMemory {
    fn default() -> Self {
        Self::new()
    }
}

/// Mean life of the memory, in days.
fn memory_days() -> f32 {
    MEMORY_HALF_LIFE_H / 24.0 / core::f32::consts::LN_2
}

fn slot(stat: StatId) -> Option<usize> {
    SLOW_STATS.iter().position(|s| s.stat == stat)
}

/// The cat's condition (hungry, sick, lonely, dirty) drags this stat's
/// target down. Manners are exempt: a cat in a bad way isn't less
/// well-behaved for it.
fn condition_drags(i: usize) -> bool {
    SLOW_STATS[i].stat != StatId::Manners
}

fn level_slot(stat: StatId) -> Option<usize> {
    CARE_LEVELS.iter().position(|s| s.stat == stat)
}

pub fn is_slow(stat: StatId) -> bool {
    slot(stat).is_some()
}

/// Target for a care score (1.0 = ideal care) on `range`.
pub fn target_on(range: &[f32; 4], score: f32) -> f32 {
    let [owe, none, ideal, best] = *range;
    if score < 0.0 {
        none + (owe - none) * (-score).min(1.0)
    } else if score <= 1.0 {
        none + (ideal - none) * score
    } else {
        ideal + (best - ideal) * ((score - 1.0) / (BEST_AT - 1.0)).min(1.0)
    }
}

/// Target on the normal range.
pub fn target(score: f32) -> f32 {
    target_on(&UP, score)
}

/// The care score whose target on `range` is `value` (inverse of
/// `target_on`).
fn score_for(range: &[f32; 4], value: f32) -> f32 {
    let [owe, none, ideal, best] = *range;
    // Position of `value` between a and b (works rising or falling).
    let t = |a: f32, b: f32| if b == a { 0.0 } else { (value - a) / (b - a) };
    let between = |a: f32, b: f32| (value - a) * (value - b) <= 0.0;
    if between(none, ideal) {
        t(none, ideal)
    } else if between(ideal, best) {
        1.0 + t(ideal, best) * (BEST_AT - 1.0)
    } else if between(owe, none) {
        -t(none, owe)
    } else if (value - best) * (best - ideal) > 0.0 {
        BEST_AT
    } else {
        -1.0
    }
}

/// Care level for a care score, before the cat's condition.
pub fn level_target(score: f32) -> f32 {
    let s = score.max(0.0);
    if s <= 1.0 {
        LEVEL_ALONE + (LEVEL_GOOD - LEVEL_ALONE) * s
    } else {
        LEVEL_GOOD + (LEVEL_BEST - LEVEL_GOOD) * ((s - 1.0) / (LEVEL_BEST_AT - 1.0)).min(1.0)
    }
}

fn level_score_for(value: f32) -> f32 {
    if value <= LEVEL_ALONE {
        0.0
    } else if value <= LEVEL_GOOD {
        (value - LEVEL_ALONE) / (LEVEL_GOOD - LEVEL_ALONE)
    } else {
        1.0 + (value - LEVEL_GOOD) / (LEVEL_BEST - LEVEL_GOOD) * (LEVEL_BEST_AT - 1.0)
    }
}

impl CareMemory {
    pub const fn new() -> Self {
        Self {
            ready: false,
            credit: [0.0; N],
            own: [0.0; N],
            level: [0.0; L],
            recent: [0.0; KINDS],
            pending_secs: 0.0,
        }
    }

    fn span(i: usize) -> f32 {
        SLOW_STATS[i].ideal_per_day * memory_days()
    }

    /// Care score per `SLOW_STATS` entry (1.0 = ideal): the player's care
    /// plus the cat's own, which counts up to `OWN_MAX_SCORE`.
    pub fn score(&self, i: usize) -> f32 {
        self.credit[i] / Self::span(i) + (self.own[i] / Self::span(i)).min(SLOW_STATS[i].own_max)
    }

    /// Care score per `CARE_LEVELS` entry (1.0 = ideal).
    pub fn level_score(&self, i: usize) -> f32 {
        self.level[i] / (CARE_LEVELS[i].ideal_per_day * memory_days())
    }

    /// How much a care of this kind would count right now (1 = fully,
    /// 0 = it was just given).
    pub fn freshness(&self, kind: CareKind) -> f32 {
        1.0 - self.recent[kind as usize]
    }

    fn add(&mut self, i: usize, amount: f32) {
        // Can't owe more than takes the target to 0.
        self.credit[i] = (self.credit[i] + amount).max(-Self::span(i));
    }

    fn add_own(&mut self, i: usize, amount: f32) {
        self.own[i] = (self.own[i] + amount).max(-Self::span(i));
    }
}

/// Start the memory out matching the cat's current stats (after boot or
/// loading a save), so the targets don't jump.
fn ensure_ready(ctx: &mut GameContext) {
    if ctx.care.ready {
        return;
    }
    for (i, s) in SLOW_STATS.iter().enumerate() {
        let v = ctx.stat(s.stat);
        ctx.care.credit[i] = score_for(&s.range, v) * CareMemory::span(i);
    }
    let loss = condition(ctx);
    for (i, s) in CARE_LEVELS.iter().enumerate() {
        let v = ctx.stat(s.stat) / (1.0 - loss).max(0.2);
        ctx.care.level[i] = level_score_for(v) * s.ideal_per_day * memory_days();
    }
    ctx.care.ready = true;
}

fn condition(ctx: &GameContext) -> f32 {
    crate::needs::condition_loss(ctx.sickness, ctx.fullness, ctx.affection, ctx.cleanliness)
}

/// Forget the memory; it restarts from the current stats. Call when the
/// stats are replaced wholesale (a save loaded, a new pet).
pub fn reset(ctx: &mut GameContext) {
    ctx.care = CareMemory::new();
}

/// Where a care-level stat sits on average right now: its care level,
/// dragged down by the cat's condition. `None` for other stats.
pub fn level(ctx: &GameContext, stat: StatId) -> Option<f32> {
    let i = level_slot(stat)?;
    let base = if ctx.care.ready {
        level_target(ctx.care.level_score(i))
    } else {
        // Not started yet: don't hold anything back.
        LEVEL_BEST
    };
    Some(base * (1.0 - condition(ctx)))
}

/// Player care: slow-stat entries go to the memory (less if the same kind
/// of care was given recently); the rest is returned for the stat pipeline.
pub fn take_care(
    ctx: &mut GameContext,
    kind: CareKind,
    changes: &[(StatId, f32)],
) -> heapless::Vec<(StatId, f32), { StatId::COUNT }> {
    ensure_ready(ctx);
    let k = kind as usize;
    let fresh = 1.0 - ctx.care.recent[k];
    if changes.iter().any(|&(_, d)| d > 0.0) {
        // It feels the care too, less so when it's more of the same.
        crate::spirit::mood::on_care(ctx, kind, fresh);
        crate::spirit::brain::on_care(ctx, kind, fresh);
    }
    let mut rest = heapless::Vec::new();
    let mut cared = false;
    for &(stat, delta) in changes {
        match slot(stat) {
            Some(i) => {
                let amount = if delta > 0.0 { delta * fresh } else { delta };
                ctx.care.add(i, amount);
                if stat == StatId::Affection && amount > 0.0 {
                    if let Some(m) = slot(StatId::Maturity) {
                        ctx.care.add(m, amount * MATURITY_FROM_AFFECTION);
                        notify(
                            StatId::Maturity,
                            amount * MATURITY_FROM_AFFECTION,
                            ctx.current_behavior_name,
                            false,
                        );
                    }
                }
                notify(stat, amount, ctx.current_behavior_name, false);
                cared = true;
            }
            None => {
                let _ = rest.push((stat, delta));
            }
        }
    }
    let gave = changes.iter().any(|&(_, d)| d > 0.0);
    if gave {
        // How much it counts: less, the more of the same it's had lately.
        log!(Care, "{:?}, counts for {:.0}%", kind, fresh * 100.0);
        for &(ik, stat, amount) in IMPLIED {
            if ik == kind {
                if let Some(i) = slot(stat) {
                    ctx.care.add(i, amount * fresh);
                    notify(stat, amount * fresh, ctx.current_behavior_name, false);
                    cared = true;
                }
            }
        }
        for (i, lv) in CARE_LEVELS.iter().enumerate() {
            let w = match lv.from.iter().find(|(lk, _)| *lk == kind) {
                Some(&(_, w)) => w,
                None if changes.iter().any(|&(s, d)| s == lv.stat && d > 0.0) => match kind {
                    // Hands-on affection that cleaned it a little: far from
                    // a whole groom.
                    CareKind::Affection if lv.stat == StatId::Cleanliness => PETTING_CLEAN_SHARE,
                    _ => 1.0,
                },
                None => 0.0,
            };
            if w > 0.0 {
                ctx.care.level[i] += w * fresh;
                cared = true;
            }
        }
    }
    if cared {
        ctx.care.recent[k] = 1.0;
    }
    rest
}

/// The cat's own activity of one kind (playing alone): slow-stat entries
/// go to its own memory (less if it did the same recently); the rest is
/// returned for the stat pipeline.
pub fn take_own_care(
    ctx: &mut GameContext,
    kind: CareKind,
    changes: &[(StatId, f32)],
) -> heapless::Vec<(StatId, f32), { StatId::COUNT }> {
    ensure_ready(ctx);
    let k = kind as usize;
    let fresh = 1.0 - ctx.care.recent[k];
    let loss = condition(ctx);
    let mut rest = heapless::Vec::new();
    for &(stat, delta) in changes {
        match slot(stat) {
            Some(i) => {
                let amount = own_share(i, delta, loss) * if delta > 0.0 { fresh } else { 1.0 };
                if amount != 0.0 {
                    ctx.care.add_own(i, amount);
                    notify(stat, amount, ctx.current_behavior_name, false);
                }
            }
            None => {
                let _ = rest.push((stat, delta));
            }
        }
    }
    ctx.care.recent[k] = 1.0;
    rest
}

/// The cat's own slow-stat change: a small share goes to its own memory.
pub fn take_own(ctx: &mut GameContext, stat: StatId, delta: f32) {
    if let Some(i) = slot(stat) {
        let amount = own_share(i, delta, condition(ctx));
        if amount == 0.0 {
            return;
        }
        ensure_ready(ctx);
        ctx.care.add_own(i, amount);
        notify(stat, amount, ctx.current_behavior_name, false);
    }
}

/// What a change by the cat itself credits to slot `i`, given its
/// condition (`loss`).
fn own_share(i: usize, delta: f32, loss: f32) -> f32 {
    match SLOW_STATS[i].own {
        Own::All => delta * PET_WEIGHT,
        Own::GainsOnly if delta > 0.0 => delta * PET_WEIGHT,
        Own::GainsWhenWell if delta > 0.0 => delta * PET_WEIGHT * WELL_OWN_SCALE * (1.0 - loss),
        _ => 0.0,
    }
}

#[allow(unused_variables)]
fn notify(stat: StatId, amount: f32, label: Option<&'static str>, fixed: bool) {
    #[cfg(feature = "desktop")]
    crate::sim_hooks::notify_care_credit(stat, amount, label, fixed);
}

/// Advance the memory by `dt` real seconds; every `TICK_SECS`, fade it,
/// drift the slow stats toward their targets, and pull the care-level
/// stats toward their levels.
pub fn tick(ctx: &mut GameContext, dt: f32) {
    ctx.care.pending_secs += dt;
    if ctx.care.pending_secs < TICK_SECS {
        return;
    }
    let secs = core::mem::take(&mut ctx.care.pending_secs);
    ensure_ready(ctx);
    let days = secs / SECS_PER_DAY;

    let fade = (-days / memory_days()).exp();
    for c in ctx.care.credit.iter_mut().chain(ctx.care.own.iter_mut()).chain(ctx.care.level.iter_mut()) {
        *c *= fade;
    }
    let spam_fade = 0.5f32.powf(secs / 3600.0 / SPAM_HALF_LIFE_H);
    for r in ctx.care.recent.iter_mut() {
        *r *= spam_fade;
    }

    // Serenity: a cat whose needs are met, that feels loved, in a pleasant
    // home, settles.
    if let Some(i) = slot(StatId::Serenity) {
        // (met, weight): feeling loved matters most, then a pleasant home;
        // being fed and well is only the baseline.
        let met = [
            (ctx.fullness >= 30.0, 0.5),
            (ctx.cleanliness >= 30.0, 0.5),
            (ctx.sickness < 2.0, 0.5),
            (ctx.affection >= SERENITY_LOVED, 2.5),
            (ctx.scene_plant_health >= 0, 1.0),
        ];
        let total: f32 = met.iter().map(|m| m.1).sum();
        let share = met.iter().filter(|m| m.0).map(|m| m.1).sum::<f32>() / total;
        let amount = NEEDS_MET_SERENITY_PER_DAY * share * days;
        ctx.care.add(i, amount);
        notify(StatId::Serenity, amount, Some("needs_met"), true);
    }

    let loss = condition(ctx) * CONDITION_ON_SLOW;
    let mut drift: heapless::Vec<(StatId, f32), { N + L }> = heapless::Vec::new();
    for (i, s) in SLOW_STATS.iter().enumerate() {
        let mut goal = target_on(&s.range, ctx.care.score(i));
        if condition_drags(i) {
            goal *= 1.0 - loss;
        }
        let cur = ctx.stat(s.stat);
        // Close part of the gap per day, compounding.
        let rate = if goal > cur { s.up_per_day } else { s.down_per_day };
        let closed = 1.0 - (1.0 - rate).powf(days);
        let _ = drift.push((s.stat, (goal - cur) * closed));
    }
    let pulled = 1.0 - (1.0 - LEVEL_PULL_PER_HOUR).powf(secs / 3600.0);
    for lv in CARE_LEVELS.iter() {
        if let Some(goal) = level(ctx, lv.stat) {
            let cur = ctx.stat(lv.stat);
            let _ = drift.push((lv.stat, (goal - cur) * pulled));
        }
    }
    ctx.apply_stat_changes_from(&drift, StatSource::Memory);
}
