//! Fireworks over the sky on New Year's night and on midsummer nights (see
//! [`crate::holidays`]). Drawn with the sky, so they show outside, from the
//! treehouse, and through the living-room window.
//!
//! A shell climbs from the horizon on a short flickering trail, straight up
//! or leaning a little to one side, then bursts at the top. Bursts come in
//! a few kinds ([`Style`]): neat rings, full chrysanthemums, slow drooping
//! willows, spiky starbursts of rays, and crossettes, whose rays pop into
//! little bursts of their own at their tips.

use embedded_graphics::prelude::Point;
use heapless::Vec;
#[cfg(not(feature = "desktop"))]
use micromath::F32Ext;

use crate::{rand::xorshift32, render::Renderer};

/// Most shells climbing (or just bursting, for their flash) at once.
const MAX_SHELLS: usize = 3;
/// Most sparks in the sky at once, from every burst.
const MAX_SPARKS: usize = 80;

/// Where shells start: just under the horizon.
const LAUNCH_Y: f32 = 58.0;
/// The highest and lowest a shell bursts.
const APEX_Y_MIN: u32 = 6;
const APEX_Y_MAX: u32 = 26;
/// Sparks that sink this low have gone behind the horizon.
const HORIZON_Y: f32 = 50.0;
/// Climbing speed, pixels per second.
const RISE_SPEED: f32 = 42.0;
/// Percent of shells that climb at a lean, and how far they lean: sideways
/// pixels per second.
const LEAN_CHANCE: u32 = 50;
const LEAN_MIN: f32 = 3.0;
const LEAN_MAX: f32 = 11.0;
/// How much of a leaning shell's sideways speed its sparks carry on with.
const LEAN_CARRY: f32 = 0.5;
/// Seconds between one shell and the next (a double now and then).
const GAP_MIN_MS: u32 = 500;
const GAP_MAX_MS: u32 = 2200;
/// The flash where a shell bursts, in seconds.
const FLASH_SECS: f32 = 0.08;
/// Sparks lose this share of their speed per second.
const DRAG: f32 = 1.4;
/// Sparks blink for the last this-many seconds of their life.
const FADE_SECS: f32 = 0.35;
/// A streaking spark's tail is this many seconds of its travel long, up to
/// `STREAK_MAX_PX`.
const STREAK_SECS: f32 = 0.09;
const STREAK_MAX_PX: f32 = 5.0;

/// Most starburst rays out at once: one starburst's worth (the next waits).
const MAX_RAYS: usize = STARBURST_RAYS;
/// A starburst's rays, the reach of its long and short ones, and how they
/// play out: each grows out from the middle (slowing as it goes), then,
/// a moment after it starts, is eaten away from the middle out to its tip.
const STARBURST_RAYS: usize = 16;
const RAY_LONG: f32 = 21.0;
const RAY_SHORT: f32 = 12.0;
const RAY_GROW_SECS: f32 = 0.5;
const RAY_FADE_AFTER_SECS: f32 = 0.3;
const RAY_FADE_SECS: f32 = 0.5;

/// A crossette's rays, and the little sparks each pops into at its tip.
const CROSSETTE_RAYS: usize = 8;
const POP_SPARKS: usize = 5;

/// The 16 directions of a burst (unit vectors), so bursts need no trig.
const DIRS: [(f32, f32); 16] = [
    (1.0, 0.0), (0.924, 0.383), (0.707, 0.707), (0.383, 0.924),
    (0.0, 1.0), (-0.383, 0.924), (-0.707, 0.707), (-0.924, 0.383),
    (-1.0, 0.0), (-0.924, -0.383), (-0.707, -0.707), (-0.383, -0.924),
    (0.0, -1.0), (0.383, -0.924), (0.707, -0.707), (0.924, -0.383),
];

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Style {
    /// Every spark at the same speed: a circle that grows.
    Ring,
    /// A ring with a smaller one inside it.
    DoubleRing,
    /// Sparks at mixed speeds: a filled ball.
    Chrysanthemum,
    /// Slow sparks that hang and droop a long while.
    Willow,
    /// Rays long and short by turns that shoot out and fade from the
    /// middle: a spiky star.
    Starburst,
    /// Streaking rays that each pop into a little burst at the tip.
    Crossette,
}

impl Style {
    /// The most sparks its burst can need, sub-bursts and all. A shell only
    /// goes up when there's room for its burst and those already climbing.
    fn sparks(self) -> usize {
        match self {
            Style::DoubleRing => 24,
            Style::Crossette => CROSSETTE_RAYS * (1 + POP_SPARKS),
            _ => 16,
        }
    }

