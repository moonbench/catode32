//! A small brain: a handful of neurons that come to stand for the kinds of
//! moment this cat's life is made of.
//!
//! Nothing is logged. **Senses** ([`super::senses`]) light up as things
//! happen and fade over minutes, so what goes together (dressed up, *then*
//! outside, *then* loved on) overlaps. **Cells** each hold a few weighted
//! links to senses, wired at random from the genome to begin with. When
//! something matters to the cat (it's cared for, startled, sees something
//! new), the cell that fits best strengthens its links to what's lit,
//! loosens the rest, and takes on some of how the cat feels: neurons that
//! fire together wire together. What a cell ends up meaning is never
//! written down anywhere, and is usually a bit muddled.
//!
//! It runs backwards too. A cell that fires faintly lights everything it's
//! linked to (its **echo**), so part of a familiar moment brings back the
//! rest, and one thought can set off another. Echoes travel: each tick a
//! cell passes a weaker one on from what reaches it to all it's linked to,
//! whether it fires or not, so a thought ripples outward and dies away.
//! Noise from the cat's dice sets cells off by themselves: stray thoughts.
//! A cell that has just fired is tired for a while, so thoughts wander
//! instead of going round, and every firing hushes the whole brain a
//! little, so more cells don't mean more thoughts.
//!
//! There are two kinds of cell. The first [`KEPT`] are its long-term
//! memory, and the only ones saved. The [`YOUNG`] rest are short-term:
//! offshoots of the kept ones to begin with, taken over by whatever is new,
//! and fading in days. A kept cell is never given up for a new moment.
//!
//! Asleep, the senses are shut and nothing new is learned, but cells still
//! fire, and firing then firms them up a little. It's also when a young
//! cell that has come to matter more than a kept one takes its place
//! ([`Brain::settle`]); the old one is young again, and fades unless life
//! brings it back.
//!
//! What's always there stops being noticed: a sense counts for less the
//! more of the time it's lit.
//!
//! What's on its mind sways it a little ([`pull`]): thoughts that feel good
//! draw it toward what they're of (a kind of thing to do, place to go or
//! toy to play with), bad ones put it off, and either colours its mood.
//! Now and then a hard-firing thought is stirred into its dice
//! (`entropy::Source::Spark`), so what it has lived through shapes chance too.
//!
//! A thought sometimes shows: rarely, a bubble over the idling cat's head
//! ([`muse`]), or a dream of nothing in particular ([`stray_dream`]).
//!
//! The kept cells are saved, rounded (`save_v1`, `pet::SPIRIT_BRAIN`). All
//! of them are also noted in RTC RAM every few seconds ([`note`]), so the
//! young ones outlast a reset or hibernation, though not a flat battery.
//! The senses, echoes and averages are RAM only.

use crate::context::GameContext;
use crate::rand::{child_seed, rand_bool, rand_f32, xorshift32};
use crate::ui::bubble::BubbleIcon;

use super::senses::{self, Sense, SENSES};

/// Long-term cells, first in [`Brain::cells`]: the saved ones.
pub const KEPT: usize = 10;
/// Short-term cells, after them.
pub const YOUNG: usize = 22;
pub const CELLS: usize = KEPT + YOUNG;
pub const LINKS: usize = 5;

/// Real seconds between ticks. The fading rates below are per tick.
pub const TICK_SECS: f32 = 5.0;
/// Senses halve in 8 minutes.
const TRACE_KEEP: f32 = 0.992_805;
/// Firing and echoes halve in a minute.
const ACT_KEEP: f32 = 0.943_874;
/// What matters goes on mattering: halves in 2 minutes.
const SALIENCE_KEEP: f32 = 0.971_532;
/// Tiredness halves in 3 minutes.
const TIRED_KEEP: f32 = 0.980_926;
/// How common a sense is, averaged over about a day.
const USUAL_RATE: f32 = 0.000_04;
/// How far the commonest sense is tuned out.
const TUNED_OUT: f32 = 0.8;

