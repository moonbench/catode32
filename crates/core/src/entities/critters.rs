//! The little creatures about outdoor scenes: flyers (butterflies, moths,
//! fireflies), jumpers (frogs, grasshoppers) and worms. Each lives on the
//! foreground or the midground, in that layer's own world coordinates, so
//! it scrolls with its layer.
//!
//! Foreground critters are within the cat's reach. Each update they're
//! listed in `ctx.critters` for [`crate::behaviors::critter_play`], and a
//! swipe that connects comes back as `ctx.critter_poke` (the critter
//! flees) or `ctx.critter_held` (pinned under the paw, it keeps still).

use heapless::Vec;

use crate::{
    context::{CritterSpot, GameContext},
    entities::{
        flyer::{FlyerEntity, FlyerKind},
        jumper::{JumperEntity, JumperKind},
        worm::WormEntity,
    },
    environment::{parallax_offset, Layer},
    rand::{rand_bool, rand_range_f32},
    render::Renderer,
};

pub const MAX_CRITTERS: usize = 16;
/// Jumpers that hopped off the edge in one update, for respawning.
pub const MAX_GONE: usize = 4;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum CritterKind {
    Flyer(FlyerKind),
    Jumper(JumperKind),
    Worm,
}

/// Where a scene's critters can be.
pub struct CritterScene {
    /// Foreground world width.
    pub world_width: i32,
    /// Ground row per `Layer` (background unused).
    pub floors: [i32; 3],
    /// Top-left y range flyers start in; fireflies keep their own.
    pub flyer_y: (f32, f32),
    pub firefly_y: (f32, f32),
}

impl CritterScene {
    /// How wide `layer`'s world is: as far as it pans, plus a screen.
    pub fn layer_width(&self, layer: Layer) -> i32 {
        parallax_offset(self.world_width - 128, layer) + 128
    }
}

enum Body {
    Flyer(FlyerEntity),
    Jumper(JumperEntity),
    Worm(WormEntity),
}

struct Critter {
    id: u8,
    layer: Layer,
    body: Body,
}

impl Critter {
    fn kind(&self) -> CritterKind {
        match &self.body {
            Body::Flyer(f) => CritterKind::Flyer(f.kind),
            Body::Jumper(j) => CritterKind::Jumper(j.kind),
            Body::Worm(_) => CritterKind::Worm,
        }
    }

    fn on(&self, layer: Layer) -> bool {
        self.layer as u8 == layer as u8
    }
}

#[derive(Default)]
pub struct Critters {
    list: Vec<Critter, MAX_CRITTERS>,
    next_id: u8,
}

impl Critters {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn clear(&mut self) {
        self.list.clear();
    }

    pub fn is_full(&self) -> bool {
        self.list.is_full()
    }

    /// Add a critter of `kind` on `layer`: flyers anywhere in the air,
    /// jumpers coming in from off an edge, worms anywhere on the ground.
    /// False if there's no room.
    pub fn spawn(&mut self, kind: CritterKind, layer: Layer, scene: &CritterScene, rng: &mut u32) -> bool {
        let width = scene.layer_width(layer);
        let x = match kind {
            CritterKind::Flyer(_) => rand_range_f32(rng, 20.0, (width - 20) as f32),
            // Just off an edge, facing in.
            CritterKind::Jumper(_) if rand_bool(rng, 0.5) => -12.0,
            CritterKind::Jumper(_) => (width + 12) as f32,
            CritterKind::Worm => rand_range_f32(rng, 10.0, (width - 18) as f32),
        };
        self.spawn_at(kind, layer, x, scene, rng)
    }

