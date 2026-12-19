//! Debug page for the cat's inner life (`spirit`): the hidden values the
//! game never shows. Right moves the real-time clock on an hour, for
//! testing what the cat learns about the hours of the day.

use core::fmt::Write as _;

use embedded_graphics::prelude::Point;
use heapless::String;

use crate::{
    context::GameContext,
    input::{Button, Buttons},
    render::Renderer,
    scene::{Scene, SceneId},
    spirit::clock::{DAY_SECS, HOUR_SECS},
};

/// FONT_6X10 line height.
const ROW_HEIGHT: i32 = 10;

pub struct DebugSpiritScene;

impl DebugSpiritScene {
    pub fn new() -> Self {
        Self
    }
}

fn duration(out: &mut String<24>, secs: u32) {
    let _ = write!(
        out,
        "{}d {:02}:{:02}:{:02}",
        secs / DAY_SECS,
        (secs % DAY_SECS) / HOUR_SECS,
        (secs % HOUR_SECS) / 60,
        secs % 60
    );
}

impl Scene for DebugSpiritScene {
    fn enter(&mut self, _ctx: &mut GameContext) {}

    fn update(&mut self, ctx: &mut GameContext, buttons: &mut Buttons, _dt: f32) -> Option<SceneId> {
        if buttons.was_just_pressed(Button::B) || buttons.was_just_pressed(Button::Menu2) {
            return Some(ctx.last_main_scene);
        }
        if buttons.was_just_pressed(Button::Right) {
            ctx.spirit.clock.advance(HOUR_SECS as f32);
        }
        None
    }

    fn draw(&self, ctx: &GameContext, renderer: &mut Renderer, _dt_ms: u64) {
        let sp = &ctx.spirit;
        let mut lines: [String<24>; 6] = Default::default();

        let _ = lines[0].push_str("Clock ");
        duration(&mut lines[0], sp.clock.secs());
        let _ = lines[1].push_str("Cont. ");
        duration(&mut lines[1], sp.clock.continuous_secs());
        let _ = write!(lines[2], "Hour {:02}  (> +1h)", sp.clock.hour());
        let _ = write!(lines[3], "Pool {:016x}", sp.pool);
        let _ = write!(lines[4], "RNG  {:08x}", ctx.rng);
        let _ = write!(lines[5], "Stirs {} {}", sp.stirs, sp.last_stir.label());

        for (row, line) in lines.iter().enumerate() {
            renderer.draw_text(line.as_str(), Point::new(1, row as i32 * ROW_HEIGHT));
        }
    }
}
