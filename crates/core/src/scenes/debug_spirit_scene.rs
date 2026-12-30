//! Debug page for the cat's inner life (`spirit`): the hidden values the
//! game never shows, as text and, after some of the text pages, as
//! pictures (the rhythm flower, the entropy waterfall, the mood map, the
//! spot map and the brain's web). On the brain's cell page Left/Right pick
//! the cell. Up/Down flip pages. On the clock page and the rhythm
//! flower Right moves the real-time clock on an hour and Left a day, for
//! testing what the cat learns about the hours of the day.

use core::f32::consts::PI;
use core::fmt::Write as _;

use embedded_graphics::prelude::{Point, Size};
use heapless::String;

#[cfg(not(feature = "desktop"))]
use micromath::F32Ext;

use crate::{
    context::GameContext,
    input::{Button, Buttons},
    render::Renderer,
    scene::{Scene, SceneId},
    spirit::brain::{CELLS, KEPT, SETTLED},
    spirit::senses::SENSES,
    spirit::clock::{DAY_SECS, HOUR_SECS},
    spirit::entropy::Source,
    spirit::rhythm::{CEILING, ON, ONE},
    ui::dither,
};

/// FONT_6X10 line height.
const ROW_HEIGHT: i32 = 10;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Page {
    Clock,
    Entropy,
    Visits,
    Rhythm,
    Feelings,
    Mood,
    MoodMap,
    Curiosity,
    Habits,
    Spots,
    Moments,
    Mind,
    BrainWeb,
    BrainCell,
}

/// In order: each picture after the text page it draws.
const PAGES: [Page; 14] = [
    Page::Clock,
    Page::Entropy,
    Page::Visits,
    Page::Rhythm,
    Page::Feelings,
    Page::Mood,
    Page::MoodMap,
    Page::Curiosity,
    Page::Habits,
    Page::Spots,
    Page::Moments,
    Page::Mind,
    Page::BrainWeb,
    Page::BrainCell,
];

type Line = String<24>;

pub struct DebugSpiritScene {
    page: usize,
    /// The cell shown on the brain's cell page.
    cell: usize,
}

impl DebugSpiritScene {
    pub fn new() -> Self {
        Self { page: 0, cell: 0 }
    }
}

fn duration(out: &mut Line, secs: u32) {
    let _ = write!(
        out,
        "{}d {:02}:{:02}:{:02}",
        secs / DAY_SECS,
        (secs % DAY_SECS) / HOUR_SECS,
        (secs % HOUR_SECS) / 60,
        secs % 60
    );
}

/// Twelve hours of the rhythm, from `from`: `#` expected, `+` building,
/// `.` a trace, space nothing. The current hour is shown as `^` if empty.
fn hours(out: &mut Line, ctx: &GameContext, from: u8) {
    let r = &ctx.spirit.visits.rhythm;
    let now = ctx.spirit.clock.hour();
    let _ = write!(out, "{:02} ", from);
    for h in from..from + 12 {
        let days = r.bins()[h as usize] as f32 / ONE;
        let c = if r.expects(h) {
            '#'
        } else if days >= 1.0 {
            '+'
        } else if days > 0.1 {
            '.'
        } else if h == now {
            '^'
        } else {
            ' '
        };
        let _ = out.push(c);
    }
}

fn clock_page(ctx: &GameContext, lines: &mut [Line; 6]) {
    let sp = &ctx.spirit;
    let _ = lines[0].push_str("Clock ");
    duration(&mut lines[0], sp.clock.secs());
    let _ = lines[1].push_str("Cont. ");
    duration(&mut lines[1], sp.clock.continuous_secs());
    let _ = write!(lines[2], "Hour {:02} >+1h <+1d", sp.clock.hour());
    let _ = write!(lines[3], "Pool {:016x}", sp.pool);
    let _ = write!(lines[4], "RNG  {:08x}", ctx.rng);
    let _ = write!(lines[5], "Stirs {} {}", sp.stirs, sp.last_stir.label());
}

