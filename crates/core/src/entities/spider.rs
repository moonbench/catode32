//! A tiny spider dangling on a single strand of silk beside a cobweb. It
//! hangs still for a while, then climbs back up or drops down to a new
//! length, slowly going up and quickly going down.
//!
//! Coordinates are world pixels in whatever layer the cobweb is drawn on;
//! `draw` takes that layer's camera offset. The strand always hangs from the
//! top of the screen.

use embedded_graphics::prelude::Point;

use crate::{
    assets::nature::SPIDER_TINY,
    context::GameContext,
    rand::{rand_bool, rand_range_f32, xorshift32},
    render::{Renderer, SpriteOpts},
    time_system::Season,
};

/// Shortest and longest the strand gets, in pixels from the top of the screen
/// to the top of the spider.
const MIN_LEN: f32 = 6.0;
const MAX_LEN: f32 = 28.0;
/// Every move goes at least this far, so it's never an invisible twitch.
const MIN_MOVE: f32 = 4.0;
/// Pixels per second climbing up the strand, and dropping down it.
const CLIMB_SPEED: f32 = 5.0;
const DROP_SPEED: f32 = 14.0;
/// Seconds to hang still between moves.
const PAUSE_MIN: f32 = 1.5;
const PAUSE_MAX: f32 = 5.0;

/// Chance of a spider being there each time you walk into a room with a
/// cobweb.
pub fn spider_chance(season: Season) -> f32 {
    match season {
        Season::Summer => 0.20,
        Season::Spring => 0.10,
        Season::Fall => 0.10,
        Season::Winter => 0.01,
    }
}

/// Rolls for a spider on the strand at world `x`.
pub fn maybe_spawn(ctx: &mut GameContext, x: i32) -> Option<Spider> {
    if !rand_bool(&mut ctx.rng, spider_chance(ctx.season)) {
        return None;
    }
    Some(Spider::new(x, xorshift32(&mut ctx.rng)))
}

pub struct Spider {
    x: i32,
    len: f32,
    target: f32,
    pause: f32,
    rng: u32,
}

impl Spider {
    pub fn new(x: i32, seed: u32) -> Self {
        let mut rng = seed.max(1);
        let len = rand_range_f32(&mut rng, MIN_LEN, MAX_LEN);
        let pause = rand_range_f32(&mut rng, PAUSE_MIN, PAUSE_MAX);
        Self { x, len, target: len, pause, rng }
    }

    pub fn len(&self) -> f32 {
        self.len
    }

    pub fn update(&mut self, dt: f32) {
        if self.pause > 0.0 {
            self.pause -= dt;
            if self.pause <= 0.0 {
                self.target = self.pick_target();
            }
            return;
        }
        let dropping = self.target > self.len;
        let step = if dropping { DROP_SPEED * dt } else { -CLIMB_SPEED * dt };
        let next = self.len + step;
        let arrived = if dropping { next >= self.target } else { next <= self.target };
        if arrived {
            self.len = self.target;
            self.pause = rand_range_f32(&mut self.rng, PAUSE_MIN, PAUSE_MAX);
        } else {
            self.len = next;
        }
    }

    /// A new length at least `MIN_MOVE` from the current one.
    fn pick_target(&mut self) -> f32 {
        let lo_room = self.len - MIN_MOVE - MIN_LEN;
        let hi_room = MAX_LEN - (self.len + MIN_MOVE);
        let up = rand_bool(&mut self.rng, 0.5);
        if (up && lo_room > 0.0) || hi_room <= 0.0 {
            rand_range_f32(&mut self.rng, MIN_LEN, self.len - MIN_MOVE)
        } else {
            rand_range_f32(&mut self.rng, self.len + MIN_MOVE, MAX_LEN)
        }
    }

    pub fn draw(&self, renderer: &mut Renderer, layer_offset: i32) {
        let sx = self.x - layer_offset;
        if sx < -2 || sx > 129 {
            return;
        }
        let len = self.len as i32;
        // The strand stops a pixel short of the spider so the two read as
        // separate shapes.
        renderer.draw_line(Point::new(sx, 0), Point::new(sx, len - 2));
        renderer.draw_sprite(&SPIDER_TINY, Point::new(sx - 1, len), SpriteOpts::default());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stays_on_its_strand_and_keeps_moving() {
        for seed in 1..50u32 {
            let mut s = Spider::new(100, seed.wrapping_mul(0x9E37_79B9));
            let mut dt_rng = seed;
            let mut lo = f32::MAX;
            let mut hi = f32::MIN;
            for _ in 0..20_000 {
                let dt = rand_range_f32(&mut dt_rng, 0.005, 0.25);
                s.update(dt);
                assert!((MIN_LEN..=MAX_LEN).contains(&s.len()), "len {} out of range", s.len());
                lo = lo.min(s.len());
                hi = hi.max(s.len());
            }
            assert!(hi - lo >= MIN_MOVE, "spider never moved (seed {seed})");
        }
    }
}