/// Drive a cell needs to fire, and how many can at once.
const FIRES_AT: f32 = 0.3;
const FIRING_AT_ONCE: usize = 2;
/// How much an echo drives cells, next to the real thing.
const ECHO_DRIVE: f32 = 0.35;
/// How much of an echo a cell passes on. Below 1, so it always dies away.
const SPREAD: f32 = 0.6;
/// Most that noise adds, awake and asleep (with nothing else to go on).
const NOISE_AWAKE: f32 = 0.2;
const NOISE_ASLEEP: f32 = 0.45;
/// Tiredness from firing.
const TIRES: f32 = 0.5;
/// How much each firing hushes every cell. Fades like firing does.
const HUSHES: f32 = 0.05;

/// Below this nothing matters enough to learn from.
const LEARNS_ABOVE: f32 = 0.1;
/// Learning per tick at full salience: one petting closes roughly a third
/// of the gap.
const LEARN_RATE: f32 = 0.012;
/// Loosening what isn't there is slower.
const UNLEARN: f32 = 0.5;
/// A link weaker than this lets go and finds something else.
const LETS_GO: f32 = 0.08;
const NEW_LINK: f32 = 0.3;
/// Fit below which a moment is new, and gets a cell of its own...
const FITS: f32 = 0.7;
/// How bright a sense is once it counts as there at all.
const THERE: f32 = 0.35;
/// ...if there's one weaker than this to give up.
const SPARE_BELOW: f32 = 0.5;
/// Firming up from one firing asleep.
const REPLAY: f32 = 0.0004;
/// Cells halve in strength in about a month of days.
const DAILY: f32 = 0.977;
/// Young ones in about 3.
const DAILY_YOUNG: f32 = 0.794;
/// How much stronger than a kept cell a young one must be to replace it.
const OUTDOES: f32 = 0.1;

/// Most the brain takes off (or adds to) a behaviour's priority, as a share.
const BEHAVIOR_LEAN: f32 = 0.15;
/// Most it adds to where the mood is heading.
const MOOD_PULL: f32 = 0.12;
/// Firing x weight x feeling, three fractions, comes out small: this makes
/// one strong thought a clear pull, but only rarely the most there is.
const PULL_GAIN: f32 = 1.5;
/// A cell driven this hard has sparked, and the least real seconds between
/// sparks stirred into the dice.
const SPARKS_AT: f32 = 0.45;
const SPARK_REST_SECS: f32 = 600.0;

/// Clock seconds between musings the player sees, and the chance that an
/// idle is one for musing at all.
const MUSE_GAP_SECS: u32 = 3600;
const MUSE_CHANCE: f32 = 0.35;
/// Chance of a stray dream when no memory comes.
const STRAY_DREAM_CHANCE: f32 = 0.2;
/// A cell stronger than this stands for something it has lived; weaker, it's
/// mostly the wiring it was born with, not worth showing.
pub const SETTLED: f32 = 0.2;

/// No sense: a link that never took (or that a save couldn't name).
pub const NO_SENSE: u8 = u8::MAX;

/// Bytes in a packed cell ([`Cell::pack`]).
pub const PACKED: usize = LINKS + 1;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Cell {
    /// What it's linked to, by sense id, and how strongly (0..1).
    pub to: [u8; LINKS],
    pub weight: [f32; LINKS],
    /// How such moments feel, -1..1.
    pub feeling: f32,
    /// How established it is, 0..1.
    pub strength: f32,
}

impl Cell {
    pub const fn new() -> Self {
        Self { to: [NO_SENSE; LINKS], weight: [0.0; LINKS], feeling: 0.0, strength: 0.0 }
    }

