use crate::{
    assets::character::PoseId,
    behavior::{BehaviorId, NextBehavior},
    context::{GameContext, StatId},
    entities::character::Character,
    rand,
    scene::SceneId,
    time_system::{Season, Weather},
};

/// Aggregate `delta` into `bonus` under `stat`, summing with any existing entry
/// rather than appending a duplicate. This way the final `apply_stat_changes`
/// sees a single delta per stat. This is important because damping is non-linear
/// and stacking duplicates would drift away from the intended balance.
pub fn bonus_add<const N: usize>(
    bonus: &mut heapless::Vec<(StatId, f32), N>,
    stat: StatId,
    delta: f32,
) {
    if let Some(entry) = bonus.iter_mut().find(|e| e.0 == stat) {
        entry.1 += delta;
    } else {
        let _ = bonus.push((stat, delta));
    }
}

/// Multiply the existing entry for `stat` by `factor`. If no entry exists,
/// the result would be 0, and applying a 0 delta is a no-op, so we just skip.
pub fn bonus_scale<const N: usize>(
    bonus: &mut heapless::Vec<(StatId, f32), N>,
    stat: StatId,
    factor: f32,
) {
    if let Some(entry) = bonus.iter_mut().find(|e| e.0 == stat) {
        entry.1 *= factor;
    }
}

/// Penalty intensity when below the hunger floor. 0 at fullness>=30, 1 at fullness=0.
pub fn hungry_factor(ctx: &GameContext) -> f32 {
    ((30.0 - ctx.fullness) / 30.0).max(0.0)
}

/// Bonus intensity when above the well-fed ceiling. 0 at fullness<=90, 1 at fullness=100.
pub fn fed_factor(ctx: &GameContext) -> f32 {
    ((ctx.fullness - 90.0) / 10.0).max(0.0)
}

/// Shared neutral idle pose pool (also reused by lounging / startled-recovery
/// fall-through).
#[allow(dead_code)]
pub const NEUTRAL_POSES: &[PoseId] = &[
    PoseId::SittingSideNeutral,
    PoseId::SittingSideLookingDown,
    PoseId::SittingForwardNeutral,
    PoseId::SittingForwardSleepy,
    PoseId::SittingForwardContent,
    PoseId::SittingSillySideNeutral,
    PoseId::StandingSideNeutral,
];

#[allow(dead_code)]
pub const HAPPY_POSES: &[PoseId] = &[
    PoseId::SittingSideHappy,
    PoseId::SittingSideAloof,
    PoseId::SittingForwardHappy,
    PoseId::SittingForwardAloof,
    PoseId::SittingSillySideHappy,
    PoseId::SittingSillySideAloof,
];

#[allow(dead_code)]
pub const UPSET_POSES: &[PoseId] = &[
    PoseId::SittingSideAngry,
    PoseId::SittingSideAnnoyed,
    PoseId::SittingSillySideAngry,
    PoseId::SittingSillySideAnnoyed,
];

/// Pick a uniformly random element from a slice, advancing the RNG.
pub fn pick_pose(rng: &mut u32, poses: &[PoseId]) -> PoseId {
    if poses.is_empty() {
        return PoseId::SittingSideNeutral;
    }
    let idx = rand::rand_range_u32(rng, 0, (poses.len() - 1) as u32) as usize;
    poses[idx]
}

/// Chance that a calm side sit is shown with the tail wrapped around the feet.
const TAIL_WRAP_CHANCE: f32 = 0.5;

/// `pose`, or sometimes its wrapped-tail variant (`PoseId::tail_wrapped`).
/// It rolls on top of a pick, so pose pools keep their mix. Only call it
/// where the cat is settled; poses with no variant come back unchanged.
pub fn maybe_wrap_tail(rng: &mut u32, pose: PoseId) -> PoseId {
    match pose.tail_wrapped() {
        Some(wrapped) if rand::rand_bool(rng, TAIL_WRAP_CHANCE) => wrapped,
        _ => pose,
    }
}

