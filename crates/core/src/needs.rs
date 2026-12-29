//! How the cat's needs move on their own, and who gets credit for raising
//! them. Every tuning number for that lives here.
//!
//! - **Sources.** A stat change comes from the player (feeding, petting,
//!   grooming, play the player started, training, minigames, the store, a
//!   vacation), from the cat itself (hunting, self-grooming, solo play,
//!   resting...), or from its body (metabolism, below). The player's care
//!   gets lighter damping and a catch-up boost for neglected stats; the
//!   cat's own care gets neither and can't lift a need past a ceiling.
//! - **Metabolism.** Fullness and cleanliness fall steadily per real hour,
//!   awake or asleep. Active behaviors (zoomies, hunting, wandering...)
//!   still cost extra on top.
//! - **Rest.** Sleeping and napping restore energy (and some focus,
//!   playfulness, comfort) per minute actually asleep, over the same
//!   durations as always.
//! - **Sickness from neglect.** Hunger starts it (after a few hours of it);
//!   dirt, loneliness, and bad weather make it build faster.
//! - **Condition.** A sick, hungry, lonely, or dirty cat can't keep itself
//!   comfortable, focused, playful, rested, clean, or fed as well: the
//!   self-care ceilings and care levels fall with its condition.

use crate::context::StatId;

/// Who caused a stat change.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum StatSource {
    /// Something the cat did on its own.
    Pet,
    /// Care the player gave.
    Player,
    /// Metabolism: steady, undamped drains over time.
    Body,
    /// Slow stats drifting toward their care targets (see `care_memory`).
    Memory,
}

// --- Damping ------------------------------------------------------------------

/// Gains shrink near 100 by `((100 - cur) / 100) ^ exp`. The cat's own gains
/// resist more than the player's, so care is what tops stats up.
pub const PET_GAIN_DAMPING: f32 = 0.7;
pub const PLAYER_GAIN_DAMPING: f32 = 0.35;
/// Losses shrink near 0 by `(cur / 100) ^ LOSS_DAMPING` (not for metabolism,
/// which drains linearly).
pub const LOSS_DAMPING: f32 = 0.7;
/// The player's gains on a stat below `CATCHUP_BELOW` are boosted, up to
/// `1 + CATCHUP_MAX` times at 0, fading to 1x at the threshold. The cat's
/// own gains never are.
pub const CATCHUP_BELOW: f32 = 25.0;
pub const CATCHUP_MAX: f32 = 1.0;

// --- Self-care ceilings -----------------------------------------------------------

/// The highest a well cat can lift a stat by itself. Hunting keeps a
/// neglected cat from starving but leaves it hungry; sleep fully rests a
/// well cat. `None`: no ceiling here. The ceiling falls as the cat's
/// condition does (`condition_loss`). Comfort, focus, playfulness, and
/// cleanliness instead top out a little above the level the player's care
/// has set (`care_memory::level`), which already includes condition.
pub const fn self_care_ceiling(stat: StatId) -> Option<f32> {
    match stat {
        StatId::Fullness => Some(15.0),
        StatId::Energy => Some(100.0),
        _ => None,
    }
}

/// How much of `self_care_ceiling` a sick, hungry, lonely, or dirty cat
/// loses: each adds its share (fully at the worst, fading out at the
/// threshold), up to `CONDITION_MAX_LOSS`. A cat in a bad way can't keep
/// itself comfortable, focused, playful, clean, or fed; its stats sink until
/// the player helps.
pub const CONDITION_SICK_PER_POINT: f32 = 0.07;
pub const CONDITION_HUNGRY_BELOW: f32 = 30.0;
pub const CONDITION_HUNGRY: f32 = 0.3;
pub const CONDITION_LONELY_BELOW: f32 = 30.0;
pub const CONDITION_LONELY: f32 = 0.2;
pub const CONDITION_DIRTY_BELOW: f32 = 30.0;
pub const CONDITION_DIRTY: f32 = 0.2;
pub const CONDITION_MAX_LOSS: f32 = 0.8;

