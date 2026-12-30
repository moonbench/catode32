//! Holiday decorations that stand on a room's floors: jack-o'-lanterns in
//! the backyard and treehouse, the winter tree and its presents in the
//! living room. Strings of lights hang from the walls ([`draw_light_string`]).
//!
//! Each room lists what it puts out for each holiday ([`RoomDecor`]): a
//! spot it would like each thing in, and the floors it may stand on, best
//! first. [`place`] then finds each thing a free spot, never on top of a
//! plant, the room's fixed furniture or another decoration: it starts at
//! the wished-for spot (nudged by a seed, so pumpkins move about from year
//! to year), walks out left and right from there, and failing that tries
//! the next floor back or forward. Anything with nowhere to go is left out.
//!
//! The seed is the pet's (the host's on a playdate) and the year's, so the
//! layout is the same all year and different every year, and a guest sees
//! the host's layout.
//!
//! A decoration's [`Look`] is a body (a pumpkin) and, optionally, one of
//! the inserts that fit it drawn over its front (a carving, or the plain
//! uncarved face). The year's seed picks both, so a few bodies and a few
//! carvings make plenty of different jack-o'-lanterns.

use heapless::Vec;

use embedded_graphics::prelude::Point;

use crate::{
    assets::plants::{plant_sprite, pot_sprite, PotKind},
    gardening_ui::PlantSurface,
    holidays::{year_seed, Holiday, Holidays},
    plant_system::PlantLayer,
    render::{Renderer, Sprite, SpriteOpts},
    visit_world::ShownPlant,
};

/// Most decorations out in one room at once.
pub const MAX_PLACED: usize = 12;
/// Most things a decoration has to keep clear of in a room: its plants
/// (no more than [`crate::visit_world::SHOWN_PLANTS_MAX`]) and furniture.
pub const MAX_BLOCKERS: usize = 40;
/// Pixels kept clear between a decoration and its neighbours.
const GAP: i32 = 2;
/// How far each step of the walk for a free spot moves.
const STEP: i32 = 2;

/// How a decoration animates. With an insert, the insert does (the body
/// stays on frame 0).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Anim {
    /// Always frame 0.
    Still,
    /// Frame 0 by day, frame 1 at night (a jack-o'-lantern's candle). With
    /// only one frame (an uncarved pumpkin) it just stays dark.
    LitAtNight,
    /// Cycles through its frames, one every `period_ms`.
    Cycle { period_ms: u16 },
    /// Given a spot like any decoration, but the room draws it itself (the
    /// backyard's leaf pile, which grows and gets scattered).
    Room,
}

/// Something drawn over a decoration's body: a carving, say. Its own
/// size; `at` is where its top-left goes on the body.
pub struct Insert {
    pub sprite: &'static Sprite,
    pub at: (i8, i8),
}

/// How a decoration can look: its body, and the inserts that fit it, one
/// of which is picked (none if there are none).
pub struct Look {
    pub body: &'static Sprite,
    pub inserts: &'static [Insert],
    /// Whether the year's seed may draw it mirrored, insert and all.
    pub flips: bool,
}

impl Look {
    /// A body with nothing drawn over it, always the way it's drawn.
    pub const fn plain(body: &'static Sprite) -> Look {
        Look { body, inserts: &[], flips: false }
    }
}

/// One thing a room puts out for a holiday.
pub struct DecorSpec {
    /// One of these is picked (by the year's seed).
    pub looks: &'static [&'static Look],
    /// Floors it may stand on, best first: indices into the room's
    /// `floors`.
    pub floors: &'static [u8],
    /// World x (in its floor's own coordinates) it would like its middle at.
    pub x: i32,
    /// How far either way the year's seed moves that spot.
    pub jitter: i32,
    /// Stand by an earlier decoration in this list instead (`floors` and
    /// `x` are then unused).
    pub next_to: Option<Near>,
    /// Percent chance it's out at all this year.
    pub chance: u8,
    pub anim: Anim,
}