/// Where a walk ends: sitting down aloof, or staying on its feet.
pub fn aloof_stop(rng: &mut u32) -> PoseId {
    if rand::rand_bool(rng, 0.5) {
        PoseId::StandingSideAloof
    } else {
        PoseId::SittingSideAloof
    }
}

/// Chance that a cat refusing something while upset stomps off
/// (`storming_off`) rather than lying down angry where it is.
const STORM_OFF_CHANCE: f32 = 0.5;

/// How a cat refuses the player (play, petting, a psst...). Returns the
/// pose to hold, and whether to storm off once the refusal is over. A cat
/// that's merely not in the mood picks from `calm`; an upset one either
/// lies down angry or stands annoyed and then storms off. Not when sick,
/// and not up on the furniture, where there's nowhere to stomp to.
pub fn refusal(ctx: &mut GameContext, calm: &[PoseId]) -> (PoseId, bool) {
    let upset = crate::behaviors::idle::mood(ctx) == crate::behaviors::idle::Mood::Upset;
    if !upset || ctx.sickness >= 2.0 {
        return (pick_pose(&mut ctx.rng, calm), false);
    }
    if ctx.perch.is_none() && rand::rand_bool(&mut ctx.rng, STORM_OFF_CHANCE) {
        (PoseId::StandingSideAnnoyed, true)
    } else {
        (PoseId::LayingSideAngry, false)
    }
}

/// Odds (against any other sleep pose) of curling up, by season: more when
/// it's cold, less in the summer heat.
fn curl_odds(season: Season) -> f32 {
    match season {
        Season::Winter => 1.0,
        Season::Spring | Season::Fall => 0.5,
        Season::Summer => 0.25,
    }
}

/// How much the cat bed raises the odds of curling up.
const CAT_BED_CURL_ODDS: f32 = 2.0;

/// A sleep pose from `poses`, or sometimes the curled-up sleep instead:
/// likelier in the cold and in the cat bed. A chance on top of the pick,
/// so sleeps and naps curl up as often whatever their pools hold. Chance
/// of curling: winter 50%, spring and fall 33%, summer 20%; in the bed
/// 67%, 50% and 33%. Always on a snug perch.
pub fn pick_sleep_pose(ctx: &mut GameContext, poses: &[PoseId]) -> PoseId {
    let mut odds = curl_odds(ctx.season);
    if ctx.in_cat_bed {
        odds *= CAT_BED_CURL_ODDS;
    }
    let curl = rand::rand_bool(&mut ctx.rng, odds / (1.0 + odds));
    if curl || crate::behaviors::climbing::is_snug(ctx) {
        PoseId::SleepingSideCurled
    } else {
        pick_pose(&mut ctx.rng, poses)
    }
}

/// Step `character.pos.x` along `dir` (+/-1) at `pixels_per_second` over `dt`,
/// clamping to scene bounds. Returns true if the walker bounced into a wall.
pub fn step_walker(
    character: &mut Character,
    ctx: &GameContext,
    dir: i32,
    pixels_per_second: f32,
    dt: f32,
    accum: &mut f32,
) -> bool {
    *accum += pixels_per_second * dt;
    let whole = *accum as i32;
    if whole == 0 {
        return false;
    }
    *accum -= whole as f32;

    let mut nx = character.pos.x + whole * dir.signum();
    let mut bounced = false;
    if nx < ctx.scene_x_min {
        nx = ctx.scene_x_min;
        bounced = true;
    }
    if nx > ctx.scene_x_max {
        nx = ctx.scene_x_max;
        bounced = true;
    }
    character.pos.x = nx;
    // Face the walking direction. `mirror_h = true` flips the natively-left-facing
    // sprite to face right.
    character.mirror_h = dir > 0;
    bounced
}