    pub fn links(&self) -> impl Iterator<Item = (Sense, f32)> + '_ {
        self.to.iter().zip(self.weight).filter_map(|(&id, w)| Some((Sense::from_id(id)?, w)))
    }

    /// Rounded to six bytes: five links `[sense id: low 6 bits, weight: high
    /// 2]` and `[feeling: low 4 bits, 7 being neutral; strength: high 4]`.
    /// The save's format: never change it.
    pub fn pack(&self) -> [u8; PACKED] {
        let level = |v: f32, top: u8| (v.clamp(0.0, 1.0) * top as f32 + 0.5) as u8;
        let mut out = [0; PACKED];
        for (b, (&to, &weight)) in out.iter_mut().zip(self.to.iter().zip(&self.weight)) {
            // 63 is no sense: a link that never took.
            *b = to.min(63) | level(weight, 3) << 6;
        }
        out[LINKS] = level((self.feeling + 1.0) / 2.0, 14) | level(self.strength, 15) << 4;
        out
    }

    pub fn unpack(from: &[u8; PACKED]) -> Self {
        let mut c = Self::new();
        for k in 0..LINKS {
            let id = from[k] & 63;
            // One this firmware doesn't know, or a repeat, is an empty
            // link: it finds something else in time.
            if Sense::from_id(id).is_some() && !c.to.contains(&id) {
                c.to[k] = id;
                c.weight[k] = (from[k] >> 6) as f32 / 3.0;
            }
        }
        c.feeling = ((from[LINKS] & 15) as f32 / 7.0 - 1.0).min(1.0);
        c.strength = (from[LINKS] >> 4) as f32 / 15.0;
        c
    }

    /// For the log: what it's linked to, strongest or not, and how it feels.
    fn show(&self) -> impl core::fmt::Display + '_ {
        crate::log::Show(move |f| {
            for (i, (s, w)) in self.links().enumerate() {
                write!(f, "{}{} {:.2}", if i > 0 { ", " } else { "" }, s.label(), w)?;
            }
            write!(f, "; feels {:+.2}, strength {:.2}", self.feeling, self.strength)
        })
    }

    /// A picture of something it's linked to, the stronger the link the
    /// likelier, but not `except`.
    pub fn picture(&self, except: Option<BubbleIcon>, rng: &mut u32) -> Option<BubbleIcon> {
        let links = || self.links().filter_map(|(s, w)| Some((s.icon()?, w))).filter(|&(i, _)| Some(i) != except);
        let mut x = rand_f32(rng) * links().map(|l| l.1).sum::<f32>();
        let mut pick = None;
        for (icon, w) in links() {
            pick = Some(icon);
            x -= w;
            if x <= 0.0 {
                break;
            }
        }
        pick
    }

    /// Share of what it's linked to that's lit in `input`, 0..1.
    fn overlap(&self, input: &[f32; SENSES]) -> f32 {
        let (mut lit, mut all) = (0.0, 0.2);
        for (s, w) in self.links() {
            lit += w * input[s as usize];
            all += w;
        }
        lit / all
    }

    /// How familiar `input` is to it, 0..1: how much of what it's linked to
    /// is there at all, however brightly. (Judged by brightness, a moment
    /// it knows by heart but is used to would keep looking new.)
    fn fit(&self, input: &[f32; SENSES]) -> f32 {
        let (mut there, mut all) = (0.0, 0.01);
        for (s, w) in self.links() {
            there += w * (input[s as usize] / THERE).min(1.0);
            all += w;
        }
        there / all
    }

    /// Link `k` to one of the lit senses it isn't linked to yet, the
    /// brighter the likelier. Leaves it alone if there's nothing.
    fn relink(&mut self, k: usize, input: &[f32; SENSES], rng: &mut u32) {
        let pull = |cell: &Self, i: usize| {
            let x = input[i];
            if x < 0.15 || cell.to.contains(&(i as u8)) { 0.0 } else { x * x }
        };
        let total: f32 = (0..SENSES).map(|i| pull(self, i)).sum();
        if total <= 0.0 {
            return;
        }
        let mut r = rand_f32(rng) * total;
        let mut pick = None;
        for i in 0..SENSES {
            let p = pull(self, i);
            if p > 0.0 {
                pick = Some(i);
                r -= p;
                if r <= 0.0 {
                    break;
                }
            }
        }
        if let Some(i) = pick {
            self.to[k] = i as u8;
            self.weight[k] = NEW_LINK;
        }
    }
}