fn visits_page(ctx: &GameContext, lines: &mut [Line; 6]) {
    let sp = &ctx.spirit;
    let v = &sp.visits;
    let ago = if v.last_seen == 0 { 0 } else { sp.clock.secs().saturating_sub(v.last_seen) };
    let _ = write!(lines[0], "Seen {}m ago", ago / 60);
    // The gap is learned as log2 minutes.
    let usual = libm_exp2(v.gap.mean);
    let _ = write!(lines[1], "Gap ~{:.0}m sd{:.2}", usual, v.gap.sd());
    let _ = write!(
        lines[2],
        "Last {}m {}",
        sp.last_gap / 60,
        sp.last_greeting.map(|g| g.label()).unwrap_or("-")
    );
    let _ = write!(
        lines[3],
        "Routine {} {}",
        if crate::spirit::visits::knows_routine(ctx) { "yes" } else { "no" },
        if sp.waiting { "WAITING" } else { "" }
    );
    hours(&mut lines[4], ctx, 0);
    hours(&mut lines[5], ctx, 12);
}

fn feelings_page(ctx: &GameContext, lines: &mut [Line; 6]) {
    let sp = &ctx.spirit;
    let a = &sp.affect;
    let _ = write!(lines[0], "Excitement {:.2}", a.excitement);
    let _ = write!(lines[1], "Alarm      {:.2}", a.alarm);
    let _ = write!(lines[2], "Interest   {:.2}", a.interest);
    let _ = write!(
        lines[3],
        "Place {:.2} ~{:.2}",
        sp.place.last,
        sp.place.novelty.mean
    );
    let _ = write!(
        lines[4],
        "Seen f{} t{} a{}",
        sp.seen.food.count_ones(),
        sp.seen.toys.count_ones(),
        sp.seen.accessories.count_ones()
    );
    let _ = write!(lines[5], "Home {}", if ctx.in_familiar_location { "yes" } else { "no" });
}

fn mood_page(ctx: &GameContext, lines: &mut [Line; 6]) {
    use crate::spirit::mood;
    let m = &ctx.spirit.mood;
    let _ = write!(lines[0], "Feels {}", mood::feeling(ctx));
    let _ = write!(lines[1], "Valence {:+.2} ({:+.2})", mood::valence(ctx), m.valence);
    let _ = write!(lines[2], "Arousal  {:.2} ({:.2})", mood::arousal(ctx), m.arousal);
    let _ = write!(lines[3], "Mood    {:+.2}", m.mood);
    let _ = write!(lines[4], "Drift   {:+.2}", m.drift);
    let q = mood::quadrants(ctx);
    let _ = write!(
        lines[5],
        "E{:.1} C{:.1} D{:.1} G{:.1}",
        q.elated, q.content, q.distressed, q.glum
    );
}

fn curiosity_page(ctx: &GameContext, lines: &mut [Line; 6]) {
    use crate::scene::SceneId;
    use crate::spirit::curiosity::room_staleness;
    let c = &ctx.spirit.curiosity;
    let _ = write!(lines[0], "Fascinated {:.2}", c.fascination);
    let _ = write!(lines[1], "Overwhelm  {:.2}", c.overwhelm);
    match c.last {
        Some(st) => {
            let _ = write!(lines[2], "Scan new {:.2} lrn {:.2}", st.new, st.learning);
        }
        None => {
            let _ = write!(lines[2], "Scan -");
        }
    }
    let _ = write!(lines[3], "Used to new {:.2}", ctx.spirit.place.novelty.mean);
    let stale = |r| ((room_staleness(ctx, r) * 100.0) as u32).min(99);
    let _ = write!(
        lines[4],
        "Stale I{:2} B{:2} K{:2}",
        stale(SceneId::Inside),
        stale(SceneId::Bedroom),
        stale(SceneId::Kitchen)
    );
    let _ = write!(
        lines[5],
        "      O{:2} T{:2} G{:2}",
        stale(SceneId::Outside),
        stale(SceneId::Treehouse),
        stale(SceneId::Garage)
    );
}

