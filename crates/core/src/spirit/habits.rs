//! Path dependence: what the cat's own life writes on top of its genome.
//!
//! Every behaviour is an *episode*. When one ends, the cat weighs how it
//! went: how it felt through it, and how that changed, against how that
//! behaviour usually goes for it. Better than usual, or with the player
//! around for it, and the cat leans a little more toward doing it again.
//! Worse, a little less. The traits stay the priors; this is a slow,
//! fading layer of experience on top (half-life about two weeks), so two
//! cats with the same genome drift apart by what happened to them.
//!
//! The same weighing teaches it:
//! - **Likings** for the particular toy, food and room involved: a learned
//!   second favourite beside the genome's, which never changes. Likings
//!   show in behaviour only (which toy it picks, how happy a meal makes
//!   it, which rooms it heads for), never in rewards.
//! - **A favourite spot** per room: where rests went well. The more
//!   consistent, the more often it walks there first to settle down.
//!
//! Baselines and the running episode are RAM only; affinities, likings and
//! spots are saved.

#[cfg(not(feature = "desktop"))]
use micromath::F32Ext;

use crate::behavior::{BehaviorId, GoToParams, GoToThen, NextBehavior};
use crate::context::GameContext;
use crate::save_v1::{behavior_id, food_id, toy_id};
use crate::scene::SceneId;

/// Slots by behaviour save id (`save_v1::behavior_id`), with room to grow.
pub const SLOTS: usize = 48;
pub const TOYS: usize = 8;
pub const FOODS: usize = 24;
pub const ROOMS: usize = 8;

/// How far one episode moves an affinity, per unit of advantage.
const AFFINITY_RATE: f32 = 0.05;
/// How far one episode moves a liking, per unit of advantage.
const LIKING_RATE: f32 = 0.08;
/// Extra advantage when the player was around for something the cat
/// chose to do: a cat comes to do what its person is there for.
const PLAYER_BONUS: f32 = 0.3;
/// How fast a behaviour's usual outcome is learned.
const BASELINE_RATE: f32 = 0.1;
/// Daily fading: affinities halve in about two weeks, likings and spots in
/// about a month.
const AFFINITY_DAILY: f32 = 0.95;
const LIKING_DAILY: f32 = 0.98;
const SPOT_DAILY: f32 = 0.98;
/// Largest lean an affinity gives a behaviour's priority.
const AFFINITY_LEAN: f32 = 0.15;
/// Spread of rest positions (px) that counts as no spot at all.
const SPOT_SD_NONE: f32 = 100.0;
/// Chance of walking to a fully trusted spot before settling.
const SPOT_REDIRECT: f32 = 0.5;
/// Closer than this to the spot, it settles where it is.
const SPOT_NEAR: f32 = 20.0;
/// An outcome at least this far from usual is worth a line in the log.
const LOG_ABOVE: f32 = 0.2;

/// The thing an episode was about.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Subject {
    Toy(crate::context::ToyVariant),
    Food(crate::context::FoodItem),
}

/// Where rests go well in one room.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Spot {
    pub x: f32,
    pub var: f32,
    /// How much it has learned here, 0..1.
    pub weight: f32,
}

impl Spot {
    pub const fn new() -> Self {
        Self { x: 0.0, var: SPOT_SD_NONE * SPOT_SD_NONE, weight: 0.0 }
    }

    pub fn sd(&self) -> f32 {
        self.var.max(0.0).sqrt()
    }

    /// How much it trusts this spot, 0..1: learned, and consistent.
    pub fn confidence(&self) -> f32 {
        self.weight * (1.0 - self.sd() / SPOT_SD_NONE).clamp(0.0, 1.0)
    }