    /// Add a critter of `kind` on `layer` at world-x `x` (flyers at a
    /// random height). False if there's no room.
    pub fn spawn_at(&mut self, kind: CritterKind, layer: Layer, x: f32, scene: &CritterScene, rng: &mut u32) -> bool {
        if self.list.is_full() {
            return false;
        }
        let width = scene.layer_width(layer);
        let floor = scene.floors[layer as usize];
        let body = match kind {
            CritterKind::Flyer(variant) => {
                let (lo, hi) = if variant == FlyerKind::Firefly { scene.firefly_y } else { scene.flyer_y };
                let y = rand_range_f32(rng, lo, hi);
                Body::Flyer(FlyerEntity::new(variant, x, y, width, rng))
            }
            CritterKind::Jumper(variant) => {
                let direction: i8 = if x < width as f32 / 2.0 { 1 } else { -1 };
                Body::Jumper(JumperEntity::new(variant, x, direction, width, floor, rng))
            }
            CritterKind::Worm => {
                let dir: i8 = if rand_bool(rng, 0.5) { 1 } else { -1 };
                Body::Worm(WormEntity::new(x as i32, dir, width, floor, rng))
            }
        };
        let id = self.next_id;
        self.next_id = self.next_id.wrapping_add(1);
        let _ = self.list.push(Critter { id, layer, body });
        true
    }

    /// Take in the cat's swipes, move everything along, and list the
    /// foreground critters for the cat. Returns the kinds of any jumpers
    /// that hopped out of the world (now gone), and the layer each was on.
    pub fn update(&mut self, ctx: &mut GameContext, scene: &CritterScene, dt: f32) -> Vec<(JumperKind, Layer), MAX_GONE> {
        let poke = ctx.critter_poke.take();
        let held = ctx.critter_held;
        for c in self.list.iter_mut() {
            let pinned = held == Some(c.id);
            let poked = poke.filter(|&(id, _)| id == c.id).map(|(_, dir)| dir);
            match &mut c.body {
                Body::Flyer(f) => {
                    f.held = pinned;
                    if let Some(dir) = poked {
                        f.startle(dir);
                    }
                    f.update(dt);
                }
                Body::Jumper(j) => {
                    j.held = pinned;
                    if let Some(dir) = poked {
                        j.startle(dir);
                    }
                    j.update(dt);
                }
                // A worm can't do much about it.
                Body::Worm(w) => {
                    w.held = pinned;
                    w.update(dt);
                }
            }
        }

        let mut gone = Vec::new();
        for c in &self.list {
            if let Body::Jumper(j) = &c.body {
                if j.despawned {
                    let _ = gone.push((j.kind, c.layer));
                }
            }
        }
        self.list.retain(|c| !matches!(&c.body, Body::Jumper(j) if j.despawned));
        self.publish(ctx, scene.floors[Layer::Foreground as usize]);
        gone
    }

    /// List the foreground critters in `ctx.critters`, with their heights
    /// above the foreground's ground row at `floor_y`.
    fn publish(&self, ctx: &mut GameContext, floor_y: i32) {
        ctx.critters.clear();
        for c in self.list.iter().filter(|c| c.on(Layer::Foreground)) {
            let ((x, y), fleeing) = match &c.body {
                Body::Flyer(f) => (f.center(), f.fleeing()),
                Body::Jumper(j) => (j.center(), j.fleeing()),
                Body::Worm(w) => (w.center(), false),
            };
            let height = floor_y - y as i32;
            let spot = CritterSpot { id: c.id, kind: c.kind(), x: x as i32, height, fleeing };
            if ctx.critters.push(spot).is_err() {
                break;
            }
        }
    }

    /// Draw the critters on `layer`, which is scrolled by `offset`.
    pub fn draw(&self, renderer: &mut Renderer, layer: Layer, offset: i32) {
        for c in self.list.iter().filter(|c| c.on(layer)) {
            match &c.body {
                Body::Flyer(f) => f.draw(renderer, offset),
                Body::Jumper(j) => j.draw(renderer, offset),
                Body::Worm(w) => w.draw(renderer, offset),
            }
        }
    }
}

/// Forget the scene's critters on the way out, so the cat doesn't go
/// after ones that aren't there.
pub fn clear_ctx(ctx: &mut GameContext) {
    ctx.critters.clear();
    ctx.critter_poke = None;
    ctx.critter_held = None;
}
