//! End-to-end smoke test: build a `Game` with desktop platform handles,
//! tick it a few times, and confirm something landed in the framebuffer.
//! This is the cheapest possible regression net against "I cfg-gated a
//! module wrong and the desktop build no longer reaches scene::draw".

#![cfg(feature = "desktop")]

mod common;

use catode32_core::{
    game::Game,
    led::Led,
    platform::{analog::Analog, rng::Rng},
    render::Renderer,
    storage,
};
use common::{buttons, CwdGuard};

#[test]
fn ten_ticks_paints_pixels() {
    // A temp dir, so a real save in the working folder isn't touched.
    let _g = CwdGuard::enter();

    storage::init();

    let renderer = Renderer::new();
    let mut game = Game::new(
        renderer,
        buttons(),
        Rng::new(),
        Analog::new(),
        Led::new(),
    );

    for _ in 0..10 {
        game.tick();
    }

    // Some scene drew at least one pixel, proves the renderer reached
    // the framebuffer through the full pipeline.
    let fb = game.renderer().framebuffer();
    let mut any_lit = false;
    'outer: for y in 0..64 {
        for x in 0..128 {
            if fb.pixel(x, y) {
                any_lit = true;
                break 'outer;
            }
        }
    }
    assert!(any_lit, "expected at least one pixel set after 10 ticks");
}