#[derive(Clone, Debug)]
pub struct Brain {
    /// The kept ones (saved), then the young.
    pub cells: [Cell; CELLS],
    /// False until wired (from the genome) or loaded.
    pub ready: bool,
    /// The young cells are there too (a save only brings the kept ones).
    sprouted: bool,
    /// What's lit, 0..1.
    pub lit: [f32; SENSES],
    /// What the firing cells bring to mind, 0..1.
    pub echo: [f32; SENSES],
    /// How much of the time each sense is lit.
    usual: [f32; SENSES],
    /// How strongly each cell is firing, 0..1.
    pub firing: [f32; CELLS],
    tired: [f32; CELLS],
    /// How hushed it all is by what has just fired.
    hush: f32,
    /// How much now matters.
    pub salience: f32,
    /// Something new began to matter: find the cell for it.
    noticed: bool,
    /// The cell learning from what matters now.
    pub learner: Option<u8>,
    /// The learner was just started afresh, for the log.
    fresh: bool,
    /// Excitement or alarm at the last tick, to notice it jump.
    stirred: f32,
    /// What it's up to, which minigame is on, and being away on a trip.
    doing: Option<Sense>,
    game: Option<Sense>,
    away: bool,
    /// Real seconds until a spark may stir the dice again.
    spark_rest: f32,
    /// Clock seconds when the player last saw it muse.
    mused_at: Option<u32>,
    acc: f32,
}

impl Brain {
    pub const fn new() -> Self {
        Self {
            cells: [Cell::new(); CELLS],
            ready: false,
            sprouted: false,
            lit: [0.0; SENSES],
            echo: [0.0; SENSES],
            usual: [0.0; SENSES],
            firing: [0.0; CELLS],
            tired: [0.0; CELLS],
            hush: 0.0,
            salience: 0.0,
            noticed: false,
            learner: None,
            fresh: false,
            stirred: 0.0,
            doing: None,
            game: None,
            away: false,
            spark_rest: SPARK_REST_SECS,
            mused_at: None,
            acc: 0.0,
        }
    }

    /// The wiring it was born with: weak links to anything at all.
    pub fn grow(&mut self, seed: u64) {
        let mut mix = (seed ^ (seed >> 32)) as u32 ^ 0xB4A1_4CE5;
        let mut rng = child_seed(&mut mix);
        for cell in self.cells[..KEPT].iter_mut() {
            *cell = Cell::new();
            for k in 0..LINKS {
                let id = loop {
                    let id = (xorshift32(&mut rng) % SENSES as u32) as u8;
                    if !cell.to.contains(&id) {
                        break id;
                    }
                };
                cell.to[k] = id;
                cell.weight[k] = 0.15 + 0.3 * rand_f32(&mut rng);
            }
            cell.strength = 0.05 + 0.1 * rand_f32(&mut rng);
        }
        self.sprout(&mut rng);
        self.wake();
    }

    /// Grow the young cells out of the kept ones: each starts with two of
    /// one's links and three to anything at all, weak and with no feelings
    /// about it.
    fn sprout(&mut self, rng: &mut u32) {
        let (kept, young) = self.cells.split_at_mut(KEPT);
        for cell in young {
            *cell = Cell::new();
            let from = &kept[xorshift32(rng) as usize % KEPT];
            let first = xorshift32(rng) as usize % LINKS;
            for k in 0..LINKS {
                let mut id = if k < 2 { from.to[(first + k) % LINKS] } else { NO_SENSE };
                while id == NO_SENSE || cell.to.contains(&id) {
                    id = (xorshift32(rng) % SENSES as u32) as u8;
                }
                cell.to[k] = id;
                cell.weight[k] = 0.15 + 0.3 * rand_f32(rng);
            }
            cell.strength = 0.05 * rand_f32(rng);
        }
        self.sprouted = true;
    }

    /// Wired: ready to run, with a first guess at what's common.
    pub fn wake(&mut self) {
        for (i, u) in self.usual.iter_mut().enumerate() {
            *u = Sense::from_id(i as u8).map_or(0.0, Sense::usual);
        }
        self.ready = true;
    }

    pub fn light(&mut self, s: Sense) {
        self.lit[s as usize] = 1.0;
    }

    /// Something that matters just happened, by `amount` (0..1).
    pub fn matters(&mut self, amount: f32) {
        if amount >= LEARNS_ABOVE {
            self.salience = self.salience.max(amount.min(1.0));
            self.noticed = true;
        }
    }

    /// `days` went by.
    pub fn fade(&mut self, days: u32) {
        for _ in 0..days.min(400) {
            for (i, c) in self.cells.iter_mut().enumerate() {
                c.strength *= if i < KEPT { DAILY } else { DAILY_YOUNG };
            }
        }
    }