fn habits_page(ctx: &GameContext, lines: &mut [Line; 6]) {
    use crate::save_v1::{behavior_from_id, food_from_id, scene_id, toy_from_id};
    let h = &ctx.spirit.habits;
    // Strongest leanings either way.
    let (mut best, mut worst) = ((0usize, 0.0f32), (0usize, 0.0f32));
    for (i, &a) in h.affinity.iter().enumerate() {
        if a > best.1 {
            best = (i, a);
        }
        if a < worst.1 {
            worst = (i, a);
        }
    }
    let name = |i: usize| behavior_from_id(i as u8).map(|b| b.name()).unwrap_or("-");
    let _ = write!(lines[0], "+ {} {:.2}", name(best.0), best.1);
    let _ = write!(lines[1], "- {} {:.2}", name(worst.0), worst.1);
    match h.last {
        Some((id, adv)) => {
            let _ = write!(lines[2], "Last {} {:+.2}", id.name(), adv);
        }
        None => {
            let _ = write!(lines[2], "Last -");
        }
    }
    let top = |run: &[f32]| {
        run.iter()
            .enumerate()
            .fold((0usize, 0.0f32), |b, (i, &v)| if v > b.1 { (i, v) } else { b })
    };
    let (t, tv) = top(&h.toys);
    let (f, fv) = top(&h.food);
    let _ = write!(
        lines[3],
        "Toy {:?} {:.2}",
        toy_from_id(t as u8),
        tv
    );
    let _ = write!(
        lines[4],
        "Food {:?} {:.2}",
        food_from_id(f as u8),
        fv
    );
    let r = scene_id(ctx.last_main_scene) as usize;
    let sp = h.spots[r.min(h.spots.len() - 1)];
    let _ = write!(
        lines[5],
        "Spot {:.0}~{:.0} c{:.2} r{:.2}",
        sp.x,
        sp.sd(),
        sp.confidence(),
        h.rooms[r.min(h.rooms.len() - 1)]
    );
}

fn moments_page(ctx: &GameContext, lines: &mut [Line; 6]) {
    let mo = &ctx.spirit.moments;
    let today = ctx.day_number;
    let _ = write!(lines[0], "Moments {}/{}", mo.ring.len(), crate::spirit::moments::SLOTS);
    for (line, m) in lines[1..].iter_mut().zip(mo.ring.iter()) {
        let _ = write!(line, "{} -{}d s{}", m.kind.label(), today.saturating_sub(m.day), m.strength);
    }
}

fn mind_page(ctx: &GameContext, lines: &mut [Line; 6]) {
    let m = &ctx.spirit.mind;
    let pat = crate::spirit::mind::pattern(m.goal).1;
    let _ = write!(lines[0], "Goal {} {} best {}b", m.goal, pat, m.best.bits);
    let _ = write!(lines[1], "Nonce {:08x}", m.best.nonce);
    let _ = write!(lines[2], "Tried {}", m.tried);
    let _ = write!(lines[3], "Trophies");
    for r in m.trophies.iter() {
        let _ = write!(lines[3], " {}", r.bits);
    }
    let _ = write!(lines[4], "Solved {} stretch {}", m.solved, m.stretches);
    match (m.current(), m.last) {
        (Some((kind, level, ran)), _) => {
            let _ = write!(lines[5], "Now {} L{} {}", kind.label(), level, if ran { "real" } else { "-" });
        }
        (None, Some((kind, level, solved))) => {
            let _ = write!(lines[5], "Last {} L{} {}", kind.label(), level, if solved { "!" } else { "?" });
        }
        (None, None) => {
            let _ = write!(lines[5], "Now -");
        }
    }
}

/// One cell (`<kept>` or `(young)`): how established it is, how it feels, whether it's firing,
/// and what it's linked to (`*`: lit now, `~`: only echoing).
fn brain_cell_page(ctx: &GameContext, i: usize, lines: &mut [Line; 6]) {
    let b = &ctx.spirit.brain;
    let c = &b.cells[i % CELLS];
    let (open, close) = if i < KEPT { ('<', '>') } else { ('(', ')') };
    let _ = write!(lines[0], "{}{}{} s{:.2} f{:+.2}", open, i, close, c.strength, c.feeling);
    if b.firing[i % CELLS] > 0.2 {
        let _ = write!(lines[0], " !");
    }
    if b.learner == Some(i as u8) {
        let _ = write!(lines[0], " +");
    }
    for (line, (s, w)) in lines[1..].iter_mut().zip(c.links()) {
        let mark = if b.lit[s as usize] > 0.3 {
            '*'
        } else if b.echo[s as usize] > 0.1 {
            '~'
        } else {
            ' '
        };
        let _ = write!(line, "{}{} {:.2}", mark, s.label(), w);
    }
}

