//! The crystal ball on the bedroom dresser: a look into the cat's inner
//! life, in pictures only (nothing about the cat as words or numbers).
//!
//! - **Behind it,** the night: the cat's own stars as they are out of the
//!   bedroom window (twinkling as they do there), tonight's moon, and now
//!   and then a shooting star.
//! - **Round the rim,** a petal for each hour of the day, midnight at the
//!   top: as long as the player has kept coming then, solid where the cat
//!   now expects them (`spirit::rhythm`). The hour it is now blinks.
//! - **Inside,** it opens foggy, and every so often the fog rolls in by
//!   itself and clears onto the next view. The views are dealt like a
//!   shuffled deck: each shows once before any comes round again, then
//!   they're shuffled anew (never the same one twice running).
//!   - **Feelings:** a beating light orbits in and settles where the cat's
//!     feeling is (pleasant to the right, keyed up towards the top), faster
//!     the more keyed up it is. As it settles, that feeling's weather
//!     blooms all round the glass, then quietens: sparkles (elated),
//!     rising bubbles (content), drizzle (glum) or storm clouds circling
//!     (distressed) (`spirit::mood`).
//!   - **A sliding board** putting itself together into a memory: the one
//!     it last dreamt of, if lately (`spirit::moments`).
//!   - **Hashes** scrolling up the glass towards its goal, the leading
//!     digits that hit lit up (`spirit::mind`).
//!   - **Its randomness:** the entropy pool's 64 bits falling into place,
//!     ringed by the dice it rolls next (`spirit::entropy`, `ctx.rng`).
//!   - **Its soul:** Rule 30 woven down the glass from the pool, a row at
//!     a time, like the pattern on a shell, through mist round the rim.
//!   - **The future,** or something to do together: palms on the beach, a
//!     bench in the park, fish at the aquarium, butterflies over the grass
//!     outside, or a game to play (its menu icon), seen through mist.
//!   - **Its eyes** in the fog, looking about and blinking, the pupils
//!     wider the more keyed up it is.
//!   - **Its mind:** the cells of its brain as a constellation, joined where
//!     they have something in common. As one fires, pulses run out along
//!     its lines, and now and then what it's a thought of floats up
//!     beside it (`spirit::brain`).
//!
//!   The board and the hashes are pretend work: nothing is spent or found.
//!   If it's really hashing right then, the hashes are where it's got to.
//!
//!   The mind is a copy, run on fast from where the cat's really is, so
//!   looking never changes what it thinks.
//!
//! A, Menu 2, Left or Right brings the fog early, onto the next view; B
//! goes back to the bedroom.

use core::f32::consts::PI;

use embedded_graphics::prelude::{Point, Size};

#[cfg(not(feature = "desktop"))]
use micromath::F32Ext;

use crate::{
    assets::{
        furniture::PARK_BENCH,
        nature::{
            BEACH_HILL, BEACH_MOUNTAIN, BEACH_TREES, BUSH, BUTTERFLY1, FISH1, FISH2, FISH3, GRASSHOPPER_IDLE,
            GRASSHOPPER_LEAP, GRASSHOPPER_MID, MOON, SEAWEED, SEA_PLANT, WAVE_CHUNKS,
        },
        icons::{ICON_HEIGHT, ICON_WIDTH},
        plants::{GRASS_GROWING, GRASS_YOUNG, TINY_FLOWER},
    },
    context::GameContext,
    input::{Button, Buttons},
    rand::{child_seed, rand_f32, rand_range_f32, xorshift32},
    render::{Renderer, Sprite, SpriteOpts},
    scene::{Scene, SceneId},
    scenes::bedroom_scene::ball_sky_left,
    sky::{draw_screen_stars, generate_stars, star_seed, twinkle_phase_at, ShootingStarEvent, MOON_PHASE_FRAMES},
    spirit::{
        brain::{self, Brain, CELLS, KEPT, SETTLED},
        clock::{DAY_SECS, HOUR_SECS},
        mind::{self, ProblemKind, PATTERNS},
        moments::Moment,
        mood,
        rhythm::{CEILING, ONE},
    },
    time_system::moon_phase_for_day,
    ui::{
        bubble::{BubbleIcon, BUBBLE_H, BUBBLE_W},
        dither,
    },
};

/// Whether we can look into a crystal ball here: our own, and not while
/// visiting (a host's is only shown; see `visit_world::shown_crystal_ball`).
pub fn ball_here(ctx: &GameContext) -> bool {
    ctx.crystal_ball && !crate::visit_world::is_guest(ctx)
}

const CX: i32 = 64;
const CY: i32 = 32;
const BALL_R: i32 = 23;
/// Radius inside the glass that pictures keep to.
const INNER_R: i32 = BALL_R - 2;

/// Petals start just outside the glass and reach to the screen's edge.
const PETAL_R0: f32 = BALL_R as f32 + 2.0;
const PETAL_MIN: f32 = 1.5;
const PETAL_MAX: f32 = 6.9;
/// Stars stay out of the glass and the petals.
const STARLESS_R: i32 = 33;

/// Half the mood plane's width inside the ball.
const MAP_R: f32 = 15.0;
/// The light's way in: from near the glass, round this many times.
const ORBIT_SECS: f32 = 3.0;
const ORBIT_TURNS: f32 = 1.5;
/// A weather blooms over this long, then quietens.
const BLOOM_SECS: f32 = 0.5;
const CALM_SECS: f32 = 2.0;

/// Fog rolling in, and parting onto what's next.
const CLOUD_SECS: f32 = 0.8;
const PART_SECS: f32 = 0.8;
/// Fog swirling round a vision once it has parted (behind the board's
/// tiles, and either side of the hashes).
const WISPS: f32 = 0.3;
/// How long the feelings show before the fog comes by itself.
const DWELL_MIN: f32 = 12.0;
const DWELL_MAX: f32 = 22.0;

/// Distressed's storm: how fast it circles (radians a second), drifts
/// (pixels a second) and surges in and out, and its own noise.
const STORM_SPIN: f32 = 1.2;
const STORM_DRIFT: f32 = 6.0;
const STORM_SURGE: f32 = 2.5;
const STORM_SEED: u32 = 0x5107_0a11;

/// The sliding board: tile size, how many moves it's scrambled by, and
/// how long it shows before, during and after putting itself together.
const TILE: i32 = 9;
const MAX_MOVES: usize = 16;
const BOARD_LEAD: f32 = 0.9;
const BOARD_STEP: f32 = 0.3;
const BOARD_HOLD: f32 = 2.0;
/// A dream counts as on its mind for this long after.
const DREAM_FRESH_SECS: u32 = 12 * 3600;

/// Hash rows: a new one every this long, scrolling up a row's height, with
/// a glassful already showing when the vision opens.
const ROW_SECS: f32 = 0.45;
const ROW_H: i32 = 7;
const ROWS: usize = 10;
const ROWS_AHEAD: f32 = 6.0;
const HASH_SECS: f32 = 8.0;
const HASH_DIGITS: i32 = 8;
/// The hex digit each goal pattern wants leading (`mind`'s patterns:
/// zeros, ones, then alternating bits each way).
const GOAL_DIGIT: [u8; PATTERNS] = [b'0', b'f', b'5', b'a'];

/// The randomness: the pool's bits fall in over this long, the dice roll
/// this often, for this long in all.
const POOL_FALL_SECS: f32 = 1.6;
const ROLL_SECS: f32 = 0.3;
const POOL_SECS: f32 = 7.0;
/// The soul: each cell this many pixels square, rows woven a second, for
/// this long in all.
const SOUL_CELL: i32 = 2;
const SOUL_ROWS_PER_SEC: f32 = 6.0;
const SOUL_SECS: f32 = 9.0;
/// The future: how long it shows, and how fast the beach and the park
/// pan past (pixels a second).
const FUTURE_SECS: f32 = 8.0;
const OMEN_PAN: f32 = 2.5;
/// The mist round the future and the soul: how far in it comes (of the way to the
/// middle), how thick it is at the glass, and its own noise.
const MIST_REACH: f32 = 0.22;
const MIST_DENSITY: f32 = 0.4;
const MIST_SEED: u32 = 0x0d15_7a11;
/// The eyes: how long they show, in fog this thick.
const EYES_SECS: f32 = 8.0;
const EYES_FOG: f32 = 0.35;
/// Each eye's half width and half height, how far apart their middles
/// are from the ball's, how much the outer corners lift (pixels a pixel
/// out), and how far the pupils move looking about.
const EYE_W: i32 = 7;
const EYE_H: i32 = 5;
const EYE_APART: i32 = 9;
const EYE_TILT: f32 = 0.15;
const EYE_LOOK: (f32, f32) = (2.5, 1.2);
const BLINK_SECS: f32 = 0.25;

