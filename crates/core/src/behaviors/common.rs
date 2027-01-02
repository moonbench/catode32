use embedded_graphics::prelude::Point;
#[cfg(not(feature = "desktop"))]
use micromath::F32Ext;

use crate::{
    assets::character::{Look, LookKind, PoseId, ALL_POSES},
    behavior::{BehaviorId, NextBehavior},
    character::{back_stroke, head_center_x, head_top_y},
    context::{GameContext, StatId},
    entities::character::Character,
    rand,
    scene::SceneId,
    time_system::{Season, Weather},
};

/// The changes a behavior makes to the cat's stats, added up before they're
/// applied. One entry a stat: big changes are damped, so a stat applied in
/// two goes would end up somewhere else than with their sum.
pub struct Bonus(heapless::Vec<(StatId, f32), { StatId::COUNT }>);

impl Bonus {
    pub fn new(changes: &[(StatId, f32)]) -> Self {
        let mut bonus = Self(heapless::Vec::new());
        for &(stat, delta) in changes {
            bonus.add(stat, delta);
        }
        bonus
    }

    pub fn add(&mut self, stat: StatId, delta: f32) {
        if let Some(entry) = self.0.iter_mut().find(|e| e.0 == stat) {
            entry.1 += delta;
        } else {
            let _ = self.0.push((stat, delta));
        }
    }

    /// Add `changes` at `strength`, or nothing if that's 0.
    pub fn add_at(&mut self, strength: f32, changes: &[(StatId, f32)]) {
        if strength != 0.0 {
            for &(stat, delta) in changes {
                self.add(stat, delta * strength);
            }
        }
    }

    /// Multiply what's there for `stat` so far.
    pub fn scale(&mut self, stat: StatId, factor: f32) {
        if let Some(entry) = self.0.iter_mut().find(|e| e.0 == stat) {
            entry.1 *= factor;
        }
    }

    /// Multiply everything so far.
    pub fn scale_all(&mut self, factor: f32) {
        for entry in &mut self.0 {
            entry.1 *= factor;
        }
    }
}

