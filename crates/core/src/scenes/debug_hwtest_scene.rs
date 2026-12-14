//! Debug > Hardware test: the boot-combo hardware test (`crate::hwtest`)
//! inside the game, for a board that seems to misbehave. Hold Menu1+Menu2
//! for 3 s to leave. Menu1 doesn't open the big menu here, since it is
//! one of the buttons under test.

use crate::{
    context::GameContext,
    hwtest::{HwTest, Outcome},
    input::Buttons,
    render::Renderer,
    platform::time::now_ms,
    scene::{Scene, SceneId},
};

pub struct DebugHwTestScene {
    test: HwTest,
    /// Real-clock time of the last frame: the LED pattern runs in real
    /// time, whatever the debug time speed.
    last_ms: Option<u64>,
}

impl DebugHwTestScene {
    pub fn new() -> Self {
        Self { test: HwTest::new(), last_ms: None }
    }
}

impl Scene for DebugHwTestScene {
    fn enter(&mut self, ctx: &mut GameContext) {
        self.test = HwTest::new();
        self.last_ms = None;
        ctx.keep_awake = true;
    }

    fn exit(&mut self, ctx: &mut GameContext) {
        self.test.finish(&mut ctx.led);
        ctx.keep_awake = false;
    }

    fn update(
        &mut self,
        ctx: &mut GameContext,
        buttons: &mut Buttons,
        _dt: f32,
    ) -> Option<SceneId> {
        let radio_on = ctx.radio_users > 0;
        let now = now_ms();
        let dt_ms = self.last_ms.map_or(0, |last| now.saturating_sub(last) as u32);
        self.last_ms = Some(now);
        let outcome = self.test.update(buttons, &mut ctx.led, ctx.analog.as_mut(), radio_on, dt_ms);
        match outcome {
            Outcome::Continue => None,
            Outcome::Exit => Some(ctx.last_main_scene),
        }
    }

    fn draw(&self, _ctx: &GameContext, renderer: &mut Renderer, _dt_ms: u64) {
        self.test.draw(renderer);
    }
}