    /// Asleep: if a young cell has come to matter clearly more than the
    /// weakest kept one, they change places. Returns the kept place it took.
    pub fn settle(&mut self) -> Option<usize> {
        let strength = |i: &usize| self.cells[*i].strength;
        let old = (0..KEPT).min_by(|a, b| strength(a).total_cmp(&strength(b)))?;
        let new = (KEPT..CELLS).max_by(|a, b| strength(a).total_cmp(&strength(b)))?;
        if strength(&new) < SETTLED || strength(&new) < strength(&old) + OUTDOES {
            return None;
        }
        self.cells.swap(old, new);
        self.firing.swap(old, new);
        self.tired.swap(old, new);
        self.learner = self.learner.map(|l| match l as usize {
            l if l == old => new as u8,
            l if l == new => old as u8,
            _ => l,
        });
        Some(old)
    }

    /// The cell firing hardest, if any still is.
    pub fn thought(&self) -> Option<usize> {
        let (i, f) = self.firing.iter().copied().enumerate().fold((0, 0.0), |b, x| if x.1 > b.1 { x } else { b });
        (f > 0.2).then_some(i)
    }

    /// How far what's on its mind draws it to `s`, or puts it off: -1..1.
    pub fn pull(&self, s: Sense) -> f32 {
        let mut sum = 0.0;
        for (c, f) in self.cells.iter().zip(self.firing) {
            for (t, w) in c.links() {
                if t == s {
                    sum += f * w * c.feeling;
                }
            }
        }
        (PULL_GAIN * sum).clamp(-1.0, 1.0)
    }

    /// How what's on its mind feels, -1..1.
    pub fn colour(&self) -> f32 {
        let (mut felt, mut all) = (0.0, 1.0f32);
        for (c, f) in self.cells.iter().zip(self.firing) {
            felt += f * c.feeling;
            all += f;
        }
        felt / all
    }

    /// The cell for a moment that looks like `input`: the best fit, or a
    /// barely used young one started afresh on it.
    fn cell_for(&mut self, input: &[f32; SENSES], rng: &mut u32) -> usize {
        let mut best = (0, -1.0);
        let mut weakest = KEPT;
        for (i, c) in self.cells.iter().enumerate() {
            let fit = c.fit(input);
            if fit > best.1 {
                best = (i, fit);
            }
            if i >= KEPT && c.strength < self.cells[weakest].strength {
                weakest = i;
            }
        }
        if best.1 >= FITS || self.cells[weakest].strength >= SPARE_BELOW {
            return best.0;
        }
        let c = &mut self.cells[weakest];
        *c = Cell::new();
        c.strength = 0.1;
        for k in 0..LINKS {
            c.relink(k, input, rng);
        }
        self.fresh = true;
        weakest
    }

    fn learn(&mut self, input: &[f32; SENSES], felt: f32, rng: &mut u32) {
        if self.salience < LEARNS_ABOVE {
            self.learner = None;
            return;
        }
        if core::mem::take(&mut self.noticed) || self.learner.is_none() {
            self.learner = Some(self.cell_for(input, rng) as u8);
        }
        let Some(i) = self.learner else { return };
        let rate = LEARN_RATE * self.salience;
        let c = &mut self.cells[i as usize];
        for k in 0..LINKS {
            let x = input.get(c.to[k] as usize).copied().unwrap_or(0.0);
            let w = &mut c.weight[k];
            *w += rate * (x * (1.0 - *w) - UNLEARN * (1.0 - x) * *w);
            if *w < LETS_GO {
                c.relink(k, input, rng);
            }
        }
        c.feeling += rate * (felt - c.feeling);
        c.strength += rate * (1.0 - c.strength);
    }