impl core::ops::Deref for Bonus {
    type Target = [(StatId, f32)];

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl core::ops::DerefMut for Bonus {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.0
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

/// A cat on its way somewhere glances aside this often, first after
/// `ASIDE_AFTER_SECS`, for `ASIDE_SECS`.
const ASIDE_EVERY_SECS: f32 = 4.5;
const ASIDE_AFTER_SECS: f32 = 1.5;
const ASIDE_SECS: f32 = 1.2;

fn aside(pose: PoseId, look: Look, t: f32) -> PoseId {
    let now = (ASIDE_AFTER_SECS..ASIDE_AFTER_SECS + ASIDE_SECS).contains(&(t % ASIDE_EVERY_SECS));
    pose.looking(look).filter(|_| now).unwrap_or(pose)
}

/// `pose`, `t` seconds in, now and then glancing back over its shoulder. For
/// walks and runs whose eyes don't turn by themselves.
pub fn over_shoulder(pose: PoseId, t: f32) -> PoseId {
    aside(pose, Look::Back, t)
}

/// Angry `pose`, `t` seconds in, now and then glaring at the player. For the
/// ones whose eyes don't turn by themselves.
pub fn glare(pose: PoseId, t: f32) -> PoseId {
    aside(pose, Look::Player, t)
}

/// Chance that a neutral side pose is shown with its other eyes, which look
/// a little unhappy: rare when nothing's wrong, more when the cat is hungry,
/// bored or sleepy, by how many of those it is (0 to 3).
const OTHER_EYES_CHANCE: [f32; 4] = [0.02, 0.10, 0.125, 0.15];
/// Fullness, fulfillment or energy under this counts as hungry, bored or
/// sleepy.
const OTHER_EYES_BELOW: f32 = 40.0;

/// `pose`, or sometimes the same pose with its other neutral eyes
/// (`PoseId::other_eyes`). Like `maybe_wrap_tail`, it rolls on top of a
/// pick; call it first, so either look can have its tail wrapped.
pub fn maybe_other_eyes(ctx: &mut GameContext, pose: PoseId) -> PoseId {
    let Some(other) = pose.other_eyes() else {
        return pose;
    };
    let wants = [ctx.fullness, ctx.fulfillment, ctx.energy]
        .iter()
        .filter(|v| **v < OTHER_EYES_BELOW)
        .count();
    if rand::rand_bool(&mut ctx.rng, OTHER_EYES_CHANCE[wants]) {
        other
    } else {
        pose
    }
}

/// Chance that a pose looking down is shown with its other eyes.
const OTHER_DOWN_CHANCE: f32 = 0.4;

/// `pose`, or sometimes the same pose with its other looking-down eyes
/// (`PoseId::other_down`). Like `maybe_wrap_tail`, it rolls on top of a
/// pick; call it first, so either look can have its tail wrapped.
pub fn vary_down(rng: &mut u32, pose: PoseId) -> PoseId {
    match pose.other_down() {
        Some(other) if rand::rand_bool(rng, OTHER_DOWN_CHANCE) => other,
        _ => pose,
    }
}

/// How long the eyes rest on one spot while looking about, and how often
/// they're straight ahead.
const SCAN_MIN_SECS: f32 = 1.0;
const SCAN_MAX_SECS: f32 = 3.5;
const SCAN_STRAIGHT: f32 = 0.4;

/// Straight, ahead and back, in one kind of eyes (`LookKind`).
type ScanLooks = [Option<Look>; 3];
const ROOM_LOOKS: ScanLooks = [None, Some(Look::Ahead), Some(Look::Back)];
const DOWN_LOOKS: ScanLooks = [Some(Look::Down), Some(Look::DownAhead), Some(Look::DownBack)];
const LOW_LOOKS: ScanLooks = [Some(Look::Low), Some(Look::LowAhead), Some(Look::LowBack)];

/// Eyes wandering over the floor or about the room. They stay in one kind of
/// eyes throughout, only changing which way they look.
pub struct Scan {
    /// Not picked yet for a scan of the floor, which has two kinds.
    looks: Option<ScanLooks>,
    look: Option<Look>,
    left: f32,
}

impl Scan {
    /// Over the floor: down, ahead and back.
    pub const fn floor() -> Self {
        Self { looks: None, look: None, left: 0.0 }
    }

    /// About the room: ahead and back.
    pub const fn room() -> Self {
        Self { looks: Some(ROOM_LOOKS), look: None, left: 0.0 }
    }

    pub fn update(&mut self, rng: &mut u32, base: PoseId, dt: f32) -> PoseId {
        let looks = *self.looks.get_or_insert_with(|| {
            if rand::rand_bool(rng, LOW_EYES_CHANCE) { LOW_LOOKS } else { DOWN_LOOKS }
        });
        self.left -= dt;
        if self.left <= 0.0 {
            self.left = rand::rand_range_f32(rng, SCAN_MIN_SECS, SCAN_MAX_SECS);
            self.look = if rand::rand_bool(rng, SCAN_STRAIGHT) {
                looks[0]
            } else {
                looks[rand::rand_range_u32(rng, 1, 2) as usize]
            };
        }
        self.look.and_then(|l| base.looking(l)).unwrap_or(base)
    }
}

/// Looking about at nothing much: the chance a second, for how long, and how
/// often it's about the room rather than over the floor.
const GLANCE_RATE: f32 = 0.04;
const GLANCE_MIN_SECS: f32 = 4.0;
const GLANCE_MAX_SECS: f32 = 9.0;
const GLANCE_ROOM: f32 = 0.6;
/// How often it looks at the player instead, facing out and side-on.
const GLANCE_STARE_OUT: f32 = 0.35;
const GLANCE_STARE_SIDE: f32 = 0.15;
/// How long the pose shows as it is before or between glances, so a new
/// face isn't gone again in a moment.
const GLANCE_REST_SECS: f32 = 5.0;

/// A cat sitting or lying about, now and then looking around itself.
#[derive(Default)]
pub struct Glances {
    /// Looking about, or with no scan, staring at the player.
    now: Option<(Option<Scan>, f32)>,
    /// Seconds since it last was, or since the pose changed.
    rested: f32,
}

impl Glances {
    /// The pose has shown as it is for long enough to change it.
    pub fn settled(&self) -> bool {
        self.now.is_none() && self.rested >= GLANCE_REST_SECS
    }

    /// Stop looking about: the pose is new, or something else has its eye.
    pub fn stop(&mut self) {
        self.now = None;
        self.rested = 0.0;
    }

    /// `base`, with its eyes where they are now.
    pub fn update(&mut self, rng: &mut u32, base: PoseId, dt: f32) -> PoseId {
        if let Some((scan, left)) = &mut self.now {
            *left -= dt;
            if *left > 0.0 {
                return match scan {
                    Some(scan) => scan.update(rng, base, dt),
                    None => base.looking(Look::Player).unwrap_or(base),
                };
            }
            self.stop();
            return base;
        }
        self.rested += dt;
        if !self.settled() {
            return base;
        }
        let room = base.looking(Look::Ahead).is_some();
        let floor = base.looking(Look::Down).is_some();
        if (room || floor) && rand::rand_bool(rng, GLANCE_RATE * dt) {
            let stare_chance = if base.looks_out() { GLANCE_STARE_OUT } else { GLANCE_STARE_SIDE };
            let stare = base.looking(Look::Player).is_some() && rand::rand_bool(rng, stare_chance);
            // Its other neutral eyes can't look aside: the plain ones would
            // come and go.
            let other = ALL_POSES
                .iter()
                .filter_map(|p| p.other_eyes())
                .any(|p| p == base || p.tail_wrapped() == Some(base));
            let room = room && (!floor || (!other && rand::rand_bool(rng, GLANCE_ROOM)));
            let secs = rand::rand_range_f32(rng, GLANCE_MIN_SECS, GLANCE_MAX_SECS);
            let scan = if room { Scan::room() } else { Scan::floor() };
            self.now = Some(((!stare).then_some(scan), secs));
        }
        base
    }
}

/// The eyes of a side pose: how far in front of the cat's `pos.x`, and how
/// high above the floor.
const EYES_AHEAD: i32 = 12;
const EYES_HEIGHT: i32 = 26;
/// Height above the floor from which something is worth looking up at.
pub const LOOK_UP_FROM: i32 = 34;
/// Height above the floor under which it's worth looking down at.
pub const LOOK_DOWN_UNDER: i32 = 18;
/// How far either side of the eyes counts as straight down.
const DOWN_SPAN: i32 = 14;
/// How far off something low has to be before the eyes are about level on it.
const FAR_SPAN: i32 = 42;
/// Facing out, how far to either side something up or level has to be to look
/// that way.
const OUT_SPAN: i32 = 10;
/// Chance of following things on the floor with the lower eyes.
const LOW_EYES_CHANCE: f32 = 0.5;
/// Shortest a look is held, so the eyes don't flicker after a thing that
/// bobs about.
const LOOK_HOLD_SECS: f32 = 0.8;
/// Shortest one kind of eyes is held before another (`LookKind`).
const KIND_HOLD_SECS: f32 = 2.0;

/// Eyes following something in the air or on the floor, by swapping the
/// pose's eyes (`PoseId::looking`).
#[derive(Default)]
pub struct Gaze {
    /// Follow low things with the lower eyes.
    low: bool,
    shown: Option<(PoseId, LookKind)>,
    held: f32,
    kind_held: f32,
}

impl Gaze {
    /// Starting to watch something, with either set of looking-down eyes.
    pub fn new(rng: &mut u32) -> Self {
        Self { low: rand::rand_bool(rng, LOW_EYES_CHANCE), ..Self::default() }
    }

    /// The kind of eyes shown has been held long enough to stop watching.
    pub fn settled(&self) -> bool {
        self.kind_held >= KIND_HOLD_SECS
    }

    /// Nothing to follow any more: the eyes stay put for `dt`.
    pub fn linger(&mut self, dt: f32) {
        self.held += dt;
        self.kind_held += dt;
    }

    /// `base` looking at something `ahead` px in front of the cat (negative
    /// behind it) and `height` px above its floor. Something right under its
    /// nose level with the eyes, and poses that can't look that way, get
    /// `base` itself.
    pub fn follow(&mut self, base: PoseId, ahead: i32, height: i32, dt: f32) -> PoseId {
        self.linger(dt);
        // Sitting facing out, the head is right over its feet.
        let front = matches!(
            base,
            PoseId::SittingForwardOut | PoseId::SittingForwardAloof | PoseId::SittingForwardContent
        );
        let eyes = if front { 0 } else { EYES_AHEAD };
        let off = ahead - eyes;
        let level = (LOOK_DOWN_UNDER..LOOK_UP_FROM).contains(&height);
        let look = if base.looks_out() && height >= LOOK_DOWN_UNDER {
            let up = height >= LOOK_UP_FROM;
            // The higher it is, the further off before it's to one side.
            let span = OUT_SPAN.max((height - EYES_HEIGHT) / 2);
            match (off.abs() < span, off > 0) {
                (true, _) => up.then_some(Look::Up),
                (_, true) => Some(if up { Look::UpAhead } else { Look::Ahead }),
                (_, false) => Some(if up { Look::UpBack } else { Look::Back }),
            }
        } else if height >= LOOK_UP_FROM {
            Some(if off > (height - EYES_HEIGHT) / 2 { Look::UpAhead } else { Look::Up })
        } else if off > FAR_SPAN || (level && off > DOWN_SPAN) {
            Some(Look::Ahead)
        } else if off < -FAR_SPAN || (level && off < -DOWN_SPAN) {
            Some(Look::Back)
        } else if level {
            None
        } else {
            let [down, front, back] = if self.low {
                [Look::Low, Look::LowAhead, Look::LowBack]
            } else {
                [Look::Down, Look::DownAhead, Look::DownBack]
            };
            Some(if off > DOWN_SPAN {
                front
            } else if off < -DOWN_SPAN {
                back
            } else {
                down
            })
        };
        let look = look.filter(|&l| base.looking(l).is_some());
        let want = look.and_then(|l| base.looking(l)).unwrap_or(base);
        let kind = LookKind::of(look);
        if let Some((shown, shown_kind)) = self.shown {
            let too_soon = self.held < LOOK_HOLD_SECS
                || (kind != shown_kind && self.kind_held < KIND_HOLD_SECS);
            if shown == want || too_soon {
                return shown;
            }
            if kind != shown_kind {
                self.kind_held = 0.0;
            }
        }
        self.shown = Some((want, kind));
        self.held = 0.0;
        want
    }
}

/// How far in front of the cat `x` is, negative behind it.
pub fn ahead_of(character: &Character, x: i32) -> i32 {
    (x - character.pos.x) * if character.mirror_h { 1 } else { -1 }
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

/// Chance the cat refuses the player, from the stats it minds: 0 with each at
/// or over its threshold, rising to 1 as any of them nears 0.
pub fn refusal_chance(ctx: &GameContext, thresholds: &[(StatId, f32)]) -> f32 {
    let mut willing = 1.0_f32;
    for &(stat, threshold) in thresholds {
        let value = ctx.stat(stat);
        if value < threshold {
            willing *= 1.0 - (threshold - value) / threshold;
        }
    }
    1.0 - willing
}

/// How a cat refuses the player (play, petting, a psst...). Returns the
/// pose to hold, and whether to storm off once the refusal is over. A cat
/// that's merely not in the mood picks from `calm`; an upset one either
/// lies down angry or stands annoyed and then storms off. Not when sick,
/// and not up on the furniture, where there's nowhere to stomp to.
pub fn refusal(ctx: &mut GameContext, calm: &[PoseId]) -> (PoseId, bool) {
    let upset = crate::behaviors::idle::mood(ctx) == crate::behaviors::idle::Mood::Upset;
    if !upset || ctx.sickness >= 2.0 {
        let pose = pick_pose(&mut ctx.rng, calm);
        return (vary_down(&mut ctx.rng, pose), false);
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

/// How far the cat bed lifts a cat sleeping in it, as a draw offset
/// (negative is up); 0 when it isn't in the bed.
pub fn bed_lift(ctx: &GameContext) -> i32 {
    if ctx.in_cat_bed { -4 - ctx.cat_bed_raise } else { 0 }
}

/// The pose to pet or groom the cat in without moving it
/// (`PoseId::petted`). A sick cat that's lying down stays just as it is.
pub fn cared_pose(ctx: &GameContext, pose: PoseId) -> Option<PoseId> {
    if ctx.sickness >= 2.0 && pose.lies_down() {
        return Some(pose);
    }
    pose.petted()
}

/// How a hand or brush moves over the cat.
pub struct Stroke {
    /// Sweeping to and fro over the head of a cat that's up: sweeps a
    /// second, how wide, and how far it lifts at the ends.
    pub sweeps_per_sec: f32,
    pub span: f32,
    pub lift: f32,
    /// Stroking the whole back of a cat that's lying down: seconds for a
    /// stroke and the way back.
    pub back_secs: f32,
}

/// Share of a back stroke spent on the fur; the rest is the lifted return.
const STROKE_SHARE: f32 = 0.72;
/// How high the hand lifts on its way back to the head.
const RETURN_LIFT: f32 = 8.0;

impl Stroke {
    /// Top-left of a `width` by `height` sprite, `time` seconds in.
    pub fn at(
        &self,
        pose: PoseId,
        screen: Point,
        mirror_h: bool,
        time: f32,
        (width, height): (u16, u16),
    ) -> Point {
        let (width, height) = (width as i32, height as i32);
        let data = pose.data();
        if pose.lies_down() {
            let cycle = (time / self.back_secs) % 1.0;
            let (t, lift) = if cycle < STROKE_SHARE {
                (cycle / STROKE_SHARE, 0.0)
            } else {
                let back = (cycle - STROKE_SHARE) / (1.0 - STROKE_SHARE);
                (1.0 - back, RETURN_LIFT * (core::f32::consts::PI * back).sin())
            };
            let p = back_stroke(data, screen, mirror_h, t);
            return Point::new(p.x - width / 2, p.y - height - lift as i32);
        }
        let raw = (time * self.sweeps_per_sec) % 2.0;
        let t = if raw <= 1.0 { raw } else { 2.0 - raw };
        // Resting on the head at the bottom of the arc.
        let base_y = (head_top_y(data, screen, mirror_h) - height) as f32 - self.lift;
        let offset = (self.span * (t - 0.5)) as i32;
        let x = head_center_x(data, screen, mirror_h) + if mirror_h { offset } else { -offset };
        Point::new(x - width / 2, (base_y + self.lift * (core::f32::consts::PI * t).sin()) as i32)
    }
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

pub fn is_outdoor(scene: SceneId) -> bool {
    matches!(scene, SceneId::Outside | SceneId::Treehouse)
}

/// How much of the weather reaches a cat in `scene`: all of it in the yard,
/// a bit less under the treehouse's branches, none indoors.
pub fn weather_exposure(scene: SceneId) -> f32 {
    match scene {
        SceneId::Treehouse => 0.75,
        _ if is_outdoor(scene) => 1.0,
        _ => 0.0,
    }
}

/// Out in rain, a storm or snow.
pub fn caught_in_weather(ctx: &GameContext) -> bool {
    is_outdoor(ctx.last_main_scene) && ctx.weather.is_bad()
}

/// How much a cat out in bad weather wants to be in, 0 to 1. It hardly minds
/// a little rain, but more and more as it gets soaked; snow it minds from the
/// start.
pub fn shelter_urge(ctx: &GameContext) -> f32 {
    if !caught_in_weather(ctx) {
        0.0
    } else if ctx.weather == Weather::Snow {
        1.0
    } else {
        ctx.wetness.level() * ctx.wetness.level()
    }
}

/// Caught outdoors in rain/snow/storm: heads indoors, more likely the
/// stronger its [`shelter_urge`] and a bit less so from the treehouse.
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
    let p = if ctx.sickness >= 2.0 {
        1.0
    } else {
        p * weather_exposure(ctx.last_main_scene) * shelter_urge(ctx)
    };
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

    let outdoor_bad = ctx.weather.is_bad();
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
        p = p.max(floor * weather_exposure(current) * shelter_urge(ctx));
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

/// Comfort and serenity from the cat's favourite weather, 0 in any other.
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

/// What the cat's favourite weather adds, while it lasts.
pub fn add_fav_weather(bonus: &mut Bonus, ctx: &GameContext) {
    let (comfort, serenity) = fav_weather_bonus(ctx);
    bonus.add(StatId::Comfort, comfort);
    bonus.add(StatId::Serenity, serenity);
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
    let mut bonus = Bonus::new(rest.per_min);
    bonus.scale_all(minutes);
    let mut energy = 1.0;
    if ctx.fullness > crate::needs::WELL_FED {
        energy *= rest.well_fed_energy;
    }
    if ctx.playfulness > 75.0 {
        bonus.scale(StatId::Playfulness, 0.5);
    }
    if ctx.focus > 75.0 {
        bonus.scale(StatId::Focus, 0.5);
    } else if ctx.focus < rest.low_focus_below {
        bonus.scale(StatId::Focus, rest.low_focus_mult);
    }
    // A sick or starving cat sleeps badly: everything it restores shrinks.
    let quality = crate::needs::rest_quality(ctx.sickness, ctx.fullness);
    bonus.scale_all(quality);
    if scene == SceneId::Bedroom {
        energy *= rest.bedroom_energy;
        bonus.scale(StatId::Comfort, rest.bedroom_comfort);
    }
    // Cold concrete floor.
    if scene == SceneId::Garage {
        bonus.scale(StatId::Comfort, 0.85);
    }
    if !ctx.in_familiar_location {
        bonus.scale(StatId::Comfort, 0.85);
    }
    if ctx.in_cat_bed {
        energy *= 1.15;
    }
    bonus.scale(StatId::Energy, energy);
    ctx.apply_rest_changes(&bonus);
}

/// What the end of a nap or sleep of `secs` does, `progress` of the way in:
/// healing, medicine and wear.
pub fn rested(ctx: &mut GameContext, progress: f32, secs: f32) {
    // Medicine only works on a full rest; an interrupted one keeps it
    // pending. Plain healing is per minute asleep (`needs::rest_healing`).
    let use_medicine = ctx.medicine_pending && progress >= 1.0;
    if use_medicine {
        ctx.medicine_pending = false;
    }
    // A full rest is when worn accessories may wear (once a day).
    if progress >= 1.0 {
        ctx.wear_accessory_after_rest();
    }
    if ctx.sickness > 0.0 {
        let recovery = crate::needs::rest_healing(progress * secs / 60.0, ctx.fullness, use_medicine);
        let was = ctx.sickness;
        ctx.sickness = (was - recovery).max(0.0);
        crate::needs::log_sickness(was, ctx.sickness);
    }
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
