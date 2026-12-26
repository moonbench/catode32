//! The vet's genome lab: the pet's 64-bit genome as 32 base pairs on a
//! turning double helix, and how what it was born with compares to who
//! it has become.
//!
//! Faces (Menu 2 flips them; B goes back to the vet):
//!   helix  the sequence across the top, the helix turning below it (one
//!          twist per ten bases, as in real DNA), and one gene at a time
//!          (the d-pad picks it: gender, star sign, favourites) lit up on
//!          its stretch of bases ([`Gene::bases`]). What it came out as is
//!          the cat's own, as saved at adoption. Personality draws on the
//!          whole genome, so it has no stretch to light; it shows only as
//!          the radar's shape.
//!   radar  the five personality traits as a pentagon: a dotted outline
//!          where the genome started them, a shaded one where they are
//!          now.

use core::f32::consts::PI;
use core::fmt::Write as _;

use embedded_graphics::prelude::Point;
use heapless::String;

#[cfg(not(feature = "desktop"))]
use micromath::F32Ext;

use crate::{
    context::GameContext,
    i18n::substitute,
    input::{Button, Buttons},
    pet_seed::{derive_favorites, derive_trait_offsets, Gene, PetGender, BASES},
    render::Renderer,
    scene::{Scene, SceneId},
    scenes::pet_info_scene::{location_label, weather_label},
    t,
    ui::{dither, wrap::SMALL_CHAR_W},
};

/// Screen x step between bases: the whole genome fits across.
const BASE_W: i32 = 4;
/// Helix centre line and half-height.
const MID_Y: i32 = 28;
const AMP: f32 = 13.0;
/// Radians of twist per screen pixel: a full turn every ten bases.
const TWIST: f32 = 2.0 * PI / (10.0 * BASE_W as f32);
/// Radians a second the helix turns.
const SPIN: f32 = 1.2;
const GENE_Y: i32 = 45;
const COUNT_Y: i32 = 57;
const CHAR_W: i32 = 6;

// Radar.
const RADAR_X: f32 = 72.0;
const RADAR_Y: f32 = 36.0;
const RADAR_R: f32 = 26.0;
/// Share of the radius a trait of 0 still reaches, so ordinary values
/// (most live between 30 and 80) fill the shape.
const RADAR_HUB: f32 = 0.15;
/// Shade of the "now" area.
const NOW_SHADE: u8 = 6;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Face {
    Helix,
    Radar,
}

pub struct GenomeScene {
    face: Face,
    /// Index into `Gene::ALL` of the gene lit up.
    gene: usize,
    /// The helix's turn, radians.
    phase: f32,
}

impl GenomeScene {
    pub fn new() -> Self {
        Self { face: Face::Helix, gene: 0, phase: 0.0 }
    }
}

/// Base `i` of the genome, read from the top bit down: 0..4, A C G T.
fn base(seed: u64, i: usize) -> u8 {
    ((seed >> (62 - 2 * i)) & 3) as u8
}

const LETTERS: [&str; 4] = ["A", "C", "G", "T"];

/// The bits of base `i`, as a mask.
fn base_bits(i: usize) -> u64 {
    3u64 << (62 - 2 * i)
}

/// Its pair on the other strand: A-T, C-G.
fn complement(b: u8) -> u8 {
    3 - b
}

/// Each letter draws its half of a rung in its own pattern (on, off).
fn rung_pattern(b: u8) -> (u8, u8) {
    match b {
        0 => (1, 0), // A solid
        1 => (2, 1), // C dashed
        2 => (1, 2), // G sparse
        _ => (1, 1), // T dotted
    }
}

fn gene_label(g: Gene) -> &'static str {
    match g {
        Gene::Gender => t!("Gender"),
        Gene::StarSign => t!("Star sign"),
        Gene::Weather => t!("Weather"),
        Gene::Meal => t!("Meal"),
        Gene::Snack => t!("Snack"),
        Gene::Toy => t!("Toy"),
        Gene::Room => t!("Room"),
    }
}

/// What `g` came out as for this cat, written into `out`: what was saved
/// at adoption (a cat adopted under an older reading of the genome keeps
/// its own), or the genome's reading if nothing was.
fn gene_value(ctx: &GameContext, g: Gene, out: &mut String<32>) {
    let f = derive_favorites(ctx.pet_seed);
    let s = match g {
        // Written lower case for use mid-sentence; capitalised here.
        Gene::Gender | Gene::Weather => {
            let word = if g == Gene::Gender {
                PetGender::pronouns(Some(ctx.pet_gender.unwrap_or(f.pet_gender))).noun
            } else {
                weather_label(Some(ctx.fav_weather.unwrap_or(f.fav_weather)))
            };
            let mut chars = word.chars();
            if let Some(c) = chars.next() {
                for u in c.to_uppercase() {
                    let _ = out.push(u);
                }
                let _ = out.push_str(chars.as_str());
            }
            return;
        }
        Gene::StarSign => ctx.star_sign.unwrap_or(f.star_sign).label(),
        Gene::Meal => ctx.fav_meal.unwrap_or(f.fav_meal).label(),
        Gene::Snack => ctx.fav_snack.unwrap_or(f.fav_snack).label(),
        Gene::Toy => ctx.fav_toy.unwrap_or(f.fav_toy).label(),
        Gene::Room => location_label(Some(ctx.fav_location.unwrap_or(f.fav_location))),
    };
    let _ = out.push_str(s);
}