// The brain's web: the cells round an oval, the senses along the bottom.
const WEB_X: f32 = 64.0;
const WEB_Y: f32 = 26.0;
/// The bars are centred, two pixels a sense: room for every id a save can
/// hold.
const SENSES_X: i32 = 64 - SENSES as i32;

/// Cells as circles, as big as they're established, solid while firing:
/// the kept ones outside, the young ones, small, inside. `+` marks the one
/// learning. A line joins two kept ones linked to the same sense, solid
/// while either fires. Along the bottom, a bar per sense (in id
/// order): how lit it is going up, how much it echoes going down.
fn draw_web(ctx: &GameContext, r: &mut Renderer) {
    let b = &ctx.spirit.brain;
    let place = |i: usize| {
        let (n, of, rx, ry) = if i < KEPT { (i, KEPT, 48.0, 19.0) } else { (i - KEPT, CELLS - KEPT, 34.0, 11.0) };
        let a = 2.0 * PI * n as f32 / of as f32;
        at((WEB_X + rx * a.sin(), WEB_Y - ry * a.cos()))
    };
    let fires = |i: usize| b.firing[i] > 0.2;
    for i in 0..KEPT {
        for j in i + 1..KEPT {
            let shared = b.cells[i].links().any(|(s, w)| {
                w >= 0.25 && b.cells[j].links().any(|(t, v)| s == t && v >= 0.25)
            });
            if shared && (fires(i) || fires(j)) {
                r.draw_line(place(i), place(j));
            } else if shared {
                dither::pattern_line(r, place(i), place(j), 1, 3);
            }
        }
    }
    for i in 0..CELLS {
        let strength = b.cells[i].strength;
        let radius = match strength {
            s if i < KEPT => 2 + (s * 4.0 + 0.5) as i32,
            // A speck until it stands for something, unless it's firing.
            s if s < SETTLED => fires(i) as i32,
            s if s < 0.5 => 1,
            _ => 2,
        };
        // Clear of the lines, or the small ones are lost among them.
        r.draw_circle_filled_color(place(i), radius + 2, false);
        r.draw_circle_filled_color(place(i), radius, fires(i));
        r.draw_circle_outline(place(i), radius);
        if radius == 0 {
            r.draw_rect(place(i), Size::new(2, 2), true);
        }
        if b.learner == Some(i as u8) {
            r.draw_text_small("+", place(i) + Point::new(radius + 2, -3));
        }
    }
    for i in 0..b.lit.len() {
        let x = SENSES_X + 2 * i as i32;
        let up = (b.lit[i] * 6.0 + 0.5) as u32;
        let down = (b.echo[i] * 5.0 + 0.5) as u32;
        r.draw_pixel(Point::new(x, 57), true);
        if up > 0 {
            r.draw_rect(Point::new(x, 57 - up as i32), Size::new(1, up), true);
        }
        if down > 0 {
            r.draw_rect(Point::new(x, 59), Size::new(1, down), true);
        }
    }
}

/// 2^x without `std`, for one debug readout.
fn libm_exp2(x: f32) -> f32 {
    (2.0f32).powf(x)
}

// Rhythm flower.
const FLOWER_X: f32 = 64.0;
const FLOWER_Y: f32 = 32.0;
/// Petals start this far out and grow to `PETAL_MAX` at the ceiling.
const PETAL_MIN: f32 = 3.0;
const PETAL_MAX: f32 = 25.0;

/// Where a dial reading of `hour` (0..24, midnight at the top, running
/// clockwise) lies `radius` from the middle.
fn dial(hour: f32, radius: f32) -> (f32, f32) {
    let a = 2.0 * PI * hour / 24.0;
    (FLOWER_X + radius * a.sin(), FLOWER_Y - radius * a.cos())
}