/// Like [`step_walker`], but walking toward `target_x` and never past it.
///
/// Arrival checks want the walker within a pixel of its target. A step
/// bigger than that (any long `dt`, e.g. the 500 ms screen-off sim step)
/// would overshoot, turn around, and overshoot again forever, so the step
/// is clamped to the distance left. Returns true if the walker bounced
/// into a wall.
pub fn step_walker_to(
    character: &mut Character,
    ctx: &GameContext,
    target_x: i32,
    pixels_per_second: f32,
    dt: f32,
    accum: &mut f32,
) -> bool {
    let dir = if character.pos.x < target_x { 1 } else { -1 };
    let before = character.pos.x;
    let bounced = step_walker(character, ctx, dir, pixels_per_second, dt, accum);
    let crossed = (before - target_x).signum() * (character.pos.x - target_x).signum() < 0;
    if crossed {
        character.pos.x = target_x;
    }
    bounced
}

/// Distance from character.x to a target_x.
pub fn distance_to(character: &Character, target_x: i32) -> i32 {
    (character.pos.x - target_x).abs()
}

/// Scene transition table for auto scene-exit selection. Rooms
/// older firmware doesn't have come last, newest at the end (see
/// `neighbor_rooms`).
fn transitions_for(scene: SceneId) -> &'static [SceneId] {
    match scene {
        SceneId::Inside => &[SceneId::Bedroom, SceneId::Kitchen, SceneId::Outside, SceneId::Garage, SceneId::Bathroom, SceneId::Study],
        SceneId::Bedroom => &[SceneId::Inside, SceneId::Kitchen, SceneId::Bathroom, SceneId::Study],
        SceneId::Kitchen => &[SceneId::Inside, SceneId::Bedroom],
        SceneId::Outside => &[SceneId::Inside, SceneId::Treehouse, SceneId::Garage],
        SceneId::Treehouse => &[SceneId::Outside],
        SceneId::Garage => &[SceneId::Inside, SceneId::Outside],
        SceneId::Bathroom => &[SceneId::Inside, SceneId::Bedroom, SceneId::Study],
        SceneId::Study => &[SceneId::Inside, SceneId::Bedroom, SceneId::Bathroom],
        _ => &[],
    }
}

/// The rooms a pet can walk to from `scene` (none on vacation). On a
/// playdate, not the rooms the other pet's firmware doesn't have: it would
/// be left behind.
pub fn neighbor_rooms(ctx: &GameContext, scene: SceneId) -> &'static [SceneId] {
    let mut rooms = transitions_for(scene);
    if let Some(visit) = ctx.visit.as_ref() {
        while let Some((&last, rest)) = rooms.split_last() {
            if visit.knows_room(last) {
                break;
            }
            rooms = rest;
        }
    }
    rooms
}

/// A room the pet lives in and wanders between on its own.
pub fn is_home_room(scene: SceneId) -> bool {
    !transitions_for(scene).is_empty()
}

const SICK_OUTDOOR: &[SceneId] = &[SceneId::Outside, SceneId::Treehouse];

pub fn is_outdoor(scene: SceneId) -> bool {
    SICK_OUTDOOR.iter().any(|s| *s == scene)
}

/// Caught outdoors in rain/snow/storm: very likely to head indoors right away.
/// Ignores the low-energy gate (a tired cat still seeks shelter) and is
/// guaranteed once the pet is already sick.
pub fn shelter_exit(ctx: &mut GameContext) -> Option<NextBehavior> {
    if ctx.on_vacation || !is_outdoor(ctx.last_main_scene) {
        return None;
    }
    let p = match ctx.weather {
        Weather::Storm => 0.9,
        Weather::Rain | Weather::Snow => 0.7,
        _ => return None,
    };
    let p = if ctx.sickness >= 2.0 { 1.0 } else { p };
    let roll = rand::rand_f32(&mut ctx.rng);
    detail!(Pick, "shelter: chance {:.2}, roll {:.3} ({:?})", p, roll, ctx.last_main_scene);
    if roll > p {
        return None;
    }
    // Treehouse only connects to Outside; from there the next roll goes Inside.
    let dest = if ctx.last_main_scene == SceneId::Treehouse {
        SceneId::Outside
    } else {
        SceneId::Inside
    };
    log!(Pick, "getting out of the {:?}, to {:?}", ctx.weather, dest);
    Some(NextBehavior::GoTo(crate::behavior::GoToParams {
        target_x: ctx.scene_x_min,
        speed: 12.0,
        pending_scene: Some(dest),
        then: None,
    }))
}