    /// Starburst rays its burst needs.
    fn rays(self) -> usize {
        match self {
            Style::Starburst => STARBURST_RAYS,
            _ => 0,
        }
    }

    /// Out of 10: how often each kind goes up.
    fn pick(roll: u32) -> Style {
        match roll % 10 {
            0 | 1 => Style::Ring,
            2 => Style::DoubleRing,
            3 | 4 => Style::Chrysanthemum,
            5 => Style::Willow,
            6 | 7 => Style::Starburst,
            _ => Style::Crossette,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Kind {
    /// A single pixel.
    Dot,
    /// A pixel with a tail along its path that pops into a little burst when it runs out.
    Pops,
}

#[derive(Clone, Copy)]
struct Spark {
    x: f32,
    y: f32,
    vx: f32,
    vy: f32,
    life: f32,
    /// Downward pull, px/s² (whole numbers keep sparks small).
    gravity: u8,
    kind: Kind,
}

/// One ray of a starburst. Its pixels sit on a fixed line out from where
/// the shell burst (a "rail", like a shooting star's), so as it grows and
/// fades only its ends change and nothing jitters.
/// Kept small: a starburst's rays live in the scene's memory.
#[derive(Clone, Copy)]
struct Ray {
    /// Where the shell burst (sky x, screen y), rounded to a pixel.
    ox: i16,
    oy: i16,
    /// Its direction, an index into `DIRS`.
    dir: u8,
    /// One of the long rays (else short).
    long: bool,
    /// Seconds since the burst.
    age: f32,
    /// Sideways drift it carries from a leaning shell, px/s.
    drift: f32,
}

/// Ease out: fast at first, slowing to a stop at 1.
fn ease_out(u: f32) -> f32 {
    let u = u.clamp(0.0, 1.0);
    1.0 - (1.0 - u) * (1.0 - u)
}

fn round(v: f32) -> i32 {
    if v >= 0.0 { (v + 0.5) as i32 } else { (v - 0.5) as i32 }
}

impl Ray {
    fn reach(&self) -> f32 {
        if self.long { RAY_LONG } else { RAY_SHORT }
    }

    fn dir(&self) -> (f32, f32) {
        DIRS[self.dir as usize % DIRS.len()]
    }

    /// How far out its tip and the end nearest the middle have got.
    fn span(&self) -> (f32, f32) {
        let head = self.reach() * ease_out(self.age / RAY_GROW_SECS);
        let tail = self.reach() * ease_out((self.age - RAY_FADE_AFTER_SECS) / RAY_FADE_SECS);
        (tail, head)
    }

    fn done(&self) -> bool {
        self.age >= RAY_FADE_AFTER_SECS + RAY_FADE_SECS
    }

    /// Screen pixel `k` steps out along it, with the sky at `sky_offset`.
    fn pixel(&self, k: i32, sky_offset: i32) -> Point {
        let shift = round(self.drift * self.age);
        let (dx, dy) = self.dir();
        Point::new(
            self.ox as i32 + round(dx * k as f32) + shift - sky_offset,
            self.oy as i32 + round(dy * k as f32),
        )
    }
}

struct Shell {
    /// Sky x (scrolls with the sky's far layer) and screen y.
    x: f32,
    y: f32,
    /// Sideways speed while climbing.
    vx: f32,
    apex_y: f32,
    style: Style,
    /// Seconds since it burst, once it has (it stays for its flash).
    burst_t: Option<f32>,
}

pub struct Fireworks {
    shells: Vec<Shell, MAX_SHELLS>,
    sparks: Vec<Spark, MAX_SPARKS>,
    rays: Vec<Ray, MAX_RAYS>,
    /// Seconds until the next shell goes up.
    next_in: f32,
    /// Seconds of drawing, for blinking.
    t: f32,
}

fn rand_f(rng: &mut u32, lo: f32, hi: f32) -> f32 {
    lo + (xorshift32(rng) % 1001) as f32 / 1000.0 * (hi - lo)
}

impl Fireworks {
    pub fn new() -> Self {
        Self { shells: Vec::new(), sparks: Vec::new(), rays: Vec::new(), next_in: 0.3, t: 0.0 }
    }

    /// Anything still in the air.
    pub fn active(&self) -> bool {
        !self.shells.is_empty() || !self.sparks.is_empty() || !self.rays.is_empty()
    }

    /// Advance the show. While `on`, new shells go up over the part of the
    /// sky at `sky_offset` (the sky's far-layer scroll); either way the
    /// ones already up finish.
    pub fn update(&mut self, dt: f32, on: bool, sky_offset: i32, rng: &mut u32) {
        self.t += dt;
        if on {
            self.next_in -= dt;
            if self.next_in <= 0.0 && !self.shells.is_full() {
                let style = Style::pick(xorshift32(rng));
                // Wait for room in the sky for its whole burst.
                let climbing = || self.shells.iter().filter(|s| s.burst_t.is_none());
                let promised: usize = climbing().map(|s| s.style.sparks()).sum();
                let promised_rays: usize = climbing().map(|s| s.style.rays()).sum();
                if MAX_SPARKS - self.sparks.len() >= promised + style.sparks()
                    && MAX_RAYS - self.rays.len() >= promised_rays + style.rays()
                {
                    self.launch(style, sky_offset, rng);
                    let gap = GAP_MIN_MS + xorshift32(rng) % (GAP_MAX_MS - GAP_MIN_MS + 1);
                    self.next_in = gap as f32 / 1000.0;
                }
            }
        }

        for i in 0..self.shells.len() {
            let shell = &mut self.shells[i];
            match shell.burst_t.as_mut() {
                None => {
                    shell.y -= RISE_SPEED * dt;
                    shell.x += shell.vx * dt;
                    if shell.y <= shell.apex_y {
                        shell.burst_t = Some(0.0);
                        let (x, y, vx, style) = (shell.x, shell.y, shell.vx, shell.style);
                        self.burst(x, y, vx * LEAN_CARRY, style, rng);
                    }
                }
                Some(t) => *t += dt,
            }
        }
        self.shells.retain(|s| s.burst_t.map_or(true, |t| t < FLASH_SECS));

        // Starburst rays: once faded out to the tip, each leaves a speck of
        // glitter there that drifts down and blinks out.
        for r in self.rays.iter_mut() {
            r.age += dt;
        }
        let mut i = 0;
        while i < self.rays.len() {
            let r = self.rays[i];
            if !r.done() {
                i += 1;
                continue;
            }
            self.rays.swap_remove(i);
            let tip = r.pixel(round(r.reach()), 0);
            let (dx, dy) = r.dir();
            let life = rand_f(rng, 0.3, 0.55);
            self.add(Spark {
                x: tip.x as f32,
                y: tip.y as f32,
                vx: dx * 2.0 + r.drift,
                vy: dy * 2.0 + 1.0,
                life,
                gravity: 8,
                kind: Kind::Dot,
            });
        }

        // Crossette rays that run out pop; the rest just go.
        let slow = (1.0 - DRAG * dt).max(0.0);
        let mut pops: Vec<(f32, f32, f32), CROSSETTE_RAYS> = Vec::new();
        for s in self.sparks.iter_mut() {
            s.vx *= slow;
            s.vy = s.vy * slow + s.gravity as f32 * dt;
            s.x += s.vx * dt;
            s.y += s.vy * dt;
            s.life -= dt;
            if s.life <= 0.0 && s.kind == Kind::Pops {
                let _ = pops.push((s.x, s.y, s.vx));
            }
        }
        self.sparks.retain(|s| s.life > 0.0 && s.y < HORIZON_Y);
        for (x, y, vx) in pops {
            // A tiny burst, turned at random, carrying on a little the way
            // the ray was going.
            let turn = xorshift32(rng) as usize;
            for k in 0..POP_SPARKS {
                let (dx, dy) = DIRS[(turn + k * DIRS.len() / POP_SPARKS) % DIRS.len()];
                let speed = rand_f(rng, 10.0, 14.0);
                self.add(Spark {
                    x,
                    y,
                    vx: dx * speed + vx * 0.3,
                    vy: dy * speed,
                    life: rand_f(rng, 0.45, 0.65),
                    gravity: 10,
                    kind: Kind::Dot,
                });
            }
        }
    }

    fn add(&mut self, spark: Spark) {
        let _ = self.sparks.push(spark);
    }

    fn launch(&mut self, style: Style, sky_offset: i32, rng: &mut u32) {
        let x = (sky_offset + 14) as f32 + (xorshift32(rng) % 100) as f32;
        let apex_y = (APEX_Y_MIN + xorshift32(rng) % (APEX_Y_MAX - APEX_Y_MIN + 1)) as f32;
        let vx = if xorshift32(rng) % 100 < LEAN_CHANCE {
            let lean = rand_f(rng, LEAN_MIN, LEAN_MAX);
            if xorshift32(rng) % 2 == 0 { lean } else { -lean }
        } else {
            0.0
        };
        let _ = self.shells.push(Shell { x, y: LAUNCH_Y, vx, apex_y, style, burst_t: None });
    }

    /// Burst a `style` shell at (`x`, `y`), its sparks carrying `vx`
    /// sideways.
    fn burst(&mut self, x: f32, y: f32, vx: f32, style: Style, rng: &mut u32) {
        // Each burst turned a little, so they don't all line up.
        let turn = (xorshift32(rng) % DIRS.len() as u32) as usize;
        let ray = |this: &mut Self, dir: usize, speed: f32, life: f32, gravity: u8, kind: Kind| {
            let (dx, dy) = DIRS[(dir + turn) % DIRS.len()];
            this.add(Spark { x, y, vx: dx * speed + vx, vy: dy * speed, life, gravity, kind });
        };
        match style {
            Style::Ring => {
                for d in 0..16 {
                    ray(self, d, 17.0, rand_f(rng, 1.0, 1.2), 10, Kind::Dot);
                }
            }
            Style::DoubleRing => {
                for d in 0..16 {
                    ray(self, d, 19.0, rand_f(rng, 1.0, 1.2), 10, Kind::Dot);
                }
                for d in (0..16).step_by(2) {
                    ray(self, d + 1, 9.0, rand_f(rng, 0.9, 1.1), 10, Kind::Dot);
                }
            }
            Style::Chrysanthemum => {
                for d in 0..16 {
                    let speed = rand_f(rng, 6.0, 20.0);
                    ray(self, d, speed, rand_f(rng, 0.8, 1.4), 12, Kind::Dot);
                }
            }
            Style::Willow => {
                for d in 0..16 {
                    let speed = rand_f(rng, 8.0, 12.0);
                    ray(self, d, speed, rand_f(rng, 1.6, 2.2), 18, Kind::Dot);
                }
            }
            Style::Starburst => {
                for d in 0..STARBURST_RAYS {
                    let _ = self.rays.push(Ray {
                        ox: round(x) as i16,
                        oy: round(y) as i16,
                        dir: ((d * DIRS.len() / STARBURST_RAYS + turn) % DIRS.len()) as u8,
                        long: d % 2 == 0,
                        age: 0.0,
                        drift: vx,
                    });
                }
            }
            Style::Crossette => {
                for d in (0..16).step_by(16 / CROSSETTE_RAYS) {
                    ray(self, d, 30.0, rand_f(rng, 0.45, 0.55), 4, Kind::Pops);
                }
            }
        }
    }

    /// Draw the shells, with the sky scrolled by `sky_offset`.
    pub fn draw(&self, renderer: &mut Renderer, sky_offset: i32) {
        let blink = (self.t * 12.5) as u32 % 2 == 0;
        for shell in self.shells.iter() {
            let sx = shell.x as i32 - sky_offset;
            let y = shell.y as i32;
            match shell.burst_t {
                None => {
                    // The climbing spark, with a flickering trail back
                    // along its path.
                    let back = if blink { 2.0 } else { 3.0 };
                    let tx = shell.x - shell.vx / RISE_SPEED * back;
                    renderer.draw_pixel(Point::new(sx, y), true);
                    renderer.draw_pixel(Point::new(tx as i32 - sky_offset, y + back as i32), true);
                }
                Some(_) => {
                    for (dx, dy) in [(0, 0), (1, 0), (-1, 0), (0, 1), (0, -1)] {
                        renderer.draw_pixel(Point::new(sx + dx, y + dy), true);
                    }
                }
            }
        }
        for r in self.rays.iter() {
            let (tail, head) = r.span();
            // The middle pixel is the burst's flash; rays start just out.
            let from = (tail.ceil() as i32).max(1);
            for k in from..=head as i32 {
                let p = r.pixel(k, sky_offset);
                // Behind the horizon, like the sparks.
                if p.y < HORIZON_Y as i32 {
                    renderer.draw_pixel(p, true);
                }
            }
        }
        for (i, s) in self.sparks.iter().enumerate() {
            // Dying sparks blink, each on its own beat (rays about to pop
            // don't: they end in their burst).
            if s.kind != Kind::Pops && s.life < FADE_SECS && (blink ^ (i % 2 == 0)) {
                continue;
            }
            let head = Point::new(s.x as i32 - sky_offset, s.y as i32);
            if s.kind == Kind::Dot {
                renderer.draw_pixel(head, true);
                continue;
            }
            // A streak: a tail back along its path, shrinking as it slows.
            let speed = (s.vx * s.vx + s.vy * s.vy).sqrt().max(0.001);
            let len = (speed * STREAK_SECS).min(STREAK_MAX_PX);
            let tail = Point::new(
                (s.x - s.vx / speed * len) as i32 - sky_offset,
                (s.y - s.vy / speed * len) as i32,
            );
            renderer.draw_line(tail, head);
        }
    }
}

impl Default for Fireworks {
    fn default() -> Self {
        Self::new()
    }
}