fn petal_len(days: f32) -> f32 {
    PETAL_MIN + (PETAL_MAX - PETAL_MIN) * (days / CEILING).clamp(0.0, 1.0)
}

fn at(p: (f32, f32)) -> Point {
    Point::new((p.0 + 0.5) as i32, (p.1 + 0.5) as i32)
}

/// The hours the player usually comes, as a 24-petal flower: a petal's
/// length is the hour's credit (fading 20% a day), solid once the cat
/// expects the player then, shaded while it builds. The dotted ring is
/// where a petal becomes expected; a dot past a petal's tip, credited
/// today; the hand, the hour now.
fn draw_rhythm(ctx: &GameContext, r: &mut Renderer) {
    let rh = &ctx.spirit.visits.rhythm;
    for k in 0..72 {
        if k % 2 == 0 {
            r.draw_pixel(at(dial(k as f32 / 3.0, petal_len(ON))), true);
        }
    }
    for h in 0..24u8 {
        let len = petal_len(rh.bins()[h as usize] as f32 / ONE);
        let hf = h as f32;
        let pts = [
            dial(hf - 0.25, PETAL_MIN),
            dial(hf - 0.48, len * 0.7),
            dial(hf, len),
            dial(hf + 0.48, len * 0.7),
            dial(hf + 0.25, PETAL_MIN),
        ];
        if rh.expects(h) {
            dither::fill_polygon(r, &pts, 16);
        } else if len > PETAL_MIN + 1.0 {
            dither::fill_polygon(r, &pts, 5);
        }
        if rh.credited_mask() & (1 << h) != 0 {
            r.draw_pixel(at(dial(hf, len + 2.0)), true);
        }
    }
    for (h, label) in [(0.0, "0"), (6.0, "6"), (12.0, "12"), (18.0, "18")] {
        let (x, y) = dial(h, 30.0);
        let w = label.len() as i32 * crate::ui::wrap::SMALL_CHAR_W;
        r.draw_text_small(label, Point::new(x as i32 - w / 2 + 1, y as i32 - 3));
    }
    let secs = ctx.spirit.clock.secs() % DAY_SECS;
    let now = secs as f32 / HOUR_SECS as f32;
    r.draw_line(at((FLOWER_X, FLOWER_Y)), at(dial(now, PETAL_MAX + 2.0)));
    r.draw_circle_filled_color(at((FLOWER_X, FLOWER_Y)), 1, true);
    r.draw_text_small("Rhythm", Point::new(0, 0));
    r.draw_text_small(">+1h", Point::new(112, 0));
    r.draw_text_small("<+1d", Point::new(112, 6));
    if ctx.spirit.waiting {
        r.draw_text_small("waiting", Point::new(0, 58));
    }
}

/// Short name of what stirred the pool, to fit beside its bits.
fn source_tag(s: Source) -> &'static str {
    match s {
        Source::None => "-",
        Source::Birth => "birth",
        Source::Boot => "boot",
        Source::Scan => "wifi",
        Source::Survey => "ble",
        Source::Wake => "wake",
        Source::Insight => "idea",
        Source::Spark => "spark",
    }
}

/// The pool after each of the last few stirs, newest at the top: its 64
/// bits in two rows of 32, beside what stirred it. Every stir churns them
/// all.
fn draw_entropy(ctx: &GameContext, r: &mut Renderer) {
    let sp = &ctx.spirit;
    let mut title: Line = String::new();
    let _ = write!(title, "Stirs {}", sp.stirs);
    r.draw_text(title.as_str(), Point::new(1, 0));
    let mut y = 13;
    let mut any = false;
    for (pool, source) in sp.stir_log.newest_first() {
        any = true;
        r.draw_text_small(source_tag(source), Point::new(0, y));
        for (row, word) in [(pool >> 32) as u32, pool as u32].into_iter().enumerate() {
            for i in 0..32 {
                if word >> (31 - i) & 1 != 0 {
                    let p = Point::new(24 + 3 * i, y + 3 * row as i32);
                    dither::fill_rect(r, p, Size::new(2, 2), 16);
                }
            }
        }
        y += 6;
    }
    if !any {
        r.draw_text_small("Nothing stirred yet", Point::new(0, 16));
    }
}

