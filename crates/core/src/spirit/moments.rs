//! Moments: the few things in a cat's life that stand out.
//!
//! Regular things live in rhythms and habits; one-off things are kept here
//! as a handful of moments, each with a strength that fades. Being
//! remembered strengthens a moment again, less so the stronger it already
//! is. When the ring is full, a new moment pushes out the faintest.
//!
//! Moments live in the cat's own time: game days, its age as Pet Info
//! shows it, the same days its seasons and holidays run on.
//!
//! - **Coming home** (adoption) is kept for life: it never fades and is
//!   never pushed out. A cat from before moments existed gets it back,
//!   dated day 0, when its world (and its age) began.
//! - **Seasonal moments** (snow, a meteor shower watched from outdoors)
//!   are one memory each, renewed every day the season brings one. Through
//!   the rest of the year it fades, and the next snow or shower makes it
//!   fresh again, so there's always another to come.
//! - **The rest** (a new place learned, a friend met, a long-awaited
//!   reunion, being nursed through a bad illness, working something hard
//!   out, a night the moon joins the planets) can happen again and again; the same kind within four weeks is
//!   one moment.
//!
//! They surface only through behaviour, never as text: asleep, the cat
//! sometimes dreams of one (a thought bubble with its icon in place of the
//! z's), and a year on, on the cat's birthdays, a moment comes back
//! strongly and is dreamt of more that day.

#[cfg(not(feature = "desktop"))]
use micromath::F32Ext;

use crate::context::GameContext;
use crate::time_system::Weather;
use crate::ui::bubble::BubbleIcon;

pub const SLOTS: usize = 12;
/// Fading per game day: half strength in half a year (182 days).
const DAILY: f32 = 0.99620;
/// Seasonal moments fade faster: half strength in 60 days, so by the next
/// winter last winter's snow is faint.
const SEASONAL_DAILY: f32 = 0.98851;
/// Most a recall strengthens a moment; less the stronger it already is, so
/// a moment recalled every day settles around three quarters strength and
/// never shuts new ones out.
const RECALL: f32 = 12.0;
const ANNIVERSARY_RECALL: u8 = 60;
/// A year of game days (`time_system`).
const YEAR_DAYS: u32 = 365;
/// The same kind of moment this close together (game days) is one moment.
const MERGE_DAYS: u32 = 28;
/// At most one dream per this many real seconds: a cat that sleeps in
/// many short bouts doesn't dream more.
const DREAM_GAP_SECS: u32 = 2 * 3600;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Kind {
    Adopted = 1,
    /// Snow (save id 2 was "first snow"; it's the latest snow now).
    Snow = 2,
    NewPlace = 3,
    FriendMet = 4,
    Reunion = 5,
    Nursed = 6,
    /// A meteor shower, watched from outdoors.
    Meteors = 7,
    /// Worked something hard out (`spirit::mind`): a stretch problem, or a
    /// new best hash.
    Eureka = 8,
    /// The night the moon joined the planets (`planets::Alignment`).
    Alignment = 9,
}

impl Kind {
    pub fn from_id(v: u8) -> Option<Self> {
        Some(match v {
            1 => Kind::Adopted,
            2 => Kind::Snow,
            3 => Kind::NewPlace,
            4 => Kind::FriendMet,
            5 => Kind::Reunion,
            6 => Kind::Nursed,
            7 => Kind::Meteors,
            8 => Kind::Eureka,
            9 => Kind::Alignment,
            _ => return None,
        })
    }

    pub fn icon(self) -> BubbleIcon {
        match self {
            Kind::Adopted => BubbleIcon::Home,
            Kind::Snow => BubbleIcon::Cold,
            Kind::NewPlace => BubbleIcon::Star,
            Kind::FriendMet => BubbleIcon::Lonely,
            Kind::Reunion | Kind::Nursed => BubbleIcon::Heart,
            Kind::Meteors => BubbleIcon::Meteor,
            Kind::Eureka => BubbleIcon::Idea,
            Kind::Alignment => BubbleIcon::Crescent,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Kind::Adopted => "adopted",
            Kind::Snow => "snow",
            Kind::NewPlace => "place",
            Kind::FriendMet => "friend",
            Kind::Reunion => "reunion",
            Kind::Nursed => "nursed",
            Kind::Meteors => "meteors",
            Kind::Eureka => "eureka",
            Kind::Alignment => "alignment",
        }
    }

    /// Kept for life.
    pub fn lifelong(self) -> bool {
        self == Kind::Adopted
    }