    /// One [`TICK_SECS`] step. `felt` is how pleasant things are, -1..1.
    /// Returns whether a cell fired hard enough to spark.
    pub fn tick(&mut self, felt: f32, asleep: bool, rng: &mut u32) -> bool {
        let mut spark = false;
        let mut input = [0.0; SENSES];
        for i in 0..SENSES {
            if !asleep {
                self.usual[i] += USUAL_RATE * (self.lit[i] - self.usual[i]);
                let gain = Sense::from_id(i as u8).map_or(1.0, Sense::gain);
                input[i] = self.lit[i] * gain * (1.0 - TUNED_OUT * self.usual[i]);
            }
        }

        // The hardest driven fire; the rest are held down.
        let noise = if asleep { NOISE_ASLEEP } else { NOISE_AWAKE };
        let mut drive = [0.0; CELLS];
        for (i, c) in self.cells.iter().enumerate() {
            let sense = c.overlap(&input) + ECHO_DRIVE * c.overlap(&self.echo);
            drive[i] = sense * (0.5 + 0.5 * c.strength) + noise * rand_f32(rng) - self.tired[i] - self.hush;
        }
        for f in self.firing.iter_mut() {
            *f *= ACT_KEEP;
        }
        for t in self.tired.iter_mut() {
            *t *= TIRED_KEEP;
        }
        self.hush *= ACT_KEEP;
        for _ in 0..FIRING_AT_ONCE {
            let top = (0..CELLS).fold(0, |b, i| if drive[i] > drive[b] { i } else { b });
            if drive[top] < FIRES_AT {
                break;
            }
            spark |= drive[top] >= SPARKS_AT;
            self.firing[top] = (0.5 + drive[top]).min(1.0);
            self.tired[top] += TIRES;
            self.hush += HUSHES;
            drive[top] = 0.0;
            if asleep {
                let c = &mut self.cells[top];
                c.strength += REPLAY * c.strength * (1.0 - c.strength);
            }
        }

        // What comes to mind with them.
        for e in self.echo.iter_mut() {
            *e *= ACT_KEEP;
        }
        for (c, f) in self.cells.iter().zip(self.firing) {
            for (s, w) in c.links() {
                let e = &mut self.echo[s as usize];
                *e = e.max(f * w);
            }
        }
        self.pass_on();

        if !asleep {
            self.learn(&input, felt, rng);
        }
        self.salience *= SALIENCE_KEEP;
        for l in self.lit.iter_mut() {
            *l *= TRACE_KEEP;
        }
        spark
    }

    /// Echoes travel one step: each cell passes some of the strongest that
    /// reaches it on to everything it's linked to. The brightest counts, not
    /// the sum, so a step is always weaker than the last. What's always
    /// there carries little, or the season would join everything up.
    fn pass_on(&mut self) {
        let from = self.echo;
        for c in self.cells.iter() {
            let reach = c.links().map(|(s, w)| w * from[s as usize]).fold(0.0, f32::max);
            let relay = SPREAD * reach * (0.5 + 0.5 * c.strength);
            for (s, w) in c.links() {
                let i = s as usize;
                self.echo[i] = self.echo[i].max(relay * w * (1.0 - TUNED_OUT * self.usual[i]));
            }
        }
    }
}

impl Default for Brain {
    fn default() -> Self {
        Self::new()
    }
}

/// Copy the brain as it is now into `to`, to watch (the crystal ball): it
/// can be ticked on without the cat's own changing, and has nothing to
/// learn. In place: it's a couple of KB, too much to pass by value.
pub fn peek(ctx: &GameContext, to: &mut Brain) {
    to.clone_from(&ctx.spirit.brain);
    to.salience = 0.0;
    to.noticed = false;
    to.learner = None;
}

/// Note every cell in RTC RAM, for the next boot. No flash wear.
pub fn note(ctx: &GameContext) {
    let b = &ctx.spirit.brain;
    if !b.ready || !b.sprouted {
        return;
    }
    let mut cells = [[0; PACKED]; CELLS];
    for (to, c) in cells.iter_mut().zip(&b.cells) {
        *to = c.pack();
    }
    crate::platform::persist::brain_set(ctx.pet_seed, &cells);
}

/// At boot, after the save is loaded: pick the cells up as they were last
/// noted, if this is still the same cat. They're newer than the save's.
/// Without a note the kept ones carry on alone, and new young ones grow.
pub fn recall(ctx: &mut GameContext) {
    let Some(cells) = crate::platform::persist::brain_peek(ctx.pet_seed) else { return };
    let b = &mut ctx.spirit.brain;
    for (c, from) in b.cells.iter_mut().zip(&cells) {
        *c = Cell::unpack(from);
    }
    b.sprouted = true;
    b.wake();
    log!(Brain, "young cells picked up from before the reset");
}