/// The five traits as (genome start, now), 0..100, in radar order.
fn traits(ctx: &GameContext) -> [(f32, f32); 5] {
    let t = derive_trait_offsets(ctx.pet_seed);
    [
        (50.0 + t[0] as f32, ctx.courage),
        (50.0 + t[1] as f32, ctx.loyalty),
        (50.0 - t[2] as f32, ctx.manners),
        (50.0 + t[3] as f32, ctx.curiosity),
        (50.0 + t[4] as f32, ctx.sociability),
    ]
}

/// Trait `i`'s name, in radar order.
fn trait_label(i: usize) -> &'static str {
    match i {
        0 => t!("Courage"),
        1 => t!("Loyalty"),
        2 => t!("Manners"),
        3 => t!("Curiosity"),
        _ => t!("Sociability"),
    }
}

/// Corner `i` of the radar at `value` (0..100) out from the middle.
fn radar_point(i: usize, value: f32) -> (f32, f32) {
    let a = -PI / 2.0 + i as f32 * 2.0 * PI / 5.0;
    let r = RADAR_R * (RADAR_HUB + (1.0 - RADAR_HUB) * value.clamp(0.0, 100.0) / 100.0);
    (RADAR_X + r * a.cos(), RADAR_Y + r * a.sin())
}

fn pt((x, y): (f32, f32)) -> Point {
    Point::new((x + 0.5) as i32, (y + 0.5) as i32)
}

impl GenomeScene {
    fn draw_helix(&self, ctx: &GameContext, r: &mut Renderer) {
        let seed = ctx.pet_seed;
        let mask = Gene::ALL[self.gene].mask();

        // The sequence, lit where it decides the gene.
        for i in 0..BASES {
            let x = i as i32 * BASE_W;
            let letter = LETTERS[base(seed, i) as usize];
            if mask & base_bits(i) != 0 {
                r.draw_rect(Point::new(x, 0), embedded_graphics::prelude::Size::new(BASE_W as u32, 7), true);
                r.draw_text_small_inverted(letter, Point::new(x, 0));
            } else {
                r.draw_text_small(letter, Point::new(x, 0));
            }
        }

        // The two strands: solid in front, dotted behind.
        let strand = |x: i32, sign: f32| -> (i32, bool) {
            let a = self.phase + x as f32 * TWIST;
            let y = MID_Y as f32 - sign * AMP * a.sin();
            ((y + 0.5) as i32, sign * a.cos() > 0.0)
        };
        for sign in [1.0f32, -1.0] {
            let mut prev = strand(0, sign).0;
            for x in 0..128 {
                let (y, front) = strand(x, sign);
                if front {
                    r.draw_line(Point::new(x - 1, prev), Point::new(x, y));
                } else if x % 2 == 0 {
                    r.draw_pixel(Point::new(x, y), true);
                }
                prev = y;
            }
        }

        // Rungs: each base's half in its own pattern, bold where lit.
        for i in 0..BASES {
            let x = i as i32 * BASE_W + 1;
            let (y1, _) = strand(x, 1.0);
            let (y2, _) = strand(x, -1.0);
            if (y1 - y2).abs() < 3 {
                continue;
            }
            let ym = (y1 + y2) / 2;
            let step = if y2 > y1 { 1 } else { -1 };
            let b = base(seed, i);
            let lit = mask & base_bits(i) != 0;
            for (from, to, letter) in [(y1 + step, ym, b), (y2 - step, ym, complement(b))] {
                let (on, off) = if lit { (1, 0) } else { rung_pattern(letter) };
                dither::pattern_line(r, Point::new(x, from), Point::new(x, to), on, off);
                if lit {
                    dither::pattern_line(r, Point::new(x + 1, from), Point::new(x + 1, to), 1, 0);
                }
            }
        }

        // The gene, what it came out as, and how many bases decide it.
        let g = Gene::ALL[self.gene];
        let mut value: String<32> = String::new();
        gene_value(ctx, g, &mut value);
        let mut line: String<48> = String::new();
        let _ = write!(line, "{}: {}", gene_label(g), value);
        let w = line.chars().count() as i32;
        if w * CHAR_W <= 116 {
            r.draw_text(line.as_str(), Point::new(64 - w * CHAR_W / 2, GENE_Y));
        } else {
            r.draw_text_small(line.as_str(), Point::new(64 - w * SMALL_CHAR_W / 2, GENE_Y + 2));
        }
        r.draw_text_small("<", Point::new(0, GENE_Y + 2));
        r.draw_text_small(">", Point::new(124, GENE_Y + 2));

        let bases = (0..BASES).filter(|&i| mask & base_bits(i) != 0).count();
        let mut n: String<4> = String::new();
        let _ = write!(n, "{}", bases);
        let mut count: String<32> = String::new();
        substitute(&mut count, t!("{n} of 32 bases"), &[("n", n.as_str())]);
        let w = count.chars().count() as i32 * SMALL_CHAR_W;
        r.draw_text_small(count.as_str(), Point::new(64 - w / 2, COUNT_Y));
    }