/// Share of the self-care ceilings lost to the cat's condition (0 = well).
pub fn condition_loss(sickness: f32, fullness: f32, affection: f32, cleanliness: f32) -> f32 {
    let below = |v: f32, t: f32| ((t - v) / t).clamp(0.0, 1.0);
    let loss = CONDITION_SICK_PER_POINT * sickness
        + CONDITION_HUNGRY * below(fullness, CONDITION_HUNGRY_BELOW)
        + CONDITION_LONELY * below(affection, CONDITION_LONELY_BELOW)
        + CONDITION_DIRTY * below(cleanliness, CONDITION_DIRTY_BELOW);
    loss.clamp(0.0, CONDITION_MAX_LOSS)
}

/// The ceiling for the cat's own gains to `stat` given its condition.
pub fn ceiling_for(stat: StatId, loss: f32) -> Option<f32> {
    let base = self_care_ceiling(stat)?;
    Some(base * (1.0 - loss))
}

// --- Metabolism -----------------------------------------------------------------

/// Fullness lost per real hour, awake or asleep. Active behaviors (zoomies,
/// hunting, wandering) burn about as much again on top.
pub const FULLNESS_PER_HOUR: f32 = 2.0;
/// Cleanliness lost per real hour. From freshly groomed to grubby takes a
/// couple of days without the cat washing itself.
pub const CLEANLINESS_PER_HOUR: f32 = 1.5;
/// Metabolism is applied in steps at least this big, so the log (and the
/// stat pipeline) isn't hit every frame.
pub const METABOLISM_STEP: f32 = 0.25;

// --- Sickness from neglect ------------------------------------------------------

/// Each point of sickness takes this share off health (sickness 5: -20%).
pub const SICK_HEALTH_PER_POINT: f32 = 0.04;
/// For health, a stat counts as fully good from here up: a cat a little
/// short of a full belly or a full night's sleep isn't any less healthy.
pub const HEALTH_FULL_AT: f32 = 80.0;

/// Sickness heals while the cat sleeps or naps, per real minute asleep.
/// An average sleep (4 min) heals about one point; a short nap a sliver.
pub const HEAL_PER_MIN_ASLEEP: f32 = 0.25;
/// Medicine adds this much on top, on the first full rest after a dose.
pub const MEDICINE_HEAL: f32 = 2.0;
/// A hungry cat heals less: fully at `HUNGRY_HEAL_BELOW` fullness, not at
/// all once it's hungry enough to be getting sick (`HUNGER_SICK_BELOW`).
/// It can still hunt, so this doesn't lock it into sickness; food is what
/// turns it around.
pub const HUNGRY_HEAL_BELOW: f32 = 30.0;
/// A hungry cat also rests worse: down to `STARVING_REST` as much when
/// empty.
pub const STARVING_REST: f32 = 0.2;

fn hunger_scale(fullness: f32, floor: f32) -> f32 {
    let hunger = ((HUNGRY_HEAL_BELOW - fullness) / HUNGRY_HEAL_BELOW).clamp(0.0, 1.0);
    1.0 - (1.0 - floor) * hunger
}

pub fn rest_heal_scale(fullness: f32) -> f32 {
    ((fullness - HUNGER_SICK_BELOW) / (HUNGRY_HEAL_BELOW - HUNGER_SICK_BELOW)).clamp(0.0, 1.0)
}

/// Medicine can't make up for starving: once the cat is hungry enough to
/// be getting sick, it does only this share of its good.
pub const STARVING_MEDICINE: f32 = 0.0;

/// Sickness healed by `minutes` asleep, with or without medicine.
pub fn rest_healing(minutes: f32, fullness: f32, medicine: bool) -> f32 {
    let fed = rest_heal_scale(fullness);
    let med = if medicine { MEDICINE_HEAL * fed.max(STARVING_MEDICINE) } else { 0.0 };
    med + HEAL_PER_MIN_ASLEEP * minutes * fed
}