/// Where a decoration stands relative to an earlier one in its list (by
/// index). Wherever it ends up, it keeps clear of plants and furniture.
#[derive(Clone, Copy)]
pub enum Near {
    /// Beside it on its floor, its middle `dx` right of the other's and
    /// clear of it, like any decoration.
    Beside(u8, i32),
    /// In front of it on its floor, its middle `dx` right of the other's
    /// and its bottom `dy` rows lower than the floor (higher if negative).
    /// It may overlap that one (and is drawn after it), and others against
    /// it at a different `dy` (the lower drawn in front), but nothing else.
    Against { of: u8, dx: i32, dy: i8 },
}

/// What a room puts out for one holiday.
pub struct HolidayDecorSet {
    pub holiday: Holiday,
    pub specs: &'static [DecorSpec],
}

/// A span of floor that's taken, `x0..x1` in `layer`'s coordinates, on
/// the floor at row `y_snap` (a layer can have a floor and a shelf).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Blocker {
    pub layer: PlantLayer,
    pub y_snap: i32,
    pub x0: i32,
    pub x1: i32,
}

/// Everything a room needs to decorate.
pub struct RoomDecor {
    /// Keeps this room's layout from matching another's.
    pub tag: u32,
    /// The room's `WORLD_WIDTH`, for floors that run as far as their layer
    /// pans (`x_max: 0`).
    pub world_width: i32,
    /// Floors decorations stand on. `x_min..=x_max` bounds a decoration's
    /// left edge, like a plant pot's.
    pub floors: &'static [PlantSurface],
    /// The room's fixed furniture.
    pub blockers: &'static [Blocker],
    pub sets: &'static [HolidayDecorSet],
}

/// A decoration with its spot found.
#[derive(Clone, Copy)]
pub struct Placed {
    pub look: &'static Look,
    /// Which of its look's inserts it wears, if it has any.
    pub insert: Option<&'static Insert>,
    pub layer: PlantLayer,
    /// Left edge, in `layer`'s coordinates.
    pub x: i32,
    /// The row it stands on (its bottom row is the one above).
    pub y_snap: i32,
    pub anim: Anim,
    /// Drawn mirrored left to right.
    pub mirror: bool,
    /// Placed against another (`Near::Against`), drawn after it and `dy`
    /// rows below its floor.
    pub against: Option<i8>,
}

impl Placed {
    pub fn width(&self) -> i32 {
        self.look.body.width as i32
    }

    /// The sprite that animates: its insert, else its body.
    fn animated(&self) -> &'static Sprite {
        self.insert.map_or(self.look.body, |i| i.sprite)
    }
}

impl PartialEq for Placed {
    fn eq(&self, other: &Self) -> bool {
        core::ptr::eq(self.look, other.look)
            && match (self.insert, other.insert) {
                (Some(a), Some(b)) => core::ptr::eq(a, b),
                (a, b) => a.is_none() && b.is_none(),
            }
            && self.layer == other.layer
            && self.x == other.x
            && self.y_snap == other.y_snap
            && self.anim == other.anim
            && self.mirror == other.mirror
            && self.against == other.against
    }
}
impl Eq for Placed {}

impl core::fmt::Debug for Placed {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(
            f,
            "Placed({}x{} {:?} x={} y={})",
            self.look.body.width, self.look.body.height, self.layer, self.x, self.y_snap
        )
    }
}

/// The floor span a plant takes up: the wider of its pot and its plant,
/// around the middle it's drawn at (see `plant_renderer::draw_plant_at`).
pub fn plant_span(p: &ShownPlant) -> Blocker {
    let pot_w = pot_sprite(p.pot).map_or(0, |s| s.width as i32);
    let plant_w = p
        .seed
        .and_then(|seed| plant_sprite(seed, p.stage))
        .map_or(0, |s| s.width as i32);
    let x = p.x as i32;
    let mid = if p.pot == PotKind::Ground { x } else { x + pot_w / 2 };
    let half = (pot_w.max(plant_w) + 1) / 2;
    Blocker { layer: p.layer, y_snap: p.y as i32, x0: mid - half, x1: mid + half }
}