/// The mind: how long it shows, and how many of the brain's ticks go by a
/// second (each is 5 s of the cat's own time).
const WEB_SECS: f32 = 34.0;
const WEB_TICKS_PER_SEC: f32 = 16.0;
/// How far out the cells reach, and how fast it all turns (radians a
/// second).
const WEB_R: f32 = 21.0;
const WEB_SPIN: f32 = 0.04;
/// How long a pulse takes along a line.
const PULSE_SECS: f32 = 0.7;
/// A thought's picture: how long it shows, how long of that it takes to
/// come and to go, the gap before another, and how far from its cell.
const THOUGHT_SECS: f32 = 2.1;
const THOUGHT_FADE: f32 = 0.35;
const THOUGHT_GAP: f32 = 2.0;
/// One firing in this many brings a picture up.
const THOUGHT_ONE_IN: u32 = 5;
const THOUGHT_OFF: f32 = 10.0;

const MOON_POS: Point = Point::new(108, 3);

#[derive(Clone, Copy, PartialEq, Debug)]
enum View {
    /// Empty glass, only as it opens.
    Clear,
    Feelings,
    Board,
    Hash,
    Pool,
    Soul,
    Future,
    Eyes,
    Mind,
}

/// The deck the views are dealt from.
const CARDS: [View; 8] = [
    View::Feelings,
    View::Board,
    View::Hash,
    View::Pool,
    View::Soul,
    View::Future,
    View::Eyes,
    View::Mind,
];

impl View {
    /// Fog left once it has parted onto this: round the board and the
    /// hashes, thick round the eyes (the bits and dice need clear glass,
    /// and the future and the soul have mist round the rim instead).
    fn wisps(self) -> f32 {
        match self {
            View::Board | View::Hash => WISPS,
            View::Eyes => EYES_FOG,
            _ => 0.0,
        }
    }
}

/// The fog on its way to `to`: rolling in, then (from `CLOUD_SECS`)
/// parting onto it.
#[derive(Clone, Copy)]
struct Fog {
    to: View,
    s: f32,
}