/// The bathroom is no place to sleep: a cat about to goes to the bedroom.
pub fn sleep_elsewhere(next: NextBehavior, ctx: &mut GameContext) -> NextBehavior {
    if ctx.last_main_scene != SceneId::Bathroom
        || !matches!(next.id(), BehaviorId::Sleeping | BehaviorId::Napping)
    {
        return next;
    }
    log!(Pick, "sleepy, but not in the bathroom: off to Bedroom");
    // A nap agreed on with a visitor isn't happening here after all.
    ctx.together.nap_here = false;
    NextBehavior::GoTo(crate::behavior::GoToParams {
        target_x: ctx.scene_x_min,
        speed: 12.0,
        pending_scene: Some(SceneId::Bedroom),
        then: None,
    })
}

pub fn auto_select_scene_exit(ctx: &mut GameContext) -> Option<NextBehavior> {
    // Pet stays put on vacation. The player explicitly chooses "Go home".
    if ctx.on_vacation {
        return None;
    }
    let current = ctx.last_main_scene;
    let options = neighbor_rooms(ctx, current);
    if options.is_empty() {
        return None;
    }
    if ctx.energy < 15.0 {
        return None;
    }

    let outdoor_bad = matches!(ctx.weather, Weather::Rain | Weather::Storm | Weather::Snow);
    let temp_extreme = ctx.temperature < -1.0 || ctx.temperature > 33.0;
    let currently_outdoor = is_outdoor(current);

    // Per-destination weights.
    let mut weights: heapless::Vec<f32, 8> = heapless::Vec::new();
    for &dest in options {
        let mut w = 1.0_f32;
        if dest == SceneId::Kitchen {
            w += (50.0 - ctx.fullness).max(0.0) * 0.04;
        }
        if dest == SceneId::Garage {
            // Not somewhere to settle; mostly a curious cat's detour.
            w = 0.6 + (ctx.curiosity - 50.0).max(0.0) * 0.02;
        }
        if dest == SceneId::Bathroom {
            // It goes there when it needs to; otherwise just passing by.
            w = if ctx.litterbox.smelly() { 0.1 } else { 0.4 };
        }
        if dest == SceneId::Bedroom {
            w += (50.0 - ctx.comfort).max(0.0) * 0.02;
            w += (50.0 - ctx.energy).max(0.0) * 0.02;
        }
        if matches!(dest, SceneId::Outside | SceneId::Treehouse) && outdoor_bad {
            w *= 0.2;
        }
        if matches!(dest, SceneId::Outside | SceneId::Treehouse) && temp_extreme {
            w *= 0.2;
        }
        if currently_outdoor && outdoor_bad && dest == SceneId::Inside {
            w *= 3.0;
        }
        if currently_outdoor && temp_extreme && dest == SceneId::Inside {
            w *= 2.5;
        }
        let _ = weights.push(w);
    }

    // How strongly its needs pull it elsewhere decides whether it goes.
    let max_w = weights.iter().copied().fold(0.0_f32, f32::max);
    let mut p = (0.08 + (max_w - 1.0) * 0.05).min(0.4) + crate::spirit::curiosity::roam_chance(ctx);
    // Its inner life only sways where (stale rooms, liked rooms,
    // remembered ones), not how often.
    for (w, &dest) in weights.iter_mut().zip(options.iter()) {
        *w *= crate::spirit::curiosity::patrol_weight(ctx, dest);
    }
    if currently_outdoor && outdoor_bad {
        let floor = if ctx.weather == Weather::Storm { 0.70 } else { 0.45 };
        p = p.max(floor);
    }
    if currently_outdoor && temp_extreme {
        p = p.max(0.35);
    }

    let roll = rand::rand_f32(&mut ctx.rng);
    detail!(
        Pick, "leave the room: chance {:.3}, roll {:.3} ({:?}), weights {:?}",
        p,
        roll,
        current,
        &weights[..]
    );
    if roll > p {
        return None;
    }

    let total: f32 = weights.iter().sum();
    let mut r = rand::rand_range_f32(&mut ctx.rng, 0.0, total);
    let mut chosen = options[options.len() - 1];
    for (i, &w) in weights.iter().enumerate() {
        r -= w;
        if r <= 0.0 {
            chosen = options[i];
            break;
        }
    }

    Some(NextBehavior::GoTo(crate::behavior::GoToParams {
        target_x: ctx.scene_x_min,
        speed: 12.0,
        pending_scene: Some(chosen),
        then: None,
    }))
}