/// Hunger starts sickness: below this fullness it builds while the cat is
/// awake, a trickle at first and `STARVING_SICK_PER_MIN` per minute on an
/// empty belly. Sleep heals it once the cat has eaten (`rest_healing`).
pub const HUNGER_SICK_BELOW: f32 = 20.0;
pub const STARVING_SICK_PER_MIN: f32 = 0.008;
/// Hunger only starts sickness once the cat has been below
/// `HUNGER_SICK_BELOW` this long (real hours), so an overnight dip before
/// breakfast doesn't make it sick but a day or two without food does.
pub const STARVING_DELAY_H: f32 = 8.0;
/// Other neglect makes hunger sickness build faster. Each adds up to its
/// multiplier (fully at 0, fading out at the threshold), so a starving,
/// filthy, lonely cat out in a storm gets sick two and a half times as fast
/// as one that's only starving. (Bad weather outdoors also makes the cat sick on
/// its own, as it always has; see `behavior.rs`.)
pub const DIRTY_SICK_BELOW: f32 = 30.0;
pub const DIRTY_SICK_MULT: f32 = 0.5;
pub const LONELY_SICK_BELOW: f32 = 30.0;
pub const LONELY_SICK_MULT: f32 = 0.5;
pub const BAD_WEATHER_SICK_MULT: f32 = 0.5;

/// The vet's vaccine (`GameContext::vaccinated`) cuts sickness from bad
/// weather outdoors and from snack binges to this share. Sickness from
/// going hungry isn't affected: the vaccine doesn't excuse neglect.
pub const VACCINE_SICK_SCALE: f32 = 0.5;

/// Scale for exposure sickness (weather, snack binges).
pub fn exposure_sick_scale(vaccinated: bool) -> f32 {
    if vaccinated {
        VACCINE_SICK_SCALE
    } else {
        1.0
    }
}

// --- Litterbox -------------------------------------------------------------------

/// What a neglected litterbox does to the cat, on top of everything else.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct LitterboxNeglect {
    /// Lost per real hour, awake or asleep.
    pub comfort_per_hour: f32,
    pub cleanliness_per_hour: f32,
    /// Sickness gained per real minute awake.
    pub sick_per_min: f32,
}

/// Sharing the bathroom with a smelly litterbox.
const SMELLY_BATHROOM: LitterboxNeglect =
    LitterboxNeglect { comfort_per_hour: 6.0, cleanliness_per_hour: 3.0, sick_per_min: 0.0 };
/// Any other room at home once it's full.
const FULL_ELSEWHERE: LitterboxNeglect =
    LitterboxNeglect { comfort_per_hour: 2.0, cleanliness_per_hour: 1.5, sick_per_min: FULL_SICK_PER_MIN };
/// Half as fast as starving. Sleep still heals it.
const FULL_SICK_PER_MIN: f32 = 0.004;

/// How the litterbox bothers the cat where it is now. Not away from home.
pub fn litterbox_neglect(ctx: &crate::context::GameContext) -> LitterboxNeglect {
    if ctx.on_vacation || crate::visit_world::is_guest(ctx) {
        return LitterboxNeglect::default();
    }
    let full = ctx.litterbox.full();
    if ctx.last_main_scene == crate::scene::SceneId::Bathroom && ctx.litterbox.smelly() {
        LitterboxNeglect { sick_per_min: if full { FULL_SICK_PER_MIN } else { 0.0 }, ..SMELLY_BATHROOM }
    } else if full {
        FULL_ELSEWHERE
    } else {
        LitterboxNeglect::default()
    }
}

// --- Rest -------------------------------------------------------------------------