/// Advance by `real_dt` real seconds, in [`TICK_SECS`] steps.
pub fn advance(ctx: &mut GameContext, real_dt: f32) {
    let seed = ctx.pet_seed;
    let b = &mut ctx.spirit.brain;
    if !b.ready {
        b.grow(seed);
    } else if !b.sprouted {
        let mut rng = child_seed(&mut ctx.rng);
        b.sprout(&mut rng);
    }
    b.acc += real_dt;
    while ctx.spirit.brain.acc >= TICK_SECS {
        ctx.spirit.brain.acc -= TICK_SECS;
        step(ctx);
    }
}

fn step(ctx: &mut GameContext) {
    let asleep = super::mood::asleep(ctx);
    let felt = super::mood::valence(ctx);
    // What's there right now.
    let visiting = ctx.visit.is_some();
    let place = if visiting {
        Some(Sense::Company)
    } else if ctx.spirit.brain.away {
        Some(Sense::Vacation)
    } else {
        senses::place(ctx.last_main_scene)
    };
    let around = [
        Some(senses::clothing(ctx.accessory_worn)),
        place,
        Some(senses::time_of_day(ctx.time_hours)),
        Some(senses::weather(ctx.weather)),
        Some(senses::season(ctx.season)),
        ctx.spirit.brain.doing,
        ctx.spirit.brain.game,
    ];
    let standing_out = senses::standing_out(ctx);
    let stirred = ctx.spirit.affect.excitement.max(ctx.spirit.affect.alarm);
    let interest = ctx.spirit.affect.interest;

    // One roll of the cat's dice a tick: the real world's noise that's
    // stirred into them (`entropy`) is what sets stray thoughts off.
    let mut rng = child_seed(&mut ctx.rng);
    let b = &mut ctx.spirit.brain;
    // Something new matters as it's first noticed.
    if standing_out.contains(&Some(Sense::New)) && b.lit[Sense::New as usize] < 0.5 {
        b.matters(interest);
    }
    for s in around.into_iter().chain(standing_out).flatten() {
        b.light(s);
    }
    if stirred > b.stirred + 0.15 {
        b.matters(stirred);
    }
    b.stirred = stirred;
    let learner = b.learner;
    let was = crate::log::VERBOSE.then(|| (b.firing, b.cells));
    let spark = b.tick(felt, asleep, &mut rng);
    log_learner(b, learner);
    if let Some((firing, cells)) = was {
        log_workings(b, &firing, &cells);
    }
    if asleep {
        if let Some(i) = b.settle() {
            log!(Brain, "slept on it: a young cell is kept, as cell {} ({})", i, b.cells[i].show());
        }
    }
    b.spark_rest = (b.spark_rest - TICK_SECS).max(0.0);
    if spark && b.spark_rest <= 0.0 {
        b.spark_rest = SPARK_REST_SECS;
        if let Some(i) = b.thought() {
            log!(Brain, "a thought sparks: cell {} ({})", i, b.cells[i].show());
        }
        let pattern = b.firing.map(f32::to_bits);
        super::entropy::stir(ctx, super::entropy::Source::Spark, &pattern);
    }
}

/// Log which cell started learning from what matters now. From here, not
/// `Brain::tick`: the crystal ball ticks a copy.
fn log_learner(b: &mut Brain, was: Option<u8>) {
    let fresh = core::mem::take(&mut b.fresh);
    if b.learner == was && !fresh {
        return;
    }
    if let Some(i) = b.learner {
        let how = if fresh { "starts afresh on this" } else { "is learning" };
        log!(Brain, "cell {} {}: {}", i, how, b.cells[i as usize].show());
    }
}

/// Every firing, and every link that let go for another (`detail!`).
fn log_workings(b: &Brain, firing: &[f32; CELLS], cells: &[Cell; CELLS]) {
    for (i, c) in b.cells.iter().enumerate() {
        if b.firing[i] > firing[i] {
            detail!(Brain, "cell {} fires at {:.2} ({})", i, b.firing[i], c.show());
        }
        for (k, (&to, &was)) in c.to.iter().zip(&cells[i].to).enumerate() {
            if to != was {
                let name = |id| Sense::from_id(id).map_or("nothing", Sense::label);
                detail!(Brain, "cell {} link {}: {} -> {}", i, k, name(was), name(to));
            }
        }
    }
}