/// Sickness-tier auto-select blocking.
pub fn sick_blocks(id: BehaviorId, ctx: &GameContext) -> bool {
    if ctx.sickness < 2.0 {
        return false;
    }
    // A starving cat still tries to feed itself unless it's very sick.
    if id == BehaviorId::Hunting
        && ctx.fullness < crate::needs::HUNGER_SICK_BELOW
        && ctx.sickness < crate::needs::TOO_SICK_TO_HUNT
    {
        return false;
    }
    let mild = matches!(
        id,
        BehaviorId::Zoomies
            | BehaviorId::Mischief
            | BehaviorId::Hunting
            | BehaviorId::Investigating
            | BehaviorId::Pawing
            | BehaviorId::Observing
            | BehaviorId::Puzzled
            | BehaviorId::Playing
    );
    if mild {
        return true;
    }
    if ctx.sickness >= 5.0 {
        let clear = matches!(
            id,
            BehaviorId::Lounging
                | BehaviorId::Sniffing
                | BehaviorId::SelfGrooming
                | BehaviorId::Pacing
                | BehaviorId::Vocalizing
                | BehaviorId::Hiding
        );
        if clear {
            return true;
        }
    }
    false
}

/// Used by base.apply_location_bonus for the favourite-weather bonus.
pub fn fav_weather_bonus(ctx: &GameContext) -> (f32, f32) {
    use crate::context::FavWeather;
    if let Some(fav) = ctx.fav_weather {
        let matches = match (fav, ctx.weather) {
            (FavWeather::Sunny, Weather::Clear | Weather::Windy) => true,
            (FavWeather::Rainy, Weather::Rain | Weather::Storm) => true,
            (FavWeather::Snowy, Weather::Snow) => true,
            (FavWeather::Overcast, Weather::Cloudy | Weather::Overcast) => true,
            _ => false,
        };
        if matches {
            return (0.8, 0.3 * serenity_wellbeing_factor(ctx));
        }
    }
    (0.0, 0.0)
}

/// 0..1 multiplier for serenity gains based on how well the pet's needs are met.
pub fn serenity_wellbeing_factor(ctx: &GameContext) -> f32 {
    let mut score = 0u8;
    if ctx.fullness >= 60.0 {
        score += 1;
    }
    if ctx.energy >= 60.0 {
        score += 1;
    }
    if ctx.cleanliness >= 60.0 {
        score += 1;
    }
    if ctx.affection >= 50.0 {
        score += 1;
    }
    score as f32 / 4.0
}