    fn draw_radar(&self, ctx: &GameContext, r: &mut Renderer) {
        let tr = traits(ctx);

        // Frame: dotted rim and spokes.
        for i in 0..5 {
            let (a, b) = (radar_point(i, 100.0), radar_point((i + 1) % 5, 100.0));
            dither::pattern_line(r, pt(a), pt(b), 1, 2);
            dither::pattern_line(r, pt((RADAR_X, RADAR_Y)), pt(a), 1, 3);
        }

        // Now: shaded, with a solid edge.
        let now: [(f32, f32); 5] = core::array::from_fn(|i| radar_point(i, tr[i].1));
        dither::fill_polygon(r, &now, NOW_SHADE);
        for i in 0..5 {
            r.draw_line(pt(now[i]), pt(now[(i + 1) % 5]));
        }
        // Born: dotted, with a dot at each corner ringed in black so it
        // shows on the shading too.
        let born: [(f32, f32); 5] = core::array::from_fn(|i| radar_point(i, tr[i].0));
        for i in 0..5 {
            dither::pattern_line(r, pt(born[i]), pt(born[(i + 1) % 5]), 1, 1);
        }
        for p in born.iter().map(|&b| pt(b)) {
            r.draw_circle_filled_color(p, 2, false);
            r.draw_rect(Point::new(p.x - 1, p.y - 1), embedded_graphics::prelude::Size::new(3, 3), true);
        }

        // Trait names round the rim.
        for i in 0..5 {
            let label = trait_label(i);
            let w = label.chars().count() as i32 * SMALL_CHAR_W;
            let (vx, vy) = radar_point(i, 100.0);
            let (vx, vy) = ((vx + 0.5) as i32, (vy + 0.5) as i32);
            let at = match i {
                0 => Point::new(vx - w / 2, vy - 8),
                1 => Point::new(vx + 3, vy - 3),
                2 => Point::new(vx + 3, vy - 3),
                3 => Point::new(vx - w - 3, vy - 3),
                _ => Point::new(vx - w - 3, vy - 3),
            };
            r.draw_text_small(label, at);
        }

        // Legend.
        dither::pattern_line(r, Point::new(0, 2), Point::new(8, 2), 1, 1);
        r.draw_text_small(t!("born"), Point::new(11, 0));
        dither::fill_rect(r, Point::new(0, 7), embedded_graphics::prelude::Size::new(9, 4), NOW_SHADE);
        r.draw_line(Point::new(0, 7), Point::new(8, 7));
        r.draw_text_small(t!("now"), Point::new(11, 7));
    }
}

impl Scene for GenomeScene {
    fn enter(&mut self, _ctx: &mut GameContext) {
        self.face = Face::Helix;
        self.gene = 0;
    }

    fn update(&mut self, _ctx: &mut GameContext, buttons: &mut Buttons, dt: f32) -> Option<SceneId> {
        self.phase = (self.phase + dt * SPIN) % (2.0 * PI);
        if buttons.was_just_pressed(Button::B) || buttons.was_just_pressed(Button::A) {
            return Some(SceneId::Vet);
        }
        if buttons.was_just_pressed(Button::Menu2) {
            self.face = match self.face {
                Face::Helix => Face::Radar,
                Face::Radar => Face::Helix,
            };
        }
        let n = Gene::ALL.len();
        if buttons.was_just_pressed(Button::Right) || buttons.was_just_pressed(Button::Down) {
            self.gene = (self.gene + 1) % n;
        }
        if buttons.was_just_pressed(Button::Left) || buttons.was_just_pressed(Button::Up) {
            self.gene = (self.gene + n - 1) % n;
        }
        None
    }

    fn draw(&self, ctx: &GameContext, renderer: &mut Renderer, _dt_ms: u64) {
        match self.face {
            Face::Helix => self.draw_helix(ctx, renderer),
            Face::Radar => self.draw_radar(ctx, renderer),
        }
    }
}