impl RoomDecor {
    /// The floor `p` takes up, if it stands on one of this room's
    /// decoration floors (a plant up on a shelf is in nobody's way).
    pub fn plant_blocker(&self, p: &ShownPlant) -> Option<Blocker> {
        self.floors
            .iter()
            .any(|f| f.layer == p.layer && f.y_snap == p.y as i32)
            .then(|| plant_span(p))
    }
}

/// How far a floor's decorations' left edges may go (`x_max: 0` is as far
/// as its layer pans, in a room with the usual background).
fn floor_x_max(floor: &PlantSurface, world_width: i32) -> i32 {
    if floor.x_max != 0 {
        return floor.x_max;
    }
    let p = crate::environment::PARALLAX[floor.layer.to_env() as usize];
    (128.0 * (1.0 - p) + world_width as f32 * p) as i32
}

fn overlaps(a0: i32, a1: i32, b0: i32, b1: i32) -> bool {
    a0 < b1 + GAP && b0 < a1 + GAP
}

/// Find spots for `specs` on `room`'s floors around `blockers`, laid out
/// by `seed`. Pure: the same inputs always give the same layout.
pub fn place(
    room: &RoomDecor,
    specs: &[DecorSpec],
    blockers: &[Blocker],
    seed: u64,
    out: &mut Vec<Placed, MAX_PLACED>,
) {
    // Where each spec ended up, for `next_to`.
    let mut at: [Option<usize>; MAX_PLACED] = [None; MAX_PLACED];
    // Which floor each placed decoration stands on, for `next_to`.
    let mut floor_at = [0u8; MAX_PLACED];
    // What each placed decoration stands against (`Near::Against`).
    let mut against_of: [Option<usize>; MAX_PLACED] = [None; MAX_PLACED];
    for (i, spec) in specs.iter().enumerate().take(MAX_PLACED) {
        let mut state = seed ^ (i as u64).wrapping_mul(0xA24B_AED4_963E_E407);
        let mut roll = || crate::pet_seed::next_expanded(&mut state);
        if (roll() % 100) as u8 >= spec.chance {
            continue;
        }
        if spec.looks.is_empty() {
            continue;
        }
        let look = spec.looks[(roll() % spec.looks.len() as u64) as usize];
        let insert = (!look.inserts.is_empty())
            .then(|| &look.inserts[(roll() % look.inserts.len() as u64) as usize]);
        let mirror = look.flips && roll() & 1 == 0;
        let w = look.body.width as i32;
        let jitter = if spec.jitter > 0 {
            (roll() % (2 * spec.jitter as u64 + 1)) as i32 - spec.jitter
        } else {
            0
        };
        let first_right = roll() & 1 == 0;

        let anchor = |j: u8| at.get(j as usize).copied().flatten();
        // The floors to try, where on them, and what it stands against.
        let mut against = None;
        let (floors, mid, tuck): (&[u8], i32, Option<usize>) = match spec.next_to {
            None => (spec.floors, spec.x + jitter, None),
            Some(Near::Beside(j, dx)) => {
                let Some(k) = anchor(j) else { continue };
                (core::slice::from_ref(&floor_at[k]), out[k].x + out[k].width() / 2 + dx + jitter, None)
            }
            Some(Near::Against { of, dx, dy }) => {
                let Some(k) = anchor(of) else { continue };
                against = Some(dy);
                (core::slice::from_ref(&floor_at[k]), out[k].x + out[k].width() / 2 + dx + jitter, Some(k))
            }
        };
        // What it stands against, and the others against that at another
        // height.
        let may_overlap = |i: usize| {
            tuck.is_some_and(|k| i == k || (against_of[i] == Some(k) && out[i].against != against))
        };

        let found = floors.iter().find_map(|&f| {
            let floor = room.floors.get(f as usize)?;
            let (layer, y_snap) = (floor.layer, floor.y_snap);
            let lo = floor.x_min;
            let hi = floor_x_max(floor, room.world_width);
            let want = (mid - w / 2).clamp(lo, hi.max(lo));
            let free = |x: i32| {
                x >= lo
                    && x <= hi
                    && !blockers
                        .iter()
                        .chain(room.blockers)
                        .any(|b| b.layer == layer && b.y_snap == y_snap && overlaps(x, x + w, b.x0, b.x1))
                    && !out.iter().enumerate().any(|(i, p)| {
                        !may_overlap(i) && p.layer == layer && p.y_snap == y_snap && overlaps(x, x + w, p.x, p.x + p.width())
                    })
            };
            let dir = if first_right { STEP } else { -STEP };
            let mut k = 0;
            loop {
                let a = want + dir * k;
                let b = want - dir * k;
                if (a < lo || a > hi) && (b < lo || b > hi) {
                    return None;
                }
                if free(a) {
                    return Some((f, layer, a, y_snap));
                }
                if k > 0 && free(b) {
                    return Some((f, layer, b, y_snap));
                }
                k += 1;
            }
        });
        if let Some((f, layer, x, y_snap)) = found {
            if out.push(Placed { look, insert, layer, x, y_snap, anim: spec.anim, mirror, against }).is_ok() {
                at[i] = Some(out.len() - 1);
                floor_at[out.len() - 1] = f;
                against_of[out.len() - 1] = tuck;
            }
        }
    }
}