/// Rest for `secs` of real time asleep: restore `rest`'s per-minute rates
/// (see `needs::SLEEP` / `needs::NAP`). Energy recovers better in the
/// bedroom, in the cat bed, and on a full belly; a sick or starving cat
/// rests poorly (`needs::rest_quality`).
pub fn apply_rest(ctx: &mut GameContext, rest: &crate::needs::Rest, secs: f32) {
    let minutes = secs / 60.0;
    let scene = ctx.last_main_scene;
    let mut bonus: heapless::Vec<(StatId, f32), 6> = heapless::Vec::new();
    for &(stat, per_min) in rest.per_min {
        bonus_add(&mut bonus, stat, per_min * minutes);
    }
    let mut energy = 1.0;
    if ctx.fullness > crate::needs::WELL_FED {
        energy *= rest.well_fed_energy;
    }
    if ctx.playfulness > 75.0 {
        bonus_scale(&mut bonus, StatId::Playfulness, 0.5);
    }
    if ctx.focus > 75.0 {
        bonus_scale(&mut bonus, StatId::Focus, 0.5);
    } else if ctx.focus < rest.low_focus_below {
        bonus_scale(&mut bonus, StatId::Focus, rest.low_focus_mult);
    }
    // A sick or starving cat sleeps badly: everything it restores shrinks.
    let quality = crate::needs::rest_quality(ctx.sickness, ctx.fullness);
    for e in bonus.iter_mut() {
        e.1 *= quality;
    }
    if scene == SceneId::Bedroom {
        energy *= rest.bedroom_energy;
        bonus_scale(&mut bonus, StatId::Comfort, rest.bedroom_comfort);
    }
    // Cold concrete floor.
    if scene == SceneId::Garage {
        bonus_scale(&mut bonus, StatId::Comfort, 0.85);
    }
    if !ctx.in_familiar_location {
        bonus_scale(&mut bonus, StatId::Comfort, 0.85);
    }
    if ctx.in_cat_bed {
        energy *= 1.15;
    }
    bonus_scale(&mut bonus, StatId::Energy, energy);
    ctx.apply_rest_changes(&bonus);
}

/// Log how rested it is as a nap or sleep ends.
pub fn log_rested(ctx: &GameContext) {
    log!(
        Stats, "{}: over, with energy {:.0}, comfort {:.0}, playfulness {:.0}, focus {:.0}",
        ctx.current_behavior_name.unwrap_or("rest"), ctx.energy, ctx.comfort, ctx.playfulness, ctx.focus
    );
}

/// Whether a curious cat thinks hard about what it's found (the spinner in
/// place of the question mark, see `ui::thought`). Cleverer cats ponder more.
pub fn thinks_hard(ctx: &mut GameContext) -> bool {
    let p = 0.10 + 0.40 * (ctx.intelligence / 100.0).clamp(0.0, 1.0);
    rand::rand_bool(&mut ctx.rng, p)
}

/// How long a cat sticks with a problem, as a share (0.25-1) of the time it
/// has: a focused cat keeps at it to the end, a scattered one gives up a
/// quarter of the way in.
pub fn attention_span(ctx: &GameContext) -> f32 {
    0.25 + 0.75 * (ctx.focus / 100.0).clamp(0.0, 1.0)
}

/// Seconds a puzzled cat thinks before giving up: about 4 when scattered,
/// 14 when fully focused, give or take one.
pub fn puzzle_patience(ctx: &mut GameContext) -> f32 {
    let base = 4.0 + 10.0 * (ctx.focus / 100.0).clamp(0.0, 1.0);
    rand::rand_range_f32(&mut ctx.rng, base - 1.0, base + 1.0)
}

/// Whether a cat thinking hard out of sight (screen off, or the balance
/// simulator) works it out (a `!` and sparkles) rather than giving up
/// stumped (a `?`). With the screen on it really tries (`spirit::mind`).
/// Cleverer cats work it out more often.
pub fn works_it_out(ctx: &mut GameContext) -> bool {
    let p = 0.35 + 0.50 * (ctx.intelligence / 100.0).clamp(0.0, 1.0);
    rand::rand_bool(&mut ctx.rng, p)
}