/// How what's on its mind leans on behaviour `id` (priority to take off),
/// for a whole kind of behaviour at once. Combined and clamped in
/// `affect::priority_scale`.
pub fn lean(id: crate::behavior::BehaviorId, ctx: &GameContext) -> f32 {
    senses::behavior(id).map_or(0.0, |s| BEHAVIOR_LEAN * ctx.spirit.brain.pull(s))
}

/// How it colours where the mood is heading (`mood::advance`).
pub fn mood_pull(ctx: &GameContext) -> f32 {
    MOOD_PULL * ctx.spirit.brain.colour()
}

/// How far its thoughts draw it to a room, or put it off: -1..1.
pub fn room_pull(ctx: &GameContext, room: crate::scene::SceneId) -> f32 {
    senses::place(room).map_or(0.0, |s| ctx.spirit.brain.pull(s))
}

/// The same for a toy.
pub fn toy_pull(ctx: &GameContext, t: crate::context::ToyVariant) -> f32 {
    ctx.spirit.brain.pull(senses::toy(t))
}

/// A scene was opened: a room, a trip, a minigame.
pub fn on_scene(ctx: &mut GameContext, scene: crate::scene::SceneId) {
    let b = &mut ctx.spirit.brain;
    b.game = senses::game(scene);
    if let Some(s) = b.game {
        b.light(s);
    }
    if let Some(p) = senses::place(scene) {
        b.away = p == Sense::Vacation;
    }
}

/// A behaviour started.
pub fn on_behavior(ctx: &mut GameContext, id: crate::behavior::BehaviorId) {
    ctx.spirit.brain.doing = senses::behavior(id);
    if id == crate::behavior::BehaviorId::Startled {
        ctx.spirit.brain.light(Sense::Fright);
    }
}

/// The player cared for the cat (`fresh` as in `mood::on_care`).
pub fn on_care(ctx: &mut GameContext, kind: crate::care_memory::CareKind, fresh: f32) {
    let b = &mut ctx.spirit.brain;
    if let Some(s) = senses::care(kind) {
        b.light(s);
    }
    b.matters(fresh);
}

/// Whether an idle starting now is one it might muse in, where the player
/// can see: not for a while after the last, nor with something better to do.
pub fn might_muse(ctx: &mut GameContext) -> bool {
    let now = ctx.spirit.clock.secs();
    let rested = ctx.spirit.brain.mused_at.map_or(true, |t| now.saturating_sub(t) >= MUSE_GAP_SECS);
    can_show(ctx) && rested && rand_bool(&mut ctx.rng, MUSE_CHANCE)
}

fn can_show(ctx: &GameContext) -> bool {
    !ctx.screen_dark && ctx.visit.is_none() && !ctx.spirit.waiting && ctx.sickness < 2.0
}

/// What just came to mind, if anything has, as a picture to show.
pub fn muse(ctx: &mut GameContext) -> Option<BubbleIcon> {
    if !can_show(ctx) {
        return None;
    }
    let b = &mut ctx.spirit.brain;
    let c = b.thought().map(|i| b.cells[i]).filter(|c| c.strength >= SETTLED)?;
    let icon = c.picture(None, &mut ctx.rng)?;
    b.mused_at = Some(ctx.spirit.clock.secs());
    log!(Brain, "musing about {:?} (cell {:?})", icon, b.thought());
    Some(icon)
}

/// Asleep, with no memory to dream of: sometimes a picture of what's on its
/// mind instead, or else of what its life is mostly made of.
pub fn stray_dream(ctx: &mut GameContext) -> Option<BubbleIcon> {
    if !rand_bool(&mut ctx.rng, STRAY_DREAM_CHANCE) {
        return None;
    }
    let b = &ctx.spirit.brain;
    let settled = |c: &&Cell| c.strength >= SETTLED;
    let strongest = || b.cells.iter().filter(settled).max_by(|x, y| x.strength.total_cmp(&y.strength));
    let c = b.thought().map(|i| &b.cells[i]).filter(settled).or_else(strongest)?;
    let icon = c.picture(None, &mut ctx.rng)?;
    log!(Dream, "a stray dream: {:?} ({})", icon, c.show());
    Some(icon)
}