// Mood map: valence across, arousal up.
const MAP_X: f32 = 64.0;
const MAP_HALF_W: f32 = 58.0;
const MAP_TOP: i32 = 8;
const MAP_BOTTOM: i32 = 56;

fn map_point(valence: f32, arousal: f32) -> Point {
    let h = (MAP_BOTTOM - MAP_TOP) as f32;
    at((MAP_X + valence.clamp(-1.0, 1.0) * MAP_HALF_W, MAP_BOTTOM as f32 - arousal.clamp(0.0, 1.0) * h))
}

/// Feelings on the valence-arousal plane, the four ways of feeling in the
/// corners, the one felt now shaded by how strongly. The dot is what it
/// feels right now; the ring its core feeling before surprise, joined to
/// the dot by surprise's push; the mark on the bottom edge its slow mood,
/// with the weather of the mind running off it.
fn draw_mood_map(ctx: &GameContext, r: &mut Renderer) {
    use crate::spirit::mood;
    let m = &ctx.spirit.mood;
    let mid = map_point(0.0, 0.5);
    let (left, right) = (MAP_X as i32 - MAP_HALF_W as i32, MAP_X as i32 + MAP_HALF_W as i32);
    let q = mood::quadrants(ctx);
    let w = (right - left) as u32 / 2;
    let h = (MAP_BOTTOM - MAP_TOP) as u32 / 2;
    let shade = |v: f32| (v * 6.0 + 0.5) as u8;
    dither::fill_rect(r, Point::new(left, MAP_TOP), Size::new(w, h), shade(q.distressed));
    dither::fill_rect(r, Point::new(mid.x, MAP_TOP), Size::new(w, h), shade(q.elated));
    dither::fill_rect(r, Point::new(left, mid.y), Size::new(w, h), shade(q.glum));
    dither::fill_rect(r, Point::new(mid.x, mid.y), Size::new(w, h), shade(q.content));
    dither::pattern_line(r, Point::new(left, mid.y), Point::new(right, mid.y), 1, 2);
    dither::pattern_line(r, Point::new(mid.x, MAP_TOP), Point::new(mid.x, MAP_BOTTOM), 1, 2);
    r.draw_text_small("distressed", Point::new(0, 0));
    r.draw_text_small("elated", Point::new(128 - 6 * 4, 0));
    r.draw_text_small("glum", Point::new(0, 58));
    r.draw_text_small("content", Point::new(128 - 7 * 4, 58));

    let felt = map_point(mood::valence(ctx), mood::arousal(ctx));
    let core = map_point(m.valence, m.arousal);
    dither::pattern_line(r, core, felt, 1, 1);
    r.draw_circle_filled_color(core, 3, false);
    r.draw_circle_outline(core, 3);
    r.draw_circle_filled_color(felt, 2, true);

    let slow = map_point(m.mood, 0.0);
    let drift = map_point(m.mood + m.drift, 0.0);
    r.draw_line(Point::new(slow.x, MAP_BOTTOM), Point::new(drift.x, MAP_BOTTOM));
    for k in 0..3 {
        r.draw_line(Point::new(slow.x - k, MAP_BOTTOM - 2 + k), Point::new(slow.x + k, MAP_BOTTOM - 2 + k));
    }
}

/// Room labels and widths, by room save id.
const ROOMS: [(&str, i32); 8] = [
    ("Ins", crate::scenes::inside_scene::WORLD_WIDTH),
    ("Out", crate::scenes::outside_scene::WORLD_WIDTH),
    ("Bed", crate::scenes::bedroom_scene::WORLD_WIDTH),
    ("Kit", crate::scenes::kitchen_scene::WORLD_WIDTH),
    ("Tre", crate::scenes::treehouse_scene::WORLD_WIDTH),
    ("Gar", crate::scenes::garage_scene::WORLD_WIDTH),
    ("Bth", crate::scenes::bathroom_scene::WORLD_WIDTH),
    ("Stu", crate::scenes::study_scene::WORLD_WIDTH),
];
const STRIP_X: i32 = 18;
const STRIP_H: i32 = 8;
/// Height of a spot fully learned.
const SPOT_PEAK: f32 = 7.0;