/// How one kind of rest restores the cat, per real minute asleep. Durations
/// are unchanged from when rest paid out in one lump at the end; the rates
/// are those lumps spread over the average duration, so a full sleep or nap
/// gives about what it always did and an interrupted one gives what was
/// slept.
pub struct Rest {
    /// Per real minute asleep, before damping and the multipliers below.
    pub per_min: &'static [(StatId, f32)],
    /// How long the cat stays asleep (real seconds, inclusive range).
    pub secs: (u32, u32),
    /// Energy multiplier with fullness above `WELL_FED`.
    pub well_fed_energy: f32,
    /// Energy and comfort multipliers in the bedroom.
    pub bedroom_energy: f32,
    pub bedroom_comfort: f32,
    /// Focus recovers this many times faster below `low_focus_below`.
    pub low_focus_mult: f32,
    pub low_focus_below: f32,
}

/// A sleep: 2-6 minutes, used to pay +35 energy, +9 focus, +10 comfort,
/// +15 playfulness (+12 energy well fed).
pub const SLEEP: Rest = Rest {
    per_min: &[
        (StatId::Energy, 8.75),
        (StatId::Focus, 2.25),
        (StatId::Comfort, 2.5),
        (StatId::Playfulness, 3.75),
    ],
    secs: (120, 360),
    well_fed_energy: 1.34,
    bedroom_energy: 1.3,
    bedroom_comfort: 1.25,
    low_focus_mult: 3.0,
    low_focus_below: 30.0,
};

/// A nap: 12-45 seconds, used to pay +22 energy, +6 focus, +4 comfort,
/// +13 playfulness (+4 energy well fed).
pub const NAP: Rest = Rest {
    per_min: &[
        (StatId::Energy, 46.3),
        (StatId::Focus, 12.6),
        (StatId::Comfort, 8.4),
        (StatId::Playfulness, 27.4),
    ],
    secs: (12, 45),
    well_fed_energy: 1.18,
    bedroom_energy: 1.2,
    bedroom_comfort: 1.2,
    low_focus_mult: 2.0,
    low_focus_below: 25.0,
};

/// How well a sick or starving cat rests: everything a sleep or nap
/// restores is multiplied by this. Sickness tiers as energy always had
/// (2+: 0.7, 5+: 0.5, 8+: 0.35), times a hunger scale (1 at fullness 30+,
/// down to `STARVING_REST` empty).
pub fn rest_quality(sickness: f32, fullness: f32) -> f32 {
    let sick = if sickness >= 8.0 {
        0.35
    } else if sickness >= 5.0 {
        0.5
    } else if sickness >= 2.0 {
        0.7
    } else {
        1.0
    };
    sick * hunger_scale(fullness, STARVING_REST)
}

/// A starving cat (fullness below `HUNGER_SICK_BELOW`) still hunts through
/// sickness below this; any sicker and it can't.
pub const TOO_SICK_TO_HUNT: f32 = 8.0;

/// Fullness above which a rest restores more energy.
pub const WELL_FED: f32 = 60.0;
/// Rest is credited in steps of at least this much real time (seconds).
pub const REST_STEP_SECS: f32 = 5.0;

/// Accumulates fractional drains/rests between applications.
#[derive(Default, Clone, Copy)]
pub struct Pending {
    pub fullness: f32,
    pub cleanliness: f32,
    pub comfort: f32,
}

/// Log a change in sickness: when the cat falls ill, gets worse or better
/// by a tier (2, 5 and 8, where it changes how the cat behaves), or is
/// over it. Every step in between is detail.
pub fn log_sickness(was: f32, now: f32) {
    let tier = |s: f32| [2.0, 5.0, 8.0].iter().filter(|&&t| s >= t).count();
    let name = ["a bit off", "sick", "very sick", "gravely sick"][tier(now)];
    if now <= 0.0 && was > 0.0 {
        log!(Health, "well again");
    } else if tier(now) > tier(was) {
        log!(Health, "getting worse: {} ({:.1})", name, now);
    } else if tier(now) < tier(was) {
        log!(Health, "getting better: {} ({:.1})", name, now);
    } else {
        detail!(Health, "sickness {:.2} -> {:.2}", was, now);
    }
}
