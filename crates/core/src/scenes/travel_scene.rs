//! The trip between two pets' houses, around a playdate.
//!
//! Both devices show the same picture: the host's house on the left and
//! the guest's on the right, a path between, a cat above each. Going to
//! the visit, the guest's cat walks along to the host's house; coming
//! home, it walks back. It's short, and on the way there it covers the
//! link coming up and the host's first room arriving.
//!
//! A or B skips it. The trip to take is staged in [`GameContext::trip`]
//! by whoever starts or ends the visit.

use embedded_graphics::prelude::Point;

use crate::{
    assets::icons,
    context::GameContext,
    input::{Button, Buttons},
    render::{Renderer, SpriteOpts},
    scene::{Scene, SceneId},
};

/// Which way a trip goes, and where the pet ends up.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Trip {
    /// Walking home (back right), rather than to the host's house.
    pub home: bool,
    /// The room to go to afterwards.
    pub then: SceneId,
}

/// A pause before setting off, the walk, and a pause on arrival.
const SET_OFF_S: f32 = 0.3;
const WALK_S: f32 = 1.2;
const ARRIVE_S: f32 = 0.4;
/// Hops per second while walking (one pixel up, then down).
const HOP_RATE: f32 = 6.0;

const HOST_CAT_X: i32 = 19;
/// Where the guest's cat stops at the host's house: right beside the
/// host's cat.
const VISITING_CAT_X: i32 = HOST_CAT_X + icons::ICON_WIDTH as i32 + 2;
const GUEST_CAT_X: i32 = 99;
const CAT_Y: i32 = 9;
const HOST_HOUSE_X: i32 = 18;
const GUEST_HOUSE_X: i32 = 99;
const HOUSE_Y: i32 = 30;
/// The path: dashes `PATH_DASH` long every `PATH_STEP`, from `PATH_X`.
const PATH_X: i32 = 35;
const PATH_Y: i32 = 37;
const PATH_DASH: i32 = 4;
const PATH_STEP: i32 = 8;
const PATH_DASHES: i32 = 8;

/// The trees scattered about: (x, y) of each.
const BIG_TREES: [(i32, i32); 5] = [(4, 29), (118, 40), (72, 45), (7, 47), (89, 49)];
const SMALL_TREES: [(i32, i32); 5] = [(34, 44), (113, 48), (15, 49), (97, 51), (44, 52)];
/// Specks of grass.
const SPECKS: [(i32, i32); 30] = [
    (5, 44), (88, 44), (88, 45), (90, 45), (2, 46), (48, 48), (68, 52), (29, 53), (40, 53), (66, 53),
    (29, 54), (31, 54), (84, 54), (20, 56), (50, 56), (86, 56), (123, 56), (50, 57), (52, 57), (80, 57),
    (110, 57), (78, 58), (80, 58), (108, 58), (110, 58), (28, 59), (116, 60), (13, 61), (11, 62), (13, 62),
];

pub struct TravelScene {
    trip: Trip,
    elapsed: f32,
}

impl TravelScene {
    pub fn new() -> Self {
        Self { trip: Trip { home: true, then: SceneId::Inside }, elapsed: 0.0 }
    }

    /// How far along the walk the guest's cat is, 0 to 1, eased.
    fn walked(&self) -> f32 {
        let t = ((self.elapsed - SET_OFF_S) / WALK_S).clamp(0.0, 1.0);
        t * t * (3.0 - 2.0 * t)
    }

    fn walking(&self) -> bool {
        self.elapsed > SET_OFF_S && self.elapsed < SET_OFF_S + WALK_S
    }

    /// The guest's cat: where it is, and whether it hops this frame.
    fn guest_cat(&self) -> Point {
        let (from, to) = if self.trip.home { (VISITING_CAT_X, GUEST_CAT_X) } else { (GUEST_CAT_X, VISITING_CAT_X) };
        let x = from + ((to - from) as f32 * self.walked()) as i32;
        let hop = self.walking() && ((self.elapsed - SET_OFF_S) * HOP_RATE) as i32 % 2 == 1;
        Point::new(x, CAT_Y - hop as i32)
    }
}

impl Scene for TravelScene {
    fn enter(&mut self, ctx: &mut GameContext) {
        self.trip = ctx.trip.take().unwrap_or(Trip { home: true, then: ctx.last_main_scene });
        self.elapsed = 0.0;
    }

    fn update(&mut self, _ctx: &mut GameContext, buttons: &mut Buttons, dt: f32) -> Option<SceneId> {
        self.elapsed += dt;
        let skipped = buttons.was_just_pressed(Button::A) || buttons.was_just_pressed(Button::B);
        if skipped || self.elapsed >= SET_OFF_S + WALK_S + ARRIVE_S {
            return Some(self.trip.then);
        }
        None
    }

    fn draw(&self, _ctx: &GameContext, renderer: &mut Renderer, _dt_ms: u64) {
        let icon = |renderer: &mut Renderer, bytes: &[u8], x: i32, y: i32, mirror_h: bool| {
            renderer.draw_sprite_raw(
                bytes,
                icons::ICON_WIDTH,
                icons::ICON_HEIGHT,
                Point::new(x, y),
                SpriteOpts { transparent: true, mirror_h, ..Default::default() },
            );
        };
        for &(x, y) in BIG_TREES.iter() {
            renderer.draw_sprite_raw(icons::LITTLE_TREE_BIG, 7, 9, Point::new(x, y), SpriteOpts { transparent: true, ..Default::default() });
        }
        for &(x, y) in SMALL_TREES.iter() {
            renderer.draw_sprite_raw(icons::LITTLE_TREE_SMALL, 5, 7, Point::new(x, y), SpriteOpts { transparent: true, ..Default::default() });
        }
        for &(x, y) in SPECKS.iter() {
            renderer.draw_pixel(Point::new(x, y), true);
        }
        icon(renderer, icons::HOUSE, HOST_HOUSE_X, HOUSE_Y, false);
        icon(renderer, icons::HOUSE, GUEST_HOUSE_X, HOUSE_Y, false);
        for i in 0..PATH_DASHES {
            let x = PATH_X + i * PATH_STEP;
            renderer.draw_line(Point::new(x, PATH_Y), Point::new(x + PATH_DASH - 1, PATH_Y));
        }
        // The host's cat stays home; the guest's walks, facing the way it
        // goes (the icon faces left).
        icon(renderer, icons::CAT, HOST_CAT_X, CAT_Y, false);
        let guest = self.guest_cat();
        icon(renderer, icons::CAT, guest.x, guest.y, self.trip.home);
    }
}