/// Something to do together, seen in the glass.
#[derive(Clone, Copy)]
enum Omen {
    /// The beach: palms on the shore, the sea rolling in.
    Beach,
    /// The park: benches on the path among the bushes, a butterfly.
    Park,
    /// The aquarium: fish swimming past swaying seaweed.
    Aquarium,
    /// Outside: butterflies over the grass, a grasshopper hopping.
    Meadow,
    /// A game to play, by its menu icon.
    Game(&'static [u8]),
}

impl Omen {
    fn pick(rng: &mut u32) -> Self {
        match xorshift32(rng) % 5 {
            0 => Omen::Beach,
            1 => Omen::Park,
            2 => Omen::Aquarium,
            3 => Omen::Meadow,
            _ => {
                let games = crate::scenes::menu_scene::minigame_icons().count().max(1);
                let k = xorshift32(rng) as usize % games;
                crate::scenes::menu_scene::minigame_icons().nth(k).map_or(Omen::Meadow, Omen::Game)
            }
        }
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Feel {
    Elated,
    Content,
    Glum,
    Distressed,
}

impl Feel {
    fn strongest(q: &mood::Quadrants) -> (Self, f32) {
        [(Feel::Elated, q.elated), (Feel::Content, q.content), (Feel::Glum, q.glum), (Feel::Distressed, q.distressed)]
            .into_iter()
            .fold((Feel::Content, -1.0), |best, f| if f.1 > best.1 { f } else { best })
    }

    fn of(self, q: &mood::Quadrants) -> f32 {
        match self {
            Feel::Elated => q.elated,
            Feel::Content => q.content,
            Feel::Glum => q.glum,
            Feel::Distressed => q.distressed,
        }
    }
}

/// A 3×3 sliding board of a memory's picture, scrambled by walking the
/// gap round, and put back together by walking it home again.
#[derive(Clone, Copy)]
struct Board {
    icon: BubbleIcon,
    /// The gap's places as it was scrambled: `gaps[0]` is home (8).
    gaps: [u8; MAX_MOVES + 1],
    moves: u8,
}

impl Board {
    const fn new() -> Self {
        Self { icon: BubbleIcon::Heart, gaps: [8; MAX_MOVES + 1], moves: 0 }
    }

    fn scramble(icon: BubbleIcon, rng: &mut u32) -> Self {
        let mut b = Self { icon, ..Self::new() };
        b.moves = (10 + xorshift32(rng) % 7) as u8;
        let mut prev = 255u8;
        for k in 1..=b.moves as usize {
            let g = b.gaps[k - 1];
            let mut next: heapless::Vec<u8, 4> = heapless::Vec::new();
            let (x, y) = (g % 3, g / 3);
            for (ok, n) in [(x > 0, g.wrapping_sub(1)), (x < 2, g + 1), (y > 0, g.wrapping_sub(3)), (y < 2, g + 3)] {
                if ok && n != prev {
                    let _ = next.push(n);
                }
            }
            prev = g;
            b.gaps[k] = next[(xorshift32(rng) % next.len() as u32) as usize];
        }
        b
    }

    fn secs(&self) -> f32 {
        BOARD_LEAD + self.moves as f32 * BOARD_STEP + BOARD_HOLD
    }

    /// The tile at each place (8 the gap) once `done` moves are made
    /// putting it back together.
    fn tiles(&self, done: usize) -> [u8; 9] {
        let mut t = [0, 1, 2, 3, 4, 5, 6, 7, 8];
        let m = self.moves as usize;
        for k in 1..=m {
            t.swap(self.gaps[k - 1] as usize, self.gaps[k] as usize);
        }
        for i in 0..done.min(m) {
            t.swap(self.gaps[m - i] as usize, self.gaps[m - i - 1] as usize);
        }
        t
    }
}

/// The hashes shown: row `k` is the hash of nonce `nonce + k`.
#[derive(Clone, Copy)]
struct HashRun {
    goal: u16,
    nonce: u32,
    rows: [[u8; 4]; ROWS],
    made: u32,
}

impl HashRun {
    const fn new() -> Self {
        Self { goal: 0, nonce: 0, rows: [[0; 4]; ROWS], made: 0 }
    }
}

/// The cat's brain, being watched.
struct Web {
    /// A copy, run on from where the cat's own is.
    brain: Brain,
    /// Seconds towards its next tick.
    acc: f32,
    /// The cell each has most in common with (itself, if none).
    partner: [u8; KEPT],
    /// Seconds since each fired.
    since: [f32; CELLS],
    /// The picture showing (or just gone): whose, of what, for how long.
    thought: Option<(u8, BubbleIcon, f32)>,
    /// Seeds where the cells lie.
    seed: u32,
}

impl Web {
    const fn new() -> Self {
        Self {
            brain: Brain::new(),
            acc: 0.0,
            partner: [0; KEPT],
            since: [f32::INFINITY; CELLS],
            thought: None,
            seed: 0,
        }
    }

    fn open(&mut self, ctx: &GameContext) {
        brain::peek(ctx, &mut self.brain);
        self.acc = 0.0;
        self.since = [f32::INFINITY; CELLS];
        self.thought = None;
        self.seed = (ctx.pet_seed ^ (ctx.pet_seed >> 32)) as u32;
        let cells = &self.brain.cells;
        for (i, p) in self.partner.iter_mut().enumerate() {
            let mut most = 0.0;
            *p = i as u8;
            for j in (0..KEPT).filter(|&j| j != i) {
                let mut common = 0.0;
                for (s, w) in cells[i].links() {
                    common += cells[j].links().filter(|l| l.0 == s).map(|l| l.1.min(w)).sum::<f32>();
                }
                if common > most {
                    (*p, most) = (j as u8, common);
                }
            }
        }
    }

    fn update(&mut self, ctx: &GameContext, rng: &mut u32, dt: f32) {
        self.since.iter_mut().for_each(|s| *s += dt);
        if let Some((_, _, s)) = &mut self.thought {
            *s += dt;
        }
        self.acc += dt * WEB_TICKS_PER_SEC;
        while self.acc >= 1.0 {
            self.acc -= 1.0;
            let (was, lit) = (self.brain.firing, self.brain.lit);
            self.brain.tick(mood::valence(ctx), mood::asleep(ctx), rng);
            // It's still now: what it senses doesn't fade.
            self.brain.lit = lit;
            for i in 0..CELLS {
                if self.brain.firing[i] > was[i] {
                    self.since[i] = 0.0;
                    if self.shows(i) && xorshift32(rng) % THOUGHT_ONE_IN == 0 {
                        self.think(i, rng);
                    }
                }
            }
        }
    }

    /// A thought from cell `i`: something it's linked to comes up beside it, the
    /// stronger the link the likelier, unless a picture is showing. Not
    /// the last one again.
    fn think(&mut self, i: usize, rng: &mut u32) {
        let mut last = None;
        if let Some((_, icon, s)) = self.thought {
            if s < THOUGHT_SECS + THOUGHT_GAP {
                return;
            }
            last = Some(icon);
        }
        if let Some(icon) = self.brain.cells[i].picture(last, rng) {
            self.thought = Some((i as u8, icon, 0.0));
        }
    }

    /// Whether cell `i` is there to see: the kept ones always, a young one
    /// once it stands for something.
    fn shows(&self, i: usize) -> bool {
        i < KEPT || self.brain.cells[i].strength >= SETTLED
    }

    /// Where cell `i` is, from the middle of the glass, at `t`: spread out
    /// evenly, a little out of place by the cat's own seed, drifting.
    fn place(&self, i: usize, t: f32) -> (f32, f32) {
        let h = mix(self.seed, i as u32);
        let jitter = |k: u32| ((h >> k) & 255) as f32 / 255.0 - 0.5;
        // The young ones are spread out afresh among the kept.
        let (n, of) = if i < KEPT { (i, KEPT) } else { (i - KEPT, CELLS - KEPT) };
        let r = WEB_R * ((n as f32 + 0.6 + 0.5 * jitter(0)) / of as f32).sqrt();
        let a = 2.4 * i as f32 + 0.5 * jitter(8) + (self.seed & 63) as f32 / 10.0 + WEB_SPIN * t;
        let sway = 0.8 * (t * 0.7 + i as f32 * 2.0).sin();
        ((r + sway) * a.cos(), (r + sway) * a.sin())
    }
}

pub struct CrystalBallScene {
    /// Seconds since it opened (wraps hourly).
    t: f32,
    rng: u32,
    shooting: Option<ShootingStarEvent>,
    next_shooting: f32,
    view: View,
    /// Seconds the view has been showing.
    view_s: f32,
    fog: Option<Fog>,
    /// The views in the order they're being dealt, and how many are out.
    deck: [View; CARDS.len()],
    dealt: u8,
    /// Seconds the feelings show this time before the fog comes.
    dwell: f32,
    /// Where the light is drawn once it has settled, easing after where it
    /// should be.
    light: (f32, f32),
    /// The weather showing, and for how long.
    weather: Option<(Feel, f32)>,
    board: Board,
    hash: HashRun,
    /// The pool as the vision opened, and the dice rolling on from the
    /// game's.
    pool: u64,
    dice: u32,
    rolled: u32,
    omen: Omen,
    /// Where the eyes look (-1..1 each way), where they're turning to,
    /// how long until they look somewhere else, and how long until they
    /// blink (below zero, how far into a blink).
    gaze: (f32, f32),
    gaze_to: (f32, f32),
    glance: f32,
    blink_in: f32,
    web: Web,
}

impl CrystalBallScene {
    pub fn new() -> Self {
        Self {
            t: 0.0,
            rng: 1,
            shooting: None,
            next_shooting: 2.0,
            view: View::Clear,
            view_s: 0.0,
            fog: None,
            deck: CARDS,
            dealt: CARDS.len() as u8,
            dwell: DWELL_MIN,
            light: (CX as f32, CY as f32),
            weather: None,
            board: Board::new(),
            hash: HashRun::new(),
            pool: 0,
            dice: 1,
            rolled: 0,
            omen: Omen::Meadow,
            gaze: (0.0, 0.0),
            gaze_to: (0.0, 0.0),
            glance: 1.0,
            blink_in: 1.0,
            web: Web::new(),
        }
    }

    fn view_secs(&self) -> f32 {
        match self.view {
            View::Board => self.board.secs(),
            View::Hash => HASH_SECS,
            View::Pool => POOL_SECS,
            View::Soul => SOUL_SECS,
            View::Future => FUTURE_SECS,
            View::Eyes => EYES_SECS,
            View::Mind => WEB_SECS,
            View::Feelings => self.dwell,
            View::Clear => f32::INFINITY,
        }
    }

    fn fog_to(&mut self, to: View) {
        if self.fog.is_none() {
            self.fog = Some(Fog { to, s: 0.0 });
        }
    }

    /// The next view off the deck, shuffling it anew once all are out (and
    /// so that the one showing doesn't come straight back).
    fn deal(&mut self) -> View {
        let n = self.deck.len();
        if self.dealt as usize >= n {
            for i in (1..n).rev() {
                let j = (xorshift32(&mut self.rng) % (i as u32 + 1)) as usize;
                self.deck.swap(i, j);
            }
            if self.deck[0] == self.view {
                let j = 1 + (xorshift32(&mut self.rng) % (n as u32 - 1)) as usize;
                self.deck.swap(0, j);
            }
            self.dealt = 0;
        }
        self.dealt += 1;
        self.deck[self.dealt as usize - 1]
    }

    /// The fog has hidden the old view: set up the new one behind it.
    fn open(&mut self, ctx: &GameContext, view: View) {
        self.view = view;
        self.view_s = 0.0;
        if view != View::Clear {
            log!(Player, "the crystal ball shows {:?}", view);
        }
        match view {
            View::Clear => {}
            View::Feelings => {
                self.weather = None;
                self.dwell = DWELL_MIN + (DWELL_MAX - DWELL_MIN) * rand_f32(&mut self.rng);
            }
            View::Board => self.board = Board::scramble(memory_icon(ctx, &mut self.rng), &mut self.rng),
            View::Hash => {
                // Where it's got to if it's really at it, else somewhere
                // further on, so it isn't the same hashes every time.
                let m = &ctx.spirit.mind;
                let real = matches!(m.current(), Some((ProblemKind::Hash, _, _)));
                let ahead = if real { 0 } else { 1 + xorshift32(&mut self.rng) % 0x10000 };
                self.hash = HashRun { goal: m.goal, nonce: m.tried.wrapping_add(ahead), ..HashRun::new() };
                self.crunch(ctx);
            }
            View::Pool => {
                self.pool = ctx.spirit.pool;
                self.dice = ctx.rng.max(1);
                self.rolled = 0;
            }
            View::Soul => self.pool = ctx.spirit.pool,
            View::Future => self.omen = Omen::pick(&mut self.rng),
            View::Eyes => {
                self.gaze = (0.0, 0.0);
                self.gaze_to = (0.0, 0.0);
                self.glance = 1.0;
                self.blink_in = 1.2;
            }
            View::Mind => self.web.open(ctx),
        }
    }

    /// The hash rows due by now.
    fn crunch(&mut self, ctx: &GameContext) {
        let due = (self.view_s / ROW_SECS + ROWS_AHEAD) as u32 + 1;
        let h = &mut self.hash;
        while h.made < due {
            let d = mind::hash(ctx.pet_seed, h.goal, h.nonce.wrapping_add(h.made));
            h.rows[h.made as usize % ROWS] = [d[0], d[1], d[2], d[3]];
            h.made += 1;
        }
    }

    fn update_feelings(&mut self, ctx: &GameContext, dt: f32) {
        let target = felt_point(ctx);
        if self.view_s < ORBIT_SECS {
            self.light = orbit(target, self.view_s / ORBIT_SECS);
            return;
        }
        let k = (dt * 2.0).min(1.0);
        self.light.0 += (target.0 - self.light.0) * k;
        self.light.1 += (target.1 - self.light.1) * k;
        // Settled: its weather blooms, and blooms anew when the feeling
        // clearly changes.
        let q = mood::quadrants(ctx);
        let (strongest, w) = Feel::strongest(&q);
        self.weather = match self.weather {
            Some((feel, s)) if feel == strongest || w < feel.of(&q) + 0.05 => Some((feel, s + dt)),
            _ => Some((strongest, 0.0)),
        };
    }

    // --- Behind the ball ----------------------------------------------------

    fn draw_night(&self, ctx: &GameContext, r: &mut Renderer) {
        let stars = generate_stars(star_seed(ctx.pet_seed));
        let clear_of_ball = |x: i32, y: i32| (x - CX) * (x - CX) + (y - CY) * (y - CY) >= STARLESS_R * STARLESS_R;
        draw_screen_stars(r, &stars, ball_sky_left(ctx.day_number), twinkle_phase_at(self.t), clear_of_ball);
        if let Some(frame) = MOON_PHASE_FRAMES[moon_phase_for_day(ctx.day_number) as usize % 8] {
            r.draw_sprite(&MOON, MOON_POS, SpriteOpts { frame: frame as usize, ..Default::default() });
        }
        if let Some(s) = &self.shooting {
            s.draw(r);
        }
    }

    // --- Round the rim ------------------------------------------------------

    fn draw_petals(&self, ctx: &GameContext, r: &mut Renderer) {
        let rh = &ctx.spirit.visits.rhythm;
        let now = (ctx.spirit.clock.secs() % DAY_SECS / HOUR_SECS) as u8;
        let blink_off = (self.t * 2.0) % 1.0 >= 0.5;
        for h in 0..24u8 {
            let days = rh.bins()[h as usize] as f32 / ONE;
            let len = PETAL_MIN + (PETAL_MAX - PETAL_MIN) * (days / CEILING).clamp(0.0, 1.0);
            let hf = h as f32;
            let pts = [
                rim(hf - 0.1, PETAL_R0),
                rim(hf - 0.26, PETAL_R0 + len * 0.65),
                rim(hf, PETAL_R0 + len),
                rim(hf + 0.26, PETAL_R0 + len * 0.65),
                rim(hf + 0.1, PETAL_R0),
            ];
            let hidden = h == now && blink_off;
            let mut drawn = false;
            if !hidden && rh.expects(h) {
                dither::fill_polygon(r, &pts, 16);
                drawn = true;
            } else if !hidden && len > PETAL_MIN + 1.0 {
                dither::fill_polygon(r, &pts, 5);
                drawn = true;
            }
            if h == now {
                for w in pts.windows(2) {
                    r.draw_line(at(w[0]), at(w[1]));
                }
            } else if !drawn {
                r.draw_pixel(at(rim(hf, PETAL_R0)), true);
            }
        }
    }

    // --- Inside -------------------------------------------------------------

    fn draw_view(&self, ctx: &GameContext, r: &mut Renderer) {
        match self.view {
            View::Clear => {}
            View::Feelings => self.draw_feelings(ctx, r),
            View::Board => self.draw_board(r),
            View::Hash => self.draw_hashes(r),
            View::Pool => self.draw_pool(r),
            View::Soul => self.draw_soul(r),
            View::Future => self.draw_future(r),
            View::Eyes => self.draw_eyes(ctx, r),
            View::Mind => self.draw_mind(r),
        }
    }

    /// The light, and its feeling's weather round the glass.
    fn draw_feelings(&self, ctx: &GameContext, r: &mut Renderer) {
        if let Some((feel, s)) = self.weather {
            let q = mood::quadrants(ctx);
            let bloom = (s / BLOOM_SECS).min(1.0);
            let calm = 0.25 + 0.75 * (-s / CALM_SECS).exp();
            let amount = bloom * calm * (0.4 + 0.6 * feel.of(&q).min(1.0));
            self.draw_weather(r, feel, amount);
        }
        let u = self.view_s / ORBIT_SECS;
        if u < 1.0 {
            // A short tail on the way in.
            for k in 1..=3 {
                put_inside(r, at(orbit(felt_point(ctx), u - 0.025 * k as f32)));
            }
        }
        let p = at(self.light);
        r.draw_circle_filled_color(p, 3, false);
        // It beats, faster the more keyed up it is.
        let rate = 0.8 + 2.5 * mood::arousal(ctx);
        let beat = if (self.t * rate) % 1.0 < 0.3 { 2 } else { 1 };
        r.draw_circle_filled_color(p, beat, true);
    }

    /// `feel`'s weather all round the glass, `amount` 0..1 how much of it.
    fn draw_weather(&self, r: &mut Renderer, feel: Feel, amount: f32) {
        let count = |most: f32| (amount * most + 0.5) as u32;
        match feel {
            Feel::Elated => self.draw_sparkles(r, count(16.0)),
            Feel::Content => {
                // Bubbles rising slowly, wobbling as they go: glum's
                // drizzle the other way up.
                for i in 0..count(18.0) {
                    let dx = (mix(i, 31) % (2 * INNER_R as u32 - 7)) as i32 - (INNER_R - 4);
                    let half = ((INNER_R * INNER_R - dx * dx) as f32).sqrt();
                    let rise = 3.0 + (mix(i, 32) % 4) as f32;
                    let span = 2.0 * half + 6.0;
                    let y = CY as f32 + half + 3.0 - (self.t * rise + (mix(i, 33) % 64) as f32) % span;
                    let sway = 1.2 * (self.t * 1.3 + i as f32 * 1.7).sin();
                    bubble(r, (CX + dx) as f32 + sway, y, mix(i, 34) % 3 != 0);
                }
            }
            Feel::Glum => {
                // Drizzle, top of the glass to the bottom.
                for i in 0..count(22.0) {
                    let dx = (mix(i, 3) % (2 * INNER_R as u32 - 5)) as i32 - (INNER_R - 3);
                    let half = ((INNER_R * INNER_R - dx * dx) as f32).sqrt() as i32;
                    let fall = (2 * half - 4).max(1);
                    let speed = 8.0 + (mix(i, 4) % 6) as f32;
                    let y = CY - half + 1 + ((self.t * speed) as i32 + (mix(i, 5) % 40) as i32) % fall;
                    for k in 0..3 {
                        put_inside(r, Point::new(CX + dx, y + k));
                    }
                }
            }
            Feel::Distressed => {
                // Storm clouds circling the inside of the glass, fast,
                // surging in and out.
                let surge = 0.5 + 0.5 * (self.t * STORM_SURGE).sin();
                let reach = 0.15 + amount * (0.45 + 0.3 * surge);
                self.draw_rim_fog(r, reach, 0.65, STORM_SPIN, STORM_DRIFT, STORM_SEED);
            }
        }
    }

    /// `count` sparkles flaring and fading round the glass.
    fn draw_sparkles(&self, r: &mut Renderer, count: u32) {
        for i in 0..count {
            let period = 1.2 + (mix(i, 7) % 8) as f32 * 0.1;
            let c = self.t / period + (mix(i, 9) % 100) as f32 / 100.0;
            let cycle = c as u32;
            let u = c - cycle as f32;
            let Some((x, y)) = spot_in(mix(i, cycle), 3) else { continue };
            let arm = match u {
                u if u < 0.15 => 0,
                u if u < 0.5 => 1,
                u if u < 0.65 => 2,
                u if u < 0.85 => 0,
                _ => continue,
            };
            plus(r, x, y, arm);
        }
    }

    /// Fog round the inside of the glass, turning as a whole: `reach` how
    /// far in from the glass it comes (0..1 of the way to the middle),
    /// `density` how thick it is at the glass (0..1), turning `spin`
    /// radians and drifting `drift` pixels a second.
    fn draw_rim_fog(&self, r: &mut Renderer, reach: f32, density: f32, spin: f32, drift: f32, seed: u32) {
        let (sa, ca) = (self.t * spin).sin_cos();
        let drift = (self.t * 16.0 * drift) as i32;
        for dy in -INNER_R..=INNER_R {
            for dx in -INNER_R..=INNER_R {
                let d2 = dx * dx + dy * dy;
                if d2 > INNER_R * INNER_R {
                    continue;
                }
                // 0 at the fog's inner edge, 1 at the glass.
                let depth = ((d2 as f32).sqrt() / INNER_R as f32 - (1.0 - reach)) / reach;
                if depth <= 0.0 {
                    continue;
                }
                let (fx, fy) = (dx as f32, dy as f32);
                let (rx, ry) = ((fx * ca - fy * sa) * 16.0, (fx * sa + fy * ca) * 16.0);
                let n = value_noise(rx as i32 + drift, ry as i32, 2, seed);
                let (x, y) = (CX + dx, CY + dy);
                if dither::lit(x, y, fog_level(n, depth.min(1.0) * density)) {
                    r.draw_pixel(Point::new(x, y), true);
                }
            }
        }
    }

    // --- The future -------------------------------------------------------

    /// Something to do together, through a mist round the glass.
    fn draw_future(&self, r: &mut Renderer) {
        match self.omen {
            Omen::Beach => self.draw_beach(r),
            Omen::Park => self.draw_park(r),
            Omen::Aquarium => self.draw_aquarium(r),
            Omen::Meadow => self.draw_meadow(r),
            Omen::Game(icon) => self.draw_game(r, icon),
        }
        self.draw_rim_fog(r, MIST_REACH, MIST_DENSITY, 0.15, 1.5, MIST_SEED);
    }

    /// The left of the glass in a panning picture's own x.
    fn pan_x0(&self) -> i32 {
        CX - INNER_R - (self.view_s * OMEN_PAN) as i32
    }

    /// The sun going down over the sea, its light on the water, palms on
    /// a hill at the shore, hills behind, the waves rolling in.
    fn draw_beach(&self, r: &mut Renderer) {
        const HILL_Y: i32 = 31;
        const SEA_Y: i32 = HILL_Y + 4;
        const LAND_Y: i32 = HILL_Y - 1;
        const SUN_R: i32 = 7;
        let x0 = self.pan_x0();
        let hill = x0 + 26;
        for x in CX - INNER_R..=CX + INNER_R {
            if x < hill {
                put_inside(r, Point::new(x, SEA_Y));
            } else if x >= hill + BEACH_HILL.width as i32 {
                put_inside(r, Point::new(x, LAND_Y));
            }
        }
        // The sun, half down: rim lit, the rest softly.
        let sun = x0 + 18;
        for dy in -SUN_R..0 {
            for dx in -SUN_R..=SUN_R {
                let d2 = dx * dx + dy * dy;
                let (x, y) = (sun + dx, SEA_Y + dy);
                if d2 <= SUN_R * SUN_R && (d2 > (SUN_R - 1) * (SUN_R - 1) || dither::lit(x, y, 6)) {
                    put_inside(r, Point::new(x, y));
                }
            }
        }
        // Its light on the water, narrowing away from it, shimmering.
        for k in 1..6 {
            let y = SEA_Y + 2 * k;
            let half = SUN_R - k;
            let shift = (mix(k as u32, (self.t * 3.0) as u32) % 3) as i32 - 1;
            for x in sun - half + shift..=sun + half + shift {
                if (x + k) % 3 != 0 {
                    put_inside(r, Point::new(x, y));
                }
            }
        }
        sprite_inside(r, &BEACH_MOUNTAIN, 0, hill + 22, LAND_Y - BEACH_MOUNTAIN.height as i32, false);
        sprite_inside(r, &BEACH_HILL, 0, hill, HILL_Y, false);
        sprite_inside(r, &BEACH_TREES, 0, hill + 12, HILL_Y - BEACH_TREES.height as i32 + 1, false);
        // Waves rolling in towards the shore.
        let frames = WAVE_CHUNKS.frames.len();
        for (k, (wx, dy)) in [(2, 9), (28, 5), (36, 12), (46, 8), (26, 15)].into_iter().enumerate() {
            let u = (self.t / 2.2 + k as f32 * 0.37) % 1.0;
            let frame = (u * frames as f32) as usize;
            sprite_inside(r, &WAVE_CHUNKS, frame, x0 + wx + (u * 6.0) as i32, SEA_Y + dy, false);
        }
    }

    /// Benches on the park path among the bushes, a butterfly passing.
    fn draw_park(&self, r: &mut Renderer) {
        const PATH_Y: i32 = 41;
        let x0 = self.pan_x0();
        for x in CX - INNER_R..=CX + INNER_R {
            let wx = x - x0;
            if wx * 7 % 11 != 0 {
                put_inside(r, Point::new(x, PATH_Y));
            }
            if wx * 5 % 13 != 0 {
                put_inside(r, Point::new(x, PATH_Y + 5));
            }
        }
        for wx in [-4, 30, 64] {
            sprite_inside(r, &BUSH, 0, x0 + wx, PATH_Y - 2 - BUSH.height as i32, false);
        }
        for wx in [12, 46] {
            sprite_inside(r, &PARK_BENCH, 0, x0 + wx, PATH_Y - PARK_BENCH.height as i32, false);
        }
        for (wx, sprite) in [(4, &GRASS_YOUNG), (24, &TINY_FLOWER), (38, &GRASS_YOUNG), (58, &TINY_FLOWER)] {
            sprite_inside(r, sprite, 0, x0 + wx, PATH_Y + 11 - sprite.height as i32, false);
        }
        let frame = (self.t * 8.0) as usize % BUTTERFLY1.frames.len();
        let bx = CX - INNER_R + 4 + (self.view_s * 3.5) as i32;
        let by = CY - 12 + (3.0 * (self.t * 2.3).sin()) as i32;
        sprite_inside(r, &BUTTERFLY1, frame, bx, by, false);
    }

    /// Fish swimming past seaweed swaying on the sand, bubbles rising.
    fn draw_aquarium(&self, r: &mut Renderer) {
        let floor = CY + 15;
        for x in CX - INNER_R..=CX + INNER_R {
            if (x * 7) % 5 != 0 {
                put_inside(r, Point::new(x, floor));
            }
        }
        sprite_inside(r, &SEA_PLANT, 0, CX - 3, floor - SEA_PLANT.height as i32, false);
        for (k, (x, lift)) in [(CX - 15, 0), (CX - 10, 4), (CX + 10, 2), (CX + 15, 6)].into_iter().enumerate() {
            let frame = ((self.t * 2.0) as usize + k) % SEAWEED.frames.len();
            sprite_inside(r, &SEAWEED, frame, x, floor - SEAWEED.height as i32 + lift, false);
        }
        let fish: [(&Sprite, i32, f32); 4] =
            [(&FISH3, CY - 11, 7.0), (&FISH2, CY - 2, -6.0), (&FISH1, CY + 5, 10.0), (&FISH1, CY - 15, -8.0)];
        for (k, (sprite, y, speed)) in fish.into_iter().enumerate() {
            let w = sprite.width as i32;
            let span = (2 * INNER_R + w + 12) as f32;
            let p = (self.view_s * speed.abs() + k as f32 * 19.0) % span;
            let x = if speed > 0.0 { CX - INNER_R - w - 6 + p as i32 } else { CX + INNER_R + 6 - p as i32 };
            // Each faces left as drawn: turned round to swim right.
            sprite_inside(r, sprite, 0, x, y, speed > 0.0);
        }
        for i in 0..4u32 {
            let span = 2 * INNER_R;
            let rise = ((self.t * 5.0) as i32 + (mix(i, 41) % span as u32) as i32) % span;
            let sway = (self.t * 1.7 + i as f32).sin() as i32;
            put_inside(r, Point::new(CX - 14 + (i as i32 % 2) * 26 + sway, floor - 4 - rise));
        }
    }

    /// Butterflies over the grass outside, a grasshopper hopping by.
    fn draw_meadow(&self, r: &mut Renderer) {
        let ground = CY + 14;
        let tufts: [(i32, &Sprite); 6] = [
            (CX - 20, &GRASS_GROWING),
            (CX - 11, &GRASS_YOUNG),
            (CX - 3, &TINY_FLOWER),
            (CX + 3, &GRASS_GROWING),
            (CX + 12, &GRASS_YOUNG),
            (CX + 17, &TINY_FLOWER),
        ];
        for (x, sprite) in tufts {
            sprite_inside(r, sprite, 0, x, ground - sprite.height as i32, false);
        }
        let frames = BUTTERFLY1.frames.len();
        for (k, (speed, y)) in [(5.0f32, CY - 12), (-4.0, CY - 3)].into_iter().enumerate() {
            let span = (2 * INNER_R + 20) as f32;
            let p = (self.view_s * speed.abs() + k as f32 * 23.0) % span;
            let x = if speed > 0.0 { CX - INNER_R - 10 + p as i32 } else { CX + INNER_R + 10 - p as i32 };
            let y = y + (3.0 * (self.t * 2.0 + k as f32 * 2.0).sin()) as i32;
            let frame = ((self.t * 8.0) as usize + k * 3) % frames;
            sprite_inside(r, &BUTTERFLY1, frame, x, y, speed < 0.0);
        }
        // The grasshopper: sits, crouches, leaps a hop to the left, lands.
        const HOP: f32 = 2.0;
        let hops = (self.view_s / HOP) as i32;
        let u = self.view_s % HOP;
        let (sprite, along, lift) = match u {
            u if u < 1.3 => (&GRASSHOPPER_IDLE, 0.0, 0.0),
            u if u < 1.45 => (&GRASSHOPPER_MID, 0.0, 0.0),
            u if u < 1.85 => {
                let k = (u - 1.45) / 0.4;
                (&GRASSHOPPER_LEAP, k, 4.0 * k * (1.0 - k) * 4.0)
            }
            _ => (&GRASSHOPPER_MID, 1.0, 0.0),
        };
        let x = CX + 12 - ((hops as f32 + along) * 9.0) as i32;
        let y = ground - sprite.height as i32 - lift as i32;
        sprite_inside(r, sprite, 0, x, y, false);
    }

    /// A game to play: its menu icon, big, bobbing, with sparkles.
    fn draw_game(&self, r: &mut Renderer, icon: &[u8]) {
        let bob = (1.5 * (self.t * 1.5).sin()) as i32;
        let (x0, y0) = (CX - 13, CY - 13 + bob);
        let stride = (ICON_WIDTH as usize + 7) / 8;
        for j in 0..ICON_HEIGHT as usize {
            for i in 0..ICON_WIDTH as usize {
                if icon.get(j * stride + i / 8).is_some_and(|b| b >> (7 - i % 8) & 1 != 0) {
                    let (x, y) = (x0 + 2 * i as i32, y0 + 2 * j as i32);
                    for (dx, dy) in [(0, 0), (1, 0), (0, 1), (1, 1)] {
                        put_inside(r, Point::new(x + dx, y + dy));
                    }
                }
            }
        }
        self.draw_sparkles(r, 4);
    }

    // --- The eyes ---------------------------------------------------------

    fn update_eyes(&mut self, dt: f32) {
        self.glance -= dt;
        if self.glance <= 0.0 {
            let rng = &mut self.rng;
            // Now and then straight back out at you.
            self.gaze_to = if xorshift32(rng) % 3 == 0 {
                (0.0, 0.0)
            } else {
                (rand_range_f32(rng, -1.0, 1.0), rand_range_f32(rng, -0.7, 0.7))
            };
            self.glance = rand_range_f32(rng, 0.6, 2.2);
        }
        let k = (dt * 14.0).min(1.0);
        self.gaze.0 += (self.gaze_to.0 - self.gaze.0) * k;
        self.gaze.1 += (self.gaze_to.1 - self.gaze.1) * k;
        self.blink_in -= dt;
        if self.blink_in < -BLINK_SECS {
            self.blink_in = rand_range_f32(&mut self.rng, 1.5, 5.0);
        }
    }

    /// Two eyes glowing in the fog, slit pupils wider the more keyed up
    /// it is, looking about and blinking.
    fn draw_eyes(&self, ctx: &GameContext, r: &mut Renderer) {
        let open = if self.blink_in > 0.0 { 1.0 } else { (1.0 - 2.0 * (-self.blink_in / BLINK_SECS)).abs() };
        let pupil = 0.6 + 2.4 * mood::arousal(ctx);
        let (gx, gy) = (self.gaze.0 * EYE_LOOK.0, self.gaze.1 * EYE_LOOK.1);
        let (w, h) = (EYE_W as f32, EYE_H as f32 * open);
        for side in [-1, 1] {
            let (ex, ey) = (CX + side * EYE_APART, CY - 1);
            for dy in -EYE_H - 3..=EYE_H + 3 {
                for dx in -EYE_W - 2..=EYE_W + 2 {
                    let p = Point::new(ex + dx, ey + dy);
                    if !inside(p) {
                        continue;
                    }
                    // Almond-shaped, the outer corner lifted.
                    let fy = dy as f32 + (side * dx) as f32 * EYE_TILT;
                    let u = dx as f32 / w;
                    let edge = h * (1.0 - u * u);
                    if fy.abs() <= edge && u.abs() < 1.0 {
                        let (px, py) = ((dx as f32 - gx) / pupil, (fy - gy) / (EYE_H as f32 * 0.9));
                        r.draw_pixel(p, px * px + py * py > 1.0);
                    } else if fy.abs() <= edge + 1.5 && u.abs() < 1.2 {
                        r.draw_pixel(p, false);
                    }
                }
            }
            if open < 0.3 {
                // Shut: just the line of the lids.
                for dx in -EYE_W + 1..EYE_W {
                    let y = ey - ((side * dx) as f32 * EYE_TILT) as i32;
                    put_inside(r, Point::new(ex + dx, y));
                }
            }
        }
    }

    // --- Its mind ---------------------------------------------------------

    /// The brain's kept cells as stars, joined where they have most in
    /// common, pulses running out from the ones firing; its young ones as
    /// faint dots among them; and a picture of a thought.
    fn draw_mind(&self, r: &mut Renderer) {
        let web = &self.web;
        let place = |i: usize| {
            let (x, y) = web.place(i, self.view_s);
            (CX as f32 + x, CY as f32 + y)
        };
        for i in 0..KEPT {
            let j = web.partner[i] as usize;
            // Each line once, where two have each other.
            if j == i || (web.partner[j] as usize == i && j < i) {
                continue;
            }
            let (a, b) = (place(i), place(j));
            let awake = web.since[i].min(web.since[j]) < PULSE_SECS;
            dither::pattern_line(r, at(a), at(b), 1, if awake { 1 } else { 2 });
            for (from, to, s) in [(a, b, web.since[i]), (b, a, web.since[j])] {
                if s < PULSE_SECS {
                    let u = s / PULSE_SECS;
                    let p = at((from.0 + (to.0 - from.0) * u, from.1 + (to.1 - from.1) * u));
                    r.draw_rect(p, Size::new(2, 2), true);
                }
            }
        }
        for i in (KEPT..CELLS).filter(|&i| web.shows(i)) {
            let p = at(place(i));
            if web.brain.firing[i] > 0.3 {
                plus(r, p.x, p.y, 1);
            } else {
                r.draw_pixel(p, true);
            }
        }
        for (i, cell) in web.brain.cells[..KEPT].iter().enumerate() {
            let p = at(place(i));
            let firing = web.brain.firing[i];
            // Well-worn ones are bigger; firing ones swell and shine.
            let size = if cell.strength > 0.35 { 1 } else { 0 };
            if firing > 0.3 {
                r.draw_circle_filled_color(p, size + 1, true);
                if web.since[i] < 0.25 {
                    plus(r, p.x, p.y, size + 4);
                }
            } else {
                r.draw_circle_filled_color(p, size + 2, false);
                if size == 0 {
                    r.draw_rect(p, Size::new(2, 2), true);
                } else {
                    plus(r, p.x, p.y, 1);
                }
            }
        }
        if let Some((i, icon, s)) = web.thought.filter(|t| t.2 < THOUGHT_SECS) {
            let (x, y) = web.place(i as usize, self.view_s);
            // Beside it, towards the middle, so it fits in the glass.
            let d = (x * x + y * y).sqrt().max(0.1);
            let k = 1.0 - THOUGHT_OFF / d;
            let mid = at((CX as f32 + x * k, CY as f32 + y * k));
            let shown = (s / THOUGHT_FADE).min((THOUGHT_SECS - s) / THOUGHT_FADE).clamp(0.0, 1.0);
            draw_thought(r, icon, mid, (shown * 16.0) as u8);
        }
    }

    /// The sliding board.
    fn draw_board(&self, r: &mut Renderer) {
        let s = self.view_s;
        let b = &self.board;
        let m = b.moves as usize;
        let run = ((s - BOARD_LEAD) / BOARD_STEP).max(0.0);
        let done = (run as usize).min(m);
        let tiles = b.tiles(done);
        let (bx, by) = (CX - TILE * 3 / 2, CY - TILE * 3 / 2);
        let place = |p: u8| (bx + (p % 3) as i32 * TILE, by + (p / 3) as i32 * TILE);
        let solved = done == m;
        // The tile on its way into the gap.
        let moving = (!solved && s >= BOARD_LEAD).then(|| {
            let from = b.gaps[m - done - 1];
            let to = b.gaps[m - done];
            (from, to, ease(run - done as f32))
        });
        for p in 0..9u8 {
            let tile = tiles[p as usize];
            if (tile == 8 && !solved) || moving.is_some_and(|(from, _, _)| from == p) {
                continue;
            }
            let (x, y) = place(p);
            draw_tile(r, b.icon, tile, x, y, !solved);
        }
        if let Some((from, to, u)) = moving {
            let ((x0, y0), (x1, y1)) = (place(from), place(to));
            let x = x0 + ((x1 - x0) as f32 * u) as i32;
            let y = y0 + ((y1 - y0) as f32 * u) as i32;
            draw_tile(r, b.icon, tiles[from as usize], x, y, true);
        }
        if solved {
            // Put together: sparkles at the corners.
            let u = (self.t * 3.0) as i32;
            for (k, (x, y)) in [(bx - 2, by - 2), (bx + 28, by - 2), (bx - 2, by + 28), (bx + 28, by + 28)]
                .into_iter()
                .enumerate()
            {
                if (u + k as i32) % 2 == 0 {
                    plus(r, x, y, 1);
                }
            }
        } else {
            let (x1, y1) = (bx + TILE * 3, by + TILE * 3);
            dither::pattern_line(r, Point::new(x1, by), Point::new(x1, y1), 1, 1);
            dither::pattern_line(r, Point::new(bx, y1), Point::new(x1, y1), 1, 1);
        }
    }

    /// Hashes scrolling up through the glass, the leading digits that hit
    /// the goal lit up.
    fn draw_hashes(&self, r: &mut Renderer) {
        let h = &self.hash;
        let want = GOAL_DIGIT[h.goal as usize % PATTERNS];
        let x0 = CX - HASH_DIGITS * 2;
        let (top, bottom) = (CY - INNER_R - 6, CY + INNER_R);
        for k in 0..(h.made as usize).min(ROWS) {
            let idx = h.made - 1 - k as u32;
            let age = self.view_s / ROW_SECS + ROWS_AHEAD - idx as f32;
            let y = bottom + 1 - (age * ROW_H as f32) as i32;
            if y <= top || y >= bottom {
                continue;
            }
            let row = &h.rows[idx as usize % ROWS];
            // A clear lane through the fog.
            r.fill_rect_off(Point::new(x0 - 1, y - 1), Size::new(HASH_DIGITS as u32 * 4 + 1, ROW_H as u32));
            let mut hitting = true;
            for i in 0..HASH_DIGITS {
                let byte = row[i as usize / 2];
                let nib = if i % 2 == 0 { byte >> 4 } else { byte & 0xF };
                let c = b"0123456789abcdef"[nib as usize];
                hitting &= c == want;
                let glyph = [c];
                let text = core::str::from_utf8(&glyph).unwrap_or("?");
                let p = Point::new(x0 + i * 4, y);
                if hitting {
                    r.draw_rect(p, Size::new(4, 6), true);
                    r.draw_text_small_inverted(text, p);
                } else {
                    r.draw_text_small(text, p);
                }
            }
        }
        // Rows slide in and out under the glass's edge. Nothing else is
        // drawn out there yet: the petals come after, and the stars stay
        // further out.
        for y in top..bottom + 6 {
            for x in x0 - 1..x0 + HASH_DIGITS * 4 + 1 {
                let (dx, dy) = (x - CX, y - CY);
                let d2 = dx * dx + dy * dy;
                if d2 > INNER_R * INNER_R && d2 < STARLESS_R * STARLESS_R {
                    r.draw_pixel(Point::new(x, y), false);
                }
            }
        }
    }

    /// The cat's soul: Rule 30 on a ring of 64 cells, starting from the
    /// pool's bits, woven a row at a time down the glass and then on up
    /// it. A pool never stirred starts from one cell, the classic pattern.
    fn draw_soul(&self, r: &mut Renderer) {
        const ROWS: i32 = (2 * INNER_R + SOUL_CELL) / SOUL_CELL;
        let grown = (self.view_s * SOUL_ROWS_PER_SEC) as i32 + 1;
        let first = (grown - ROWS).max(0);
        let (x0, top) = (CX - 32 * SOUL_CELL, CY - INNER_R);
        let mut row = if self.pool == 0 { 1 << 32 } else { self.pool };
        for n in 0..grown {
            if n >= first {
                let y = top + (n - first) * SOUL_CELL;
                for i in 0..64 {
                    if row >> (63 - i) & 1 != 0 {
                        let x = x0 + i * SOUL_CELL;
                        for (dx, dy) in [(0, 0), (1, 0), (0, 1), (1, 1)] {
                            if dx < SOUL_CELL && dy < SOUL_CELL {
                                put_inside(r, Point::new(x + dx, y + dy));
                            }
                        }
                    }
                }
            }
            row = rule30(row);
        }
        self.draw_rim_fog(r, MIST_REACH, MIST_DENSITY, 0.15, 1.5, MIST_SEED);
    }

    /// The pool's 64 bits falling into place, ringed by the dice rolling
    /// on from the game's.
    fn draw_pool(&self, r: &mut Renderer) {
        let s = self.view_s;
        // 23 px across, centred on the ball's middle pixel.
        let (gx, gy) = (CX - 11, CY - 11);
        for i in 0..64u32 {
            let delay = (mix(i, 77) % 100) as f32 / 100.0 * (POOL_FALL_SECS - 0.4);
            let u = (s - delay) / 0.4;
            if u < 0.0 {
                continue;
            }
            let (cx, cy) = (gx + (i % 8) as i32 * 3, gy + (i / 8) as i32 * 3);
            let from = CY - INNER_R + 2;
            let y = from + ((cy - from) as f32 * ease(u)) as i32;
            if self.pool >> (63 - i) & 1 != 0 {
                r.draw_rect(Point::new(cx, y), Size::new(2, 2), true);
            } else {
                r.draw_pixel(Point::new(cx, y), true);
            }
        }
        // The dice, once the pool has settled, turning slowly.
        if s < POOL_FALL_SECS {
            return;
        }
        let spin = (s - POOL_FALL_SECS) * 0.4;
        let ring = (INNER_R - 3) as f32;
        for i in 0..32u32 {
            let a = 2.0 * PI * i as f32 / 32.0 + spin;
            let (x, y) = (CX as f32 + ring * a.sin(), CY as f32 - ring * a.cos());
            // Rounding down centres a 2 px square; a dot goes to the
            // nearest pixel.
            if self.dice >> (31 - i) & 1 != 0 {
                r.draw_rect(at((x, y)), Size::new(2, 2), true);
            } else {
                r.draw_pixel(at((x + 0.5, y + 0.5)), true);
            }
        }
    }

    /// Drifting fog over the glass, `amount` 0 (none) to 1 (thick).
    fn draw_fog(&self, ctx: &GameContext, r: &mut Renderer, amount: f32) {
        if amount <= 0.0 {
            return;
        }
        let pool = ctx.spirit.pool;
        let seed = (pool ^ (pool >> 32)) as u32;
        let t16 = (self.t * 16.0) as i32;
        let (o1x, o1y) = (t16 * 7, t16 * 2);
        let (o2x, o2y) = (-t16 * 10, t16 * 5);
        let lim = (BALL_R - 1) * (BALL_R - 1);
        for dy in -BALL_R..=BALL_R {
            for dx in -BALL_R..=BALL_R {
                if dx * dx + dy * dy > lim {
                    continue;
                }
                let (x, y) = (CX + dx, CY + dy);
                let n1 = value_noise(x * 16 + o1x, y * 16 + o1y, 3, seed);
                let n2 = value_noise(x * 16 + o2x, y * 16 + o2y, 2, seed ^ 0x5bd1_e995);
                if dither::lit(x, y, fog_level((n1 * 2 + n2) / 3, amount)) {
                    r.draw_pixel(Point::new(x, y), true);
                }
            }
        }
    }

    fn draw_inside(&self, ctx: &GameContext, r: &mut Renderer) {
        let rest = self.view.wisps();
        let over = match self.fog {
            Some(f) if f.s < CLOUD_SECS => f.s / CLOUD_SECS,
            Some(f) => 1.0 - (1.0 - rest) * ((f.s - CLOUD_SECS) / PART_SECS).min(1.0),
            None => 0.0,
        };
        // A vision has fog swirling behind it; fog coming or going covers
        // everything.
        self.draw_fog(ctx, r, rest);
        self.draw_view(ctx, r);
        if over > rest {
            self.draw_fog(ctx, r, over);
        }
    }

    fn draw_glass(&self, r: &mut Renderer) {
        r.draw_circle_outline(Point::new(CX, CY), BALL_R);
        // A glint, up on the left.
        for h in [20.4, 20.9, 21.4] {
            r.draw_pixel(at(rim(h, BALL_R as f32 - 3.0)), true);
        }
        r.draw_pixel(at(rim(22.2, BALL_R as f32 - 3.0)), true);
    }
}

impl Default for CrystalBallScene {
    fn default() -> Self {
        Self::new()
    }
}

impl Scene for CrystalBallScene {
    fn enter(&mut self, ctx: &mut GameContext) {
        // From a copy of the game's dice, so looking doesn't shift them.
        let mut peek = ctx.rng;
        self.rng = child_seed(&mut peek).max(1);
        self.shooting = None;
        self.next_shooting = 1.5;
        // It opens foggy, and clears onto the first view of a fresh deck.
        self.open(ctx, View::Clear);
        self.dealt = self.deck.len() as u8;
        let first = self.deal();
        self.fog = Some(Fog { to: first, s: 0.0 });
    }

    fn update(&mut self, ctx: &mut GameContext, buttons: &mut Buttons, dt: f32) -> Option<SceneId> {
        self.t = (self.t + dt) % 3600.0;
        if buttons.was_just_pressed(Button::B) {
            return Some(ctx.last_main_scene);
        }

        match &mut self.shooting {
            Some(s) => {
                s.update(dt);
                if !s.is_active() {
                    self.shooting = None;
                }
            }
            None => {
                self.next_shooting -= dt;
                if self.next_shooting <= 0.0 {
                    self.shooting = Some(ShootingStarEvent::random(&mut self.rng));
                    self.next_shooting = 3.0 + 6.0 * rand_f32(&mut self.rng);
                }
            }
        }

        // The fog: rolling in over the old view, then parting onto the new.
        if let Some(mut f) = self.fog {
            let was = f.s;
            f.s += dt;
            if was < CLOUD_SECS && f.s >= CLOUD_SECS {
                self.open(ctx, f.to);
            }
            self.fog = (f.s < CLOUD_SECS + PART_SECS).then_some(f);
        }

        self.view_s += dt;
        match self.view {
            View::Feelings => self.update_feelings(ctx, dt),
            View::Hash => self.crunch(ctx),
            View::Pool => {
                let due = ((self.view_s - POOL_FALL_SECS).max(0.0) / ROLL_SECS) as u32;
                while self.rolled < due {
                    xorshift32(&mut self.dice);
                    self.rolled += 1;
                }
            }
            View::Eyes => self.update_eyes(dt),
            View::Mind => self.web.update(ctx, &mut self.rng, dt),
            View::Clear | View::Board | View::Soul | View::Future => {}
        }

        // Now and then the fog comes by itself; A, Menu 2, Left or Right
        // brings it now. Either way it clears onto the next view dealt.
        if self.fog.is_none() && self.view != View::Clear {
            let early = [Button::A, Button::Menu2, Button::Left, Button::Right]
                .into_iter()
                .any(|b| buttons.was_just_pressed(b));
            if early || self.view_s >= self.view_secs() {
                let next = self.deal();
                self.fog_to(next);
            }
        }
        None
    }

    fn draw(&self, ctx: &GameContext, renderer: &mut Renderer, _dt_ms: u64) {
        self.draw_night(ctx, renderer);
        renderer.draw_circle_filled_color(Point::new(CX, CY), BALL_R, false);
        self.draw_inside(ctx, renderer);
        self.draw_petals(ctx, renderer);
        self.draw_glass(renderer);
    }
}

/// A memory for the board: last night's dream if there was one lately,
/// else one it keeps, the stronger the likelier (coming home, always
/// there, a little less).
fn memory_icon(ctx: &GameContext, rng: &mut u32) -> BubbleIcon {
    let mo = &ctx.spirit.moments;
    if let Some(icon) = mo.dreamt_within(ctx.spirit.clock.secs(), DREAM_FRESH_SECS) {
        return icon;
    }
    let weight = |m: &Moment| 1.0 + m.strength as f32 * if m.kind.lifelong() { 0.4 } else { 1.0 };
    let total: f32 = mo.ring.iter().map(weight).sum();
    let mut x = rand_f32(rng) * total;
    for m in mo.ring.iter() {
        x -= weight(m);
        if x <= 0.0 {
            return m.kind.icon();
        }
    }
    mo.ring.last().map(|m| m.kind.icon()).unwrap_or(BubbleIcon::Heart)
}

/// One tile of the board: its third of the memory's picture, each pixel
/// a 2×2 block, with a dotted edge while the board is in pieces.
fn draw_tile(r: &mut Renderer, icon: BubbleIcon, tile: u8, x: i32, y: i32, edged: bool) {
    r.fill_rect_off(Point::new(x, y), Size::new(TILE as u32, TILE as u32));
    let data = icon.data();
    let stride = (BUBBLE_W as usize + 7) / 8;
    let (tx, ty) = ((tile % 3) as usize * 3, (tile / 3) as usize * 3);
    for j in 0..3 {
        for i in 0..3 {
            let (px, py) = (tx + i, ty + j);
            let on = data.get(py * stride + px / 8).is_some_and(|b| b >> (7 - px % 8) & 1 != 0);
            if on {
                r.draw_rect(Point::new(x + 1 + 3 * i as i32, y + 1 + 3 * j as i32), Size::new(2, 2), true);
            }
        }
    }
    if edged {
        dither::pattern_line(r, Point::new(x, y), Point::new(x + TILE - 1, y), 1, 1);
        dither::pattern_line(r, Point::new(x, y), Point::new(x, y + TILE - 1), 1, 1);
    }
}

/// `icon` about `mid`, in a clearing, `level` (0..16) of it come up.
fn draw_thought(r: &mut Renderer, icon: BubbleIcon, mid: Point, level: u8) {
    let (w, h) = (BUBBLE_W as i32, BUBBLE_H as i32);
    let stride = (w as usize + 7) / 8;
    let data = icon.data();
    for j in -1..=h {
        for i in -1..=w {
            let p = Point::new(mid.x - w / 2 + i, mid.y - h / 2 + j);
            if !inside(p) || !dither::lit(p.x, p.y, level) {
                continue;
            }
            let on = (0..w).contains(&i)
                && (0..h).contains(&j)
                && data.get(j as usize * stride + i as usize / 8).is_some_and(|b| b >> (7 - i % 8) & 1 != 0);
            r.draw_pixel(p, on);
        }
    }
}

/// The point at `hour` round the ball (midnight at the top, clockwise),
/// `radius` out.
fn rim(hour: f32, radius: f32) -> (f32, f32) {
    let a = 2.0 * PI * hour / 24.0;
    (CX as f32 + radius * a.sin(), CY as f32 - radius * a.cos())
}

/// Where its feeling sits inside the ball: pleasant to the right, keyed up
/// towards the top.
fn felt_point(ctx: &GameContext) -> (f32, f32) {
    let (mut dx, mut dy) = (mood::valence(ctx) * MAP_R, -(mood::arousal(ctx) - 0.5) * 2.0 * MAP_R);
    let lim = (INNER_R - 4) as f32;
    let d = (dx * dx + dy * dy).sqrt();
    if d > lim {
        dx *= lim / d;
        dy *= lim / d;
    }
    (CX as f32 + dx, CY as f32 + dy)
}

/// The light on its way in to `target`, `u` 0..1 of the way: from near the
/// glass, spiralling round and slowing as it arrives.
fn orbit(target: (f32, f32), u: f32) -> (f32, f32) {
    let (dx, dy) = (target.0 - CX as f32, target.1 - CY as f32);
    let rt = (dx * dx + dy * dy).sqrt();
    let th = dy.atan2(dx);
    let u = u.clamp(0.0, 1.0);
    let e = 1.0 - (1.0 - u) * (1.0 - u) * (1.0 - u);
    let start = (INNER_R - 3) as f32;
    let radius = start + (rt - start) * e;
    let a = th - (1.0 - e) * ORBIT_TURNS * 2.0 * PI;
    (CX as f32 + radius * a.cos(), CY as f32 + radius * a.sin())
}

/// The next row of Rule 30 on a ring (each cell from itself and its
/// neighbours: left XOR (self OR right); cell 0 is the top bit).
fn rule30(row: u64) -> u64 {
    row.rotate_right(1) ^ (row | row.rotate_left(1))
}

fn at(p: (f32, f32)) -> Point {
    Point::new(p.0 as i32, p.1 as i32)
}

/// Whether `p` is inside the glass, where pictures keep to.
fn inside(p: Point) -> bool {
    let (dx, dy) = (p.x - CX, p.y - CY);
    dx * dx + dy * dy <= INNER_R * INNER_R
}

fn put_inside(r: &mut Renderer, p: Point) {
    if inside(p) {
        r.draw_pixel(p, true);
    }
}

/// `sprite` (frame `frame`, turned round if `mirror`) at (`x`, `y`), only
/// what falls inside the glass: its fill mask, if it has one, clears
/// behind it as `draw_sprite` does.
fn sprite_inside(r: &mut Renderer, sprite: &Sprite, frame: usize, x: i32, y: i32, mirror: bool) {
    let (w, h) = (sprite.width as usize, sprite.height as usize);
    let stride = (w + 7) / 8;
    let data = sprite.frames[frame.min(sprite.frames.len() - 1)];
    let fill = sprite.fill_frames.map(|f| f[frame.min(f.len() - 1)]);
    let bit = |d: &[u8], i: usize, j: usize| d.get(j * stride + i / 8).is_some_and(|b| b >> (7 - i % 8) & 1 != 0);
    for j in 0..h {
        for i in 0..w {
            let p = Point::new(x + i as i32, y + j as i32);
            if !inside(p) {
                continue;
            }
            let si = if mirror { w - 1 - i } else { i };
            if bit(data, si, j) {
                r.draw_pixel(p, true);
            } else if fill.is_some_and(|f| bit(f, si, j)) {
                r.draw_pixel(p, false);
            }
        }
    }
}

/// A sparkle: a dot, or a plus with arms `arm` long.
fn plus(r: &mut Renderer, x: i32, y: i32, arm: i32) {
    put_inside(r, Point::new(x, y));
    for k in 1..=arm {
        put_inside(r, Point::new(x + k, y));
        put_inside(r, Point::new(x - k, y));
        put_inside(r, Point::new(x, y + k));
        put_inside(r, Point::new(x, y - k));
    }
}

/// Somewhere in the glass, `margin` in from its edge, picked by `h`;
/// `None` if a few picks all miss.
fn spot_in(h: u32, margin: i32) -> Option<(i32, i32)> {
    let lim = INNER_R - margin;
    let span = 2 * lim as u32 + 1;
    (0..4).find_map(|k| {
        let g = mix(h, k);
        let (dx, dy) = ((g % span) as i32 - lim, ((g >> 8) % span) as i32 - lim);
        (dx * dx + dy * dy <= lim * lim).then_some((CX + dx, CY + dy))
    })
}

/// How lit fog is (a dither level) where the noise is `n`, for fog
/// `amount` 0 (none) to 1 (thick). The noise is stretched so there are
/// clear patches and thick ones, and fog shows where it's above a line
/// that falls as the amount rises, with a soft dithered edge.
fn fog_level(n: i32, amount: f32) -> u8 {
    let n = (128 + (n - 128) * 3).clamp(0, 255);
    let thr = ((1.0 - amount.clamp(0.0, 1.0)) * 300.0) as i32 - 30;
    (8 + (n - thr) * 16 / 48).clamp(0, 16) as u8
}

/// A bubble about (`x`, `y`): a round ring 4 pixels across, or a tiny
/// square one 3 across.
fn bubble(r: &mut Renderer, x: f32, y: f32, big: bool) {
    let (x, y) = (x as i32, y as i32);
    let (w, corners) = if big { (4, false) } else { (3, true) };
    for j in 0..w {
        for k in 0..w {
            let edge = j == 0 || k == 0 || j == w - 1 || k == w - 1;
            let corner = (j == 0 || j == w - 1) && (k == 0 || k == w - 1);
            if edge && (corners || !corner) {
                put_inside(r, Point::new(x - 1 + j, y - 1 + k));
            }
        }
    }
}

/// Smooth in and out, 0..1.
fn ease(u: f32) -> f32 {
    let u = u.clamp(0.0, 1.0);
    u * u * (3.0 - 2.0 * u)
}

/// A well-stirred hash of two numbers.
fn mix(a: u32, b: u32) -> u32 {
    let mut h = a.wrapping_mul(0x9E37_79B1) ^ b.wrapping_mul(0x85EB_CA77) ^ 0x27d4_eb2f;
    h ^= h >> 15;
    h = h.wrapping_mul(0x2C1B_3C6D);
    h ^ (h >> 12)
}

/// Smooth value noise, 0..=255, at (`x`, `y`) in sixteenths of a pixel,
/// over cells 2^`shift` pixels across.
fn value_noise(x: i32, y: i32, shift: u32, seed: u32) -> i32 {
    let cell = 16 << shift;
    let (ix, iy) = (x.div_euclid(cell), y.div_euclid(cell));
    let smooth = |f: i32| f * f * (768 - 2 * f) / 65536;
    let sx = smooth(x.rem_euclid(cell) * 256 / cell);
    let sy = smooth(y.rem_euclid(cell) * 256 / cell);
    let at = |i: i32, j: i32| (mix(i as u32 ^ seed, j as u32) & 0xFF) as i32;
    let top = at(ix, iy) + (at(ix + 1, iy) - at(ix, iy)) * sx / 256;
    let bottom = at(ix, iy + 1) + (at(ix + 1, iy + 1) - at(ix, iy + 1)) * sx / 256;
    top + (bottom - top) * sy / 256
}