    fn learn(&mut self, x: f32, w: f32) {
        if self.weight <= 0.0 {
            self.x = x;
        }
        let a = 0.25 * w;
        let d = x - self.x;
        self.x += a * d;
        self.var = (1.0 - a) * (self.var + a * d * d);
        self.weight = (self.weight + 0.1 * w).min(1.0);
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Episode {
    id: BehaviorId,
    /// How it felt at the start.
    felt: f32,
    /// Clock seconds at the start.
    since: u32,
    /// Started by the player (a trigger), not chosen by the cat.
    by_player: bool,
}

#[derive(Clone, Debug)]
pub struct Habits {
    /// Leaning toward each behaviour, −1..1, by save id. Saved.
    pub affinity: [f32; SLOTS],
    /// Learned likings, −1..1, by save id: signed, so the ups and downs of
    /// ordinary days cancel out instead of piling up; only liking (above
    /// zero) shows. Saved.
    pub toys: [f32; TOYS],
    pub food: [f32; FOODS],
    /// By room save id (`save_v1::scene_id`).
    pub rooms: [f32; ROOMS],
    /// Favourite spot per room, by room save id. Saved.
    pub spots: [Spot; ROOMS],
    /// How each behaviour usually goes (RAM only).
    baseline: [f32; SLOTS],
    known: u64,
    episode: Option<Episode>,
    /// The next behaviour to start is the player's doing (RAM only).
    pub next_by_player: bool,
    /// The last episode weighed: behaviour and advantage (debug page).
    pub last: Option<(BehaviorId, f32)>,
    /// Walks to a favourite spot since boot (RAM only; balance report).
    pub spot_walks: u32,
}

impl Habits {
    pub const fn new() -> Self {
        Self {
            affinity: [0.0; SLOTS],
            toys: [0.0; TOYS],
            food: [0.0; FOODS],
            rooms: [0.0; ROOMS],
            spots: [Spot::new(); ROOMS],
            baseline: [0.0; SLOTS],
            known: 0,
            episode: None,
            next_by_player: false,
            last: None,
            spot_walks: 0,
        }
    }

    /// A day went by.
    pub fn fade(&mut self, days: u32) {
        let f = |rate: f32| rate.powi(days.min(400) as i32);
        let (a, l, s) = (f(AFFINITY_DAILY), f(LIKING_DAILY), f(SPOT_DAILY));
        self.affinity.iter_mut().for_each(|v| *v *= a);
        self.toys.iter_mut().chain(self.food.iter_mut()).chain(self.rooms.iter_mut()).for_each(|v| *v *= l);
        self.spots.iter_mut().for_each(|sp| sp.weight *= s);
    }
}

impl Default for Habits {
    fn default() -> Self {
        Self::new()
    }
}

fn slot(id: BehaviorId) -> usize {
    (behavior_id(id) as usize).min(SLOTS - 1)
}

/// Room save id for the rooms it lives in.
fn room_slot(scene: SceneId) -> Option<usize> {
    crate::behaviors::common::is_home_room(scene).then(|| crate::save_v1::scene_id(scene) as usize)
}

/// Not episodes of their own: walking somewhere, hopping, standing about.
fn weighed(id: BehaviorId) -> bool {
    !matches!(id, BehaviorId::GoTo | BehaviorId::Climbing | BehaviorId::Idle)
}

fn is_rest(id: BehaviorId) -> bool {
    matches!(id, BehaviorId::Sleeping | BehaviorId::Napping | BehaviorId::Lounging | BehaviorId::Kneading)
}

/// A behaviour started.
pub fn begin(ctx: &mut GameContext, id: BehaviorId) {
    super::brain::on_behavior(ctx, id);
    let felt = super::mood::valence(ctx);
    let since = ctx.spirit.clock.secs();
    let h = &mut ctx.spirit.habits;
    if !weighed(id) {
        // A walk or hop on the way: the flag waits for what follows.
        h.episode = None;
        return;
    }
    let by_player = core::mem::take(&mut h.next_by_player);
    h.episode = Some(Episode { id, felt, since, by_player });
}

/// Set the running behaviour's episode aside while the player pets or
/// grooms the cat; [`put_back`] carries on with it.
pub fn set_aside(ctx: &mut GameContext) -> Option<Episode> {
    ctx.spirit.habits.episode.take()
}

pub fn put_back(ctx: &mut GameContext, episode: Option<Episode>) {
    ctx.spirit.habits.episode = episode;
}

/// The running behaviour ended (`completed` or cut short). `subject` is
/// the toy or food it was about; `x` where the cat is, if known.
pub fn end(ctx: &mut GameContext, id: BehaviorId, subject: Option<Subject>, completed: bool, x: Option<i32>) {
    let Some(ep) = ctx.spirit.habits.episode.take() else {
        return;
    };
    if ep.id != id {
        return;
    }
    // On a playdate it's someone else's home and someone else's toys.
    if ctx.visit.is_some() {
        return;
    }
    match subject {
        Some(Subject::Toy(t)) => ctx.spirit.brain.light(super::senses::toy(t)),
        Some(Subject::Food(f)) => ctx.spirit.brain.light(super::senses::food(f)),
        // Playing with nothing in particular is the player's hand.
        None if id == BehaviorId::Playing => ctx.spirit.brain.light(super::senses::Sense::GroundToy),
        None => {}
    }
    if subject.is_some_and(|s| is_favourite(ctx, s)) {
        ctx.spirit.brain.light(super::senses::Sense::Favourite);
    }
    let now_felt = super::mood::valence(ctx);
    let player_was_here = ctx.spirit.visits.last_seen > ep.since;
    let room = room_slot(ctx.last_main_scene);
    let in_bathroom = ctx.last_main_scene == SceneId::Bathroom;
    // Up on the furniture isn't a spot on the floor it can walk to.
    let x = x.filter(|_| ctx.perch.is_none());
    let h = &mut ctx.spirit.habits;

    // How it went: how good it felt, and what it did for the feeling.
    let felt = 0.5 * (ep.felt + now_felt);
    let outcome = felt + (now_felt - ep.felt);
    let s = slot(id);
    let bit = 1u64 << s;
    if h.known & bit == 0 {
        h.known |= bit;
        h.baseline[s] = outcome;
    }
    let mut adv = outcome - h.baseline[s];
    h.baseline[s] += BASELINE_RATE * (outcome - h.baseline[s]);
    if !ep.by_player && player_was_here {
        adv += PLAYER_BONUS;
    }
    // Cut short counts for less.
    let adv = (adv * if completed { 1.0 } else { 0.5 }).clamp(-1.0, 1.0);
    h.last = Some((id, adv));

    if !ep.by_player {
        h.affinity[s] = (h.affinity[s] + AFFINITY_RATE * adv).clamp(-1.0, 1.0);
    }
    if adv.abs() >= LOG_ABOVE {
        log!(
            Spirit, "{} went {} than usual ({:+.2}); its leaning toward it is {:+.2}",
            id.name(), if adv > 0.0 { "better" } else { "worse" }, adv, h.affinity[s]
        );
    } else {
        detail!(Spirit, "{} went as usual ({:+.2}); its leaning toward it is {:+.2}", id.name(), adv, h.affinity[s]);
    }
    let like = |v: &mut f32| *v = (*v + LIKING_RATE * adv).clamp(-1.0, 1.0);
    match subject {
        Some(Subject::Toy(t)) => {
            if let Some(v) = h.toys.get_mut(toy_id(t) as usize) {
                like(v);
            }
        }
        Some(Subject::Food(f)) => {
            if let Some(v) = h.food.get_mut(food_id(f) as usize) {
                like(v);
            }
        }
        None => {}
    }
    if is_rest(id) {
        if let Some(r) = room {
            // The bathroom never becomes a favourite.
            if !in_bathroom {
                like(&mut h.rooms[r]);
            }
            if let (true, Some(x)) = (completed && adv > -0.05, x) {
                h.spots[r].learn(x as f32, (0.5 + 2.0 * adv).clamp(0.2, 1.0));
            }
        }
    }
}

/// How its habits lean on behaviour `id` (priority to take off).
pub fn lean(id: BehaviorId, ctx: &GameContext) -> f32 {
    AFFINITY_LEAN * ctx.spirit.habits.affinity[slot(id)]
}

/// Liking from which the toy or food it likes best is a favourite.
const FAVOURITE_FROM: f32 = 0.15;

/// Whether `s` is a favourite: one it was born with, or the one it has
/// come to like best.
fn is_favourite(ctx: &GameContext, s: Subject) -> bool {
    let best = |all: &[f32], i: u8| {
        let mine = all.get(i as usize).copied().unwrap_or(0.0);
        mine >= FAVOURITE_FROM && all.iter().all(|&v| v <= mine)
    };
    let h = &ctx.spirit.habits;
    match s {
        Subject::Toy(t) => Some(t) == ctx.fav_toy || best(&h.toys, toy_id(t)),
        Subject::Food(f) => Some(f) == ctx.fav_meal || Some(f) == ctx.fav_snack || best(&h.food, food_id(f)),
    }
}

/// Learned liking for a toy, 0..1.
pub fn toy_liking(ctx: &GameContext, t: crate::context::ToyVariant) -> f32 {
    ctx.spirit.habits.toys.get(toy_id(t) as usize).copied().unwrap_or(0.0).max(0.0)
}

/// Learned liking for a food, 0..1.
pub fn food_liking(ctx: &GameContext, f: crate::context::FoodItem) -> f32 {
    ctx.spirit.habits.food.get(food_id(f) as usize).copied().unwrap_or(0.0).max(0.0)
}

/// Learned liking for a room, 0..1.
pub fn room_liking(ctx: &GameContext, scene: SceneId) -> f32 {
    room_slot(scene).map(|r| ctx.spirit.habits.rooms[r]).unwrap_or(0.0).max(0.0)
}

/// About to settle down somewhere: sometimes walk to its spot first.
pub fn maybe_go_to_spot(next: NextBehavior, ctx: &mut GameContext, x: i32) -> NextBehavior {
    let then = match next {
        NextBehavior::Sleeping => GoToThen::Sleeping,
        NextBehavior::Napping => GoToThen::Napping,
        NextBehavior::Lounging => GoToThen::Lounging,
        _ => return next,
    };
    if ctx.visit.is_some() || ctx.perch.is_some() {
        return next;
    }
    let Some(r) = room_slot(ctx.last_main_scene) else {
        return next;
    };
    let spot = ctx.spirit.habits.spots[r];
    // Somewhere it can walk to in this room as it is now.
    let target = (spot.x as i32).clamp(ctx.scene_x_min, ctx.scene_x_max);
    if (target - x).abs() < SPOT_NEAR as i32 {
        return next;
    }
    if !crate::rand::rand_bool(&mut ctx.rng, SPOT_REDIRECT * spot.confidence()) {
        return next;
    }
    log!(Spirit, "off to its favourite spot in {:?}, x={}", ctx.last_main_scene, target);
    ctx.spirit.habits.spot_walks += 1;
    NextBehavior::GoTo(GoToParams {
        target_x: target,
        speed: 12.0,
        pending_scene: None,
        then: Some(then),
    })
}