    /// One memory, renewed each time the season brings it.
    pub fn seasonal(self) -> bool {
        matches!(self, Kind::Snow | Kind::Meteors)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Moment {
    pub kind: Kind,
    /// Game day it happened (`GameContext::day_number`).
    pub day: u32,
    pub strength: u8,
}

#[derive(Clone, Debug, Default)]
pub struct Moments {
    /// Saved.
    pub ring: heapless::Vec<Moment, SLOTS>,
    /// Day each was last recalled (RAM only), by ring index.
    recalled: [u32; SLOTS],
    /// Worst sickness of the current illness (RAM only).
    peak_sickness: f32,
    /// On a playdate at the last look (RAM only).
    was_visiting: bool,
    /// Dreams since boot (RAM only; debug page, balance report).
    pub dreams: u32,
    /// Clock seconds of the last dream (RAM only).
    last_dream: Option<u32>,
    /// What it dreamt of last (RAM only; the crystal ball).
    dreamt: Option<BubbleIcon>,
    /// Game day the ring was last faded to. Saved; `None` until known.
    pub rolled: Option<u32>,
}

impl Moments {
    pub const fn new() -> Self {
        Self {
            ring: heapless::Vec::new(),
            recalled: [0; SLOTS],
            peak_sickness: 0.0,
            was_visiting: false,
            dreams: 0,
            last_dream: None,
            dreamt: None,
            rolled: None,
        }
    }

    /// What it dreamt of, if it was within `secs` of clock time `now`.
    pub fn dreamt_within(&self, now: u32, secs: u32) -> Option<BubbleIcon> {
        self.last_dream.filter(|&t| now.saturating_sub(t) < secs).and(self.dreamt)
    }

    pub fn has(&self, kind: Kind) -> bool {
        self.ring.iter().any(|m| m.kind == kind)
    }

    fn find(&self, kind: Kind) -> Option<usize> {
        self.ring.iter().position(|m| m.kind == kind)
    }

    /// Keep a moment.
    pub fn keep(&mut self, mut m: Moment) {
        if m.kind.lifelong() {
            m.strength = u8::MAX;
            if self.has(m.kind) {
                return;
            }
        }
        if m.kind.seasonal() {
            // Renewed: as recent as today, as strong as ever.
            if let Some(i) = self.find(m.kind) {
                let o = &mut self.ring[i];
                o.day = m.day;
                o.strength = o.strength.max(m.strength);
                return;
            }
        } else if let Some(i) = self
            .ring
            .iter()
            .position(|o| o.kind == m.kind && o.day.abs_diff(m.day) < MERGE_DAYS)
        {
            if m.strength > self.ring[i].strength {
                self.ring[i] = m;
            }
            return;
        }
        if self.ring.push(m).is_ok() {
            return;
        }
        // Full: the faintest goes, if fainter than this. A lifelong moment
        // is never the one to go, and always gets in.
        let faintest = self
            .ring
            .iter()
            .enumerate()
            .filter(|(_, o)| !o.kind.lifelong())
            .min_by_key(|(_, o)| o.strength)
            .map(|(i, o)| (i, o.strength));
        if let Some((i, s)) = faintest {
            if m.strength > s || m.kind.lifelong() {
                self.ring[i] = m;
                self.recalled[i] = 0;
            }
        }
    }

    /// Game days went by: fade, and bring back anniversaries.
    pub fn roll(&mut self, from_day: u32, to_day: u32) {
        let days = to_day.saturating_sub(from_day).min(1000);
        let (keep, keep_seasonal) = (DAILY.powi(days as i32), SEASONAL_DAILY.powi(days as i32));
        for m in self.ring.iter_mut() {
            if m.kind.lifelong() {
                continue;
            }
            if m.kind.seasonal() {
                m.strength = ((m.strength as f32) * keep_seasonal) as u8;
                continue;
            }
            m.strength = ((m.strength as f32) * keep) as u8;
            let age = to_day.saturating_sub(m.day);
            // Any anniversary passed in the days just gone.
            if age >= YEAR_DAYS && age % YEAR_DAYS < days.max(1) {
                m.strength = m.strength.saturating_add(ANNIVERSARY_RECALL);
            }
        }
        let before = self.ring.len();
        self.ring.retain(|m| m.strength > 0);
        if self.ring.len() != before {
            self.recalled = [0; SLOTS];
        }
    }

    fn recall(&mut self, i: usize, day: u32) {
        if self.recalled[i] != day {
            self.recalled[i] = day;
            let s = self.ring[i].strength as f32;
            self.ring[i].strength = (s + RECALL * (1.0 - s / 255.0) + 0.5).min(255.0) as u8;
        }
    }
}

fn anniversary(m: &Moment, day: u32) -> bool {
    if m.kind.seasonal() {
        return false;
    }
    let age = day.saturating_sub(m.day);
    age >= YEAR_DAYS && age % YEAR_DAYS == 0
}

/// Record a moment happening now.
pub fn happened(ctx: &mut GameContext, kind: Kind, strength: f32) {
    let m = Moment {
        kind,
        day: ctx.day_number,
        strength: (strength.clamp(0.0, 1.0) * 255.0) as u8,
    };
    log!(Spirit, "a moment to remember: {} (strength {:.2})", kind.label(), m.strength as f32 / 255.0);
    ctx.spirit.moments.keep(m);
}

/// A cat from before moments were kept: give it back its homecoming, on
/// day 0 (a world, and the cat's age, begin with its adoption). Called
/// after a save is loaded; does nothing for a cat that has one, or with no
/// cat yet.
pub fn ensure_adoption(ctx: &mut GameContext) {
    if ctx.pet_name.is_empty() || ctx.spirit.moments.has(Kind::Adopted) {
        return;
    }
    ctx.spirit.moments.keep(Moment { kind: Kind::Adopted, day: 0, strength: u8::MAX });
}

/// Fade to today's game day. Called from `spirit::advance`. A clock set
/// back (the Debug time tools) just starts counting from there.
pub fn advance(ctx: &mut GameContext) {
    let today = ctx.day_number;
    let mo = &mut ctx.spirit.moments;
    match mo.rolled {
        Some(d) if d < today => mo.roll(d, today),
        Some(d) if d == today => return,
        _ => {}
    }
    mo.rolled = Some(today);
}

/// A moment the world brings today, once a day while it lasts.
fn once_today(ctx: &mut GameContext, kind: Kind, strength: f32) {
    let today = ctx.day_number;
    let mo = &ctx.spirit.moments;
    if mo.find(kind).is_some_and(|i| mo.ring[i].day == today) {
        return;
    }
    happened(ctx, kind, strength);
}

/// Watch for moments that come from the world. Called from
/// `spirit::advance`.
pub fn watch(ctx: &mut GameContext) {
    if ctx.weather == Weather::Snow {
        once_today(ctx, Kind::Snow, 0.8);
    }
    if ctx.meteor_shower_happening() && crate::behaviors::common::is_outdoor(ctx.last_main_scene) {
        once_today(ctx, Kind::Meteors, 0.85);
    }
    // Seen through a window too, but best from outdoors.
    if ctx.moon_alignment_happening() && crate::sky::meteor_weather_ok(ctx.weather) {
        let outdoors = crate::behaviors::common::is_outdoor(ctx.last_main_scene);
        once_today(ctx, Kind::Alignment, if outdoors { 0.9 } else { 0.6 });
    }

    let visiting = ctx.visit.is_some();
    if visiting && !ctx.spirit.moments.was_visiting {
        let social = (ctx.sociability / 100.0).clamp(0.0, 1.0);
        happened(ctx, Kind::FriendMet, 0.4 + 0.4 * social);
    }
    ctx.spirit.moments.was_visiting = visiting;

    // Through a bad illness and out the other side.
    let mo = &mut ctx.spirit.moments;
    if ctx.sickness >= 5.0 {
        mo.peak_sickness = mo.peak_sickness.max(ctx.sickness);
    } else if mo.peak_sickness >= 5.0 && ctx.sickness < 1.0 {
        let peak = core::mem::take(&mut mo.peak_sickness);
        happened(ctx, Kind::Nursed, 0.5 + peak / 20.0);
    }
}

/// Fallen asleep: maybe dream, of a moment if one comes, else of whatever is
/// on its mind (`brain::stray_dream`). Returns the dream's icon.
pub fn dream(ctx: &mut GameContext) -> Option<BubbleIcon> {
    let now = ctx.spirit.clock.secs();
    if ctx.spirit.moments.last_dream.is_some_and(|t| now.saturating_sub(t) < DREAM_GAP_SECS) {
        return None;
    }
    let icon = match remembered(ctx) {
        Some(kind) => {
            log!(Dream, "dreaming of {}", kind.label());
            kind.icon()
        }
        None => super::brain::stray_dream(ctx)?,
    };
    let mo = &mut ctx.spirit.moments;
    mo.dreams += 1;
    mo.last_dream = Some(now);
    mo.dreamt = Some(icon);
    Some(icon)
}

/// A moment to dream of, if one comes, recalled.
fn remembered(ctx: &mut GameContext) -> Option<Kind> {
    let day = ctx.day_number;
    // Coming home is always there; it's dreamt of now and then, not every
    // time (except on its anniversary).
    let weight = |m: &Moment| {
        let base = if m.kind.lifelong() { 0.4 } else { 1.0 };
        m.strength as f32 * base * if anniversary(m, day) { 3.0 } else { 1.0 }
    };
    let total: f32 = ctx.spirit.moments.ring.iter().map(weight).sum();
    if total <= 0.0 {
        return None;
    }
    let strongest = ctx.spirit.moments.ring.iter().map(weight).fold(0.0, f32::max);
    let chance = 0.15 + 0.35 * (strongest / 255.0).min(1.0);
    if !crate::rand::rand_bool(&mut ctx.rng, chance) {
        return None;
    }
    let mut r = crate::rand::rand_range_f32(&mut ctx.rng, 0.0, total);
    let mut pick = 0;
    for (i, m) in ctx.spirit.moments.ring.iter().enumerate() {
        r -= weight(m);
        pick = i;
        if r <= 0.0 {
            break;
        }
    }
    let mo = &mut ctx.spirit.moments;
    mo.recall(pick, day);
    Some(mo.ring[pick].kind)
}