/// Lay out everything `room` puts out for `holidays` this `year`.
pub fn place_room(
    room: &RoomDecor,
    holidays: Holidays,
    world_seed: u64,
    year: u32,
    blockers: &[Blocker],
    out: &mut Vec<Placed, MAX_PLACED>,
) {
    out.clear();
    for set in room.sets.iter().filter(|s| holidays.has(s.holiday)) {
        let seed = year_seed(world_seed, year, room.tag << 8 | set.holiday as u32);
        // Each set lays out after the ones before it, keeping clear of them.
        let mut more: Vec<Placed, MAX_PLACED> = Vec::new();
        let mut all: Vec<Blocker, MAX_BLOCKERS> = Vec::new();
        for b in blockers {
            let _ = all.push(*b);
        }
        for p in out.iter() {
            let _ = all.push(Blocker { layer: p.layer, y_snap: p.y_snap, x0: p.x, x1: p.x + p.width() });
        }
        place(room, set.specs, &all, seed, &mut more);
        for p in more {
            let _ = out.push(p);
        }
    }
}

/// Which frame of `p` to draw `t_ms` into the scene.
pub fn frame(p: &Placed, night: bool, t_ms: u32) -> usize {
    let n = p.animated().frames.len().max(1);
    match p.anim {
        Anim::Still | Anim::Room => 0,
        Anim::LitAtNight if night && n > 1 => 1,
        Anim::LitAtNight => 0,
        Anim::Cycle { period_ms } => ((t_ms / period_ms.max(1) as u32) as usize) % n,
    }
}

