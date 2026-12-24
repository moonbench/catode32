//! Debug page for the cat's inner life (`spirit`): the hidden values the
//! game never shows. Up/Down flip pages. On the clock page Right moves the
//! real-time clock on an hour and Left a day, for testing what the cat
//! learns about the hours of the day.

use core::fmt::Write as _;

use embedded_graphics::prelude::Point;
use heapless::String;

use crate::{
    context::GameContext,
    input::{Button, Buttons},
    render::Renderer,
    scene::{Scene, SceneId},
    spirit::clock::{DAY_SECS, HOUR_SECS},
    spirit::rhythm::ONE,
};

/// FONT_6X10 line height.
const ROW_HEIGHT: i32 = 10;
const PAGES: usize = 8;

type Line = String<24>;

pub struct DebugSpiritScene {
    page: usize,
}

impl DebugSpiritScene {
    pub fn new() -> Self {
        Self { page: 0 }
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

/// 2^x without `std`, for one debug readout.
fn libm_exp2(x: f32) -> f32 {
    #[cfg(not(feature = "desktop"))]
    use micromath::F32Ext;
    (2.0f32).powf(x)
}

impl Scene for DebugSpiritScene {
    fn enter(&mut self, _ctx: &mut GameContext) {}

    fn update(&mut self, ctx: &mut GameContext, buttons: &mut Buttons, _dt: f32) -> Option<SceneId> {
        if buttons.was_just_pressed(Button::B) || buttons.was_just_pressed(Button::Menu2) {
            return Some(ctx.last_main_scene);
        }
        if buttons.was_just_pressed(Button::Down) {
            self.page = (self.page + 1) % PAGES;
        }
        if buttons.was_just_pressed(Button::Up) {
            self.page = (self.page + PAGES - 1) % PAGES;
        }
        if self.page == 0 && buttons.was_just_pressed(Button::Right) {
            crate::spirit::advance(ctx, HOUR_SECS as f32);
        }
        if self.page == 0 && buttons.was_just_pressed(Button::Left) {
            crate::spirit::advance(ctx, DAY_SECS as f32);
        }
        None
    }

    fn draw(&self, ctx: &GameContext, renderer: &mut Renderer, _dt_ms: u64) {
        let mut lines: [Line; 6] = Default::default();
        match self.page {
            0 => clock_page(ctx, &mut lines),
            1 => visits_page(ctx, &mut lines),
            2 => feelings_page(ctx, &mut lines),
            3 => mood_page(ctx, &mut lines),
            4 => curiosity_page(ctx, &mut lines),
            5 => habits_page(ctx, &mut lines),
            6 => moments_page(ctx, &mut lines),
            _ => mind_page(ctx, &mut lines),
        }
        for (row, line) in lines.iter().enumerate() {
            renderer.draw_text(line.as_str(), Point::new(1, row as i32 * ROW_HEIGHT));
        }
    }
}