/// Each room's favourite resting spot, across the room's width: a bell
/// round where rests go well, as wide as they're spread and as tall as
/// it's learned. `>` marks the room the cat is in.
fn draw_spots(ctx: &GameContext, r: &mut Renderer) {
    let h = &ctx.spirit.habits;
    let here = crate::save_v1::scene_id(ctx.last_main_scene) as usize;
    let span = (128 - STRIP_X) as f32;
    for (i, &(label, width)) in ROOMS.iter().enumerate() {
        let base = 1 + i as i32 * STRIP_H + STRIP_H - 2;
        if i == here {
            r.draw_text_small(">", Point::new(0, base - 5));
        }
        r.draw_text_small(label, Point::new(5, base - 5));
        dither::pattern_line(r, Point::new(STRIP_X, base), Point::new(127, base), 1, 1);
        let Some(spot) = h.spots.get(i) else { continue };
        if spot.weight <= 0.0 {
            continue;
        }
        let sd = spot.sd().max(1.0);
        for px in 0..(128 - STRIP_X) {
            let x = px as f32 / span * width as f32;
            let d = (x - spot.x) / sd;
            let tall = (spot.weight * SPOT_PEAK * (-0.5 * d * d).exp() + 0.5) as i32;
            if tall > 0 {
                r.draw_line(Point::new(STRIP_X + px, base), Point::new(STRIP_X + px, base - tall));
            }
        }
    }
}

impl Scene for DebugSpiritScene {
    fn enter(&mut self, _ctx: &mut GameContext) {}

    fn update(&mut self, ctx: &mut GameContext, buttons: &mut Buttons, _dt: f32) -> Option<SceneId> {
        if buttons.was_just_pressed(Button::B) || buttons.was_just_pressed(Button::Menu2) {
            return Some(ctx.last_main_scene);
        }
        let n = PAGES.len();
        if buttons.was_just_pressed(Button::Down) {
            self.page = (self.page + 1) % n;
        }
        if buttons.was_just_pressed(Button::Up) {
            self.page = (self.page + n - 1) % n;
        }
        let page = PAGES[self.page % n];
        if matches!(page, Page::Clock | Page::Rhythm) {
            if buttons.was_just_pressed(Button::Right) {
                crate::spirit::advance(ctx, HOUR_SECS as f32);
            }
            if buttons.was_just_pressed(Button::Left) {
                crate::spirit::advance(ctx, DAY_SECS as f32);
            }
        }
        if page == Page::BrainCell {
            if buttons.was_just_pressed(Button::Right) {
                self.cell = (self.cell + 1) % CELLS;
            }
            if buttons.was_just_pressed(Button::Left) {
                self.cell = (self.cell + CELLS - 1) % CELLS;
            }
        }
        None
    }

    fn draw(&self, ctx: &GameContext, renderer: &mut Renderer, _dt_ms: u64) {
        let mut lines: [Line; 6] = Default::default();
        match PAGES[self.page % PAGES.len()] {
            Page::Clock => clock_page(ctx, &mut lines),
            Page::Entropy => return draw_entropy(ctx, renderer),
            Page::Visits => visits_page(ctx, &mut lines),
            Page::Rhythm => return draw_rhythm(ctx, renderer),
            Page::Feelings => feelings_page(ctx, &mut lines),
            Page::Mood => mood_page(ctx, &mut lines),
            Page::MoodMap => return draw_mood_map(ctx, renderer),
            Page::Curiosity => curiosity_page(ctx, &mut lines),
            Page::Habits => habits_page(ctx, &mut lines),
            Page::Spots => return draw_spots(ctx, renderer),
            Page::Moments => moments_page(ctx, &mut lines),
            Page::Mind => mind_page(ctx, &mut lines),
            Page::BrainWeb => return draw_web(ctx, renderer),
            Page::BrainCell => brain_cell_page(ctx, self.cell, &mut lines),
        }
        for (row, line) in lines.iter().enumerate() {
            renderer.draw_text(line.as_str(), Point::new(1, row as i32 * ROW_HEIGHT));
        }
    }
}