/// Draw the decorations standing on `layer`, scrolled by `camera_offset`.
pub fn draw_layer(
    renderer: &mut Renderer,
    placed: &[Placed],
    layer: PlantLayer,
    camera_offset: i32,
    night: bool,
    t_ms: u32,
) {
    // Those standing against others after the rest, back (highest) to
    // front.
    let mut order: Vec<&Placed, MAX_PLACED> =
        placed.iter().filter(|p| p.layer == layer && p.anim != Anim::Room).collect();
    order.sort_unstable_by_key(|p| p.against.map_or(i16::MIN, i16::from));
    for p in order {
        let sx = p.x - camera_offset;
        if sx + p.width() < 0 || sx > 128 {
            continue;
        }
        let body = p.look.body;
        let pos = Point::new(sx, p.y_snap + p.against.unwrap_or(0) as i32 - body.height as i32);
        let f = frame(p, night, t_ms);
        let opts = |frame| SpriteOpts { frame, mirror_h: p.mirror, ..Default::default() };
        match p.insert {
            Some(insert) => {
                renderer.draw_sprite(body, pos, opts(0));
                // Mirrored, the insert's offset counts from the body's
                // right edge instead.
                let mut ax = insert.at.0 as i32;
                if p.mirror {
                    ax = body.width as i32 - ax - insert.sprite.width as i32;
                }
                let at = pos + Point::new(ax, insert.at.1 as i32);
                renderer.draw_sprite(insert.sprite, at, opts(f));
            }
            None => renderer.draw_sprite(body, pos, opts(f)),
        }
    }
}

/// A string of holiday lights hung between screen x `x0` and `x1` from row
/// `y`, sagging `sag` pixels in the middle. Bulbs every few pixels take
/// turns lighting up, in three groups.
pub fn draw_light_string(renderer: &mut Renderer, x0: i32, x1: i32, y: i32, sag: i32, t_ms: u32) {
    if x1 <= x0 || x1 < 0 || x0 > 128 {
        return;
    }
    let span = x1 - x0;
    let droop = |x: i32| {
        // A parabola through both ends, `sag` deep in the middle.
        let u = x - x0;
        y + 4 * sag * u * (span - u) / (span * span).max(1)
    };
    // The wire: every other pixel, so it reads as thin.
    let mut x = x0.max(0);
    while x <= x1.min(127) {
        if (x - x0) % 2 == 0 {
            renderer.draw_pixel(Point::new(x, droop(x)), true);
        }
        x += 1;
    }
    let phase = light_phase(t_ms);
    let mut i = 0;
    let mut bx = x0 + BULB_SPACING / 2;
    while bx < x1 {
        if (0..128).contains(&bx) {
            draw_bulb(renderer, bx, droop(bx) + 1, (i + phase) % 3 != 0);
        }
        i += 1;
        bx += BULB_SPACING;
    }
}

/// A string of holiday lights hanging straight down at screen x `x` from
/// row `y0` to row `y1`, its bulbs taking turns like [`draw_light_string`]'s.
pub fn draw_light_strand(renderer: &mut Renderer, x: i32, y0: i32, y1: i32, t_ms: u32) {
    if !(-1..=128).contains(&x) {
        return;
    }
    let mut y = y0.max(0);
    while y <= y1.min(63) {
        if (y - y0) % 2 == 0 {
            renderer.draw_pixel(Point::new(x, y), true);
        }
        y += 1;
    }
    let phase = light_phase(t_ms);
    let mut i = 0;
    let mut by = y0 + BULB_SPACING / 2;
    while by < y1 - 2 {
        draw_bulb(renderer, x, by, (i + phase) % 3 != 0);
        i += 1;
        by += BULB_SPACING;
    }
}

/// Pixels between bulbs on a string of lights.
const BULB_SPACING: i32 = 5;

/// Which of the three groups of bulbs is dark right now.
fn light_phase(t_ms: u32) -> i32 {
    (t_ms / 450 % 3) as i32
}

/// One bulb hanging from the wire at (`x`, `y`): lit, a little cross;
/// dark, a single dot.
fn draw_bulb(renderer: &mut Renderer, x: i32, y: i32, lit: bool) {
    renderer.draw_pixel(Point::new(x, y), true);
    if lit {
        renderer.draw_pixel(Point::new(x, y + 1), true);
        renderer.draw_pixel(Point::new(x - 1, y + 1), true);
        renderer.draw_pixel(Point::new(x + 1, y + 1), true);
        renderer.draw_pixel(Point::new(x, y + 2), true);
    }
}
