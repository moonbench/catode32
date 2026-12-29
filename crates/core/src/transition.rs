//! Screen transition effects between scenes and around sleep entry/exit.
//!
//! Two-phase scanline-interlace fade: an `Out` phase closes the screen to 
//! black in 8 passes, then a one-frame `Midpoint` is signalled so the
//! caller can perform the deferred work (scene swap, sleep entry), then
//! an `In` phase opens it back up. Going to sleep and waking use eyelids
//! instead of the fade, slower.

use embedded_graphics::prelude::{Point, Size};

use crate::board::{DISPLAY_HEIGHT, DISPLAY_WIDTH};
use crate::render::Renderer;
use crate::ui::eyelids;

/// Cap dt so a slow scene load doesn't cause the reveal to skip frames.
const FPS: f32 = 12.0;
const MAX_DT: f32 = 1.0 / FPS;
/// Longest the screen stays black waiting for the new scene to be ready
/// (see [`TransitionManager::update`]).
const MAX_HOLD_S: f32 = 3.0;

/// Seconds each way: the fade, then the eyelids. They open a bit quicker,
/// so waking doesn't drag.
const FADE_S: f32 = 0.2;
const LIDS_CLOSE_S: f32 = 1.1;
const LIDS_OPEN_S: f32 = 0.8;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Style {
    /// Between scenes.
    Fade,
    /// The device falling asleep and waking.
    Eyelids,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Phase {
    Out,
    In,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum TransitionStep {
    Inactive,
    Active,
    /// Fired exactly once after the `Out` phase finishes with one fully-black
    /// frame on screen. The caller should perform any deferred work (scene
    /// swap, sleep entry) before returning
    Midpoint,
}

pub struct TransitionManager {
    style: Style,
    active: bool,
    progress: f32,
    phase: Phase,
    /// Set when the `Out` phase reaches full coverage. Holds the fully-black
    /// frame visible for one tick before the midpoint fires, so the player
    /// sees a clean black frame and not the near-complete dither.
    ready_for_midpoint: bool,
    midpoint_fired: bool,
    /// How much longer the reveal may wait for the scene.
    hold_left: f32,
}

impl TransitionManager {
    pub const fn new() -> Self {
        Self {
            style: Style::Fade,
            active: false,
            progress: 0.0,
            phase: Phase::Out,
            ready_for_midpoint: false,
            midpoint_fired: false,
            hold_left: MAX_HOLD_S,
        }
    }

    pub fn is_active(&self) -> bool {
        self.active
    }

    /// The eyelids are opening. The game is already going again, so a
    /// scene change needn't wait for them: `start` cuts in.
    pub fn eyes_opening(&self) -> bool {
        self.active && self.style == Style::Eyelids && self.phase == Phase::In
    }

    pub fn start(&mut self, style: Style) -> bool {
        if self.active && !self.eyes_opening() {
            return false;
        }
        self.active = true;
        self.style = style;
        self.phase = Phase::Out;
        self.progress = 0.0;
        self.ready_for_midpoint = false;
        self.midpoint_fired = false;
        self.hold_left = MAX_HOLD_S;
        true
    }

    /// Begin the opening phase only. No `Out`, no midpoint signal. Used
    /// after waking from sleep where the screen was already black.
    pub fn start_in_only(&mut self, style: Style) {
        self.active = true;
        self.style = style;
        self.phase = Phase::In;
        self.progress = 0.0;
        self.ready_for_midpoint = false;
        self.midpoint_fired = true;
        self.hold_left = MAX_HOLD_S;
    }

    /// Call off a closing that hasn't reached its midpoint: open again from
    /// where it had got to. The midpoint never fires.
    pub fn reopen(&mut self) {
        if !self.active || self.phase != Phase::Out {
            return;
        }
        self.phase = Phase::In;
        self.progress = 1.0 - self.progress;
        self.ready_for_midpoint = false;
        self.midpoint_fired = true;
    }

    /// Advance the effect. While `hold` (the new scene isn't ready to be
    /// seen yet: a playdate room still waiting for the host's plants), the
    /// screen stays black before the reveal starts, for at most
    /// [`MAX_HOLD_S`].
    pub fn update(&mut self, dt: f32, hold: bool) -> TransitionStep {
        if !self.active {
            return TransitionStep::Inactive;
        }
        if hold && self.phase == Phase::In && self.progress == 0.0 && !self.ready_for_midpoint && self.hold_left > 0.0 {
            self.hold_left -= dt;
            return TransitionStep::Active;
        }

        if self.ready_for_midpoint {
            self.ready_for_midpoint = false;
            self.phase = Phase::In;
            self.progress = 0.0;
            if !self.midpoint_fired {
                self.midpoint_fired = true;
                return TransitionStep::Midpoint;
            }
            return TransitionStep::Active;
        }

        let dt = if dt > MAX_DT { MAX_DT } else { dt };
        self.progress += dt
            / match (self.style, self.phase) {
                (Style::Fade, _) => FADE_S,
                (Style::Eyelids, Phase::Out) => LIDS_CLOSE_S,
                (Style::Eyelids, Phase::In) => LIDS_OPEN_S,
            };

        if self.progress >= 1.0 {
            self.progress = 1.0;
            match self.phase {
                Phase::Out => self.ready_for_midpoint = true,
                Phase::In => {
                    self.active = false;
                    self.progress = 0.0;
                }
            }
        }
        TransitionStep::Active
    }

    pub fn draw(&self, renderer: &mut Renderer) {
        if !self.active {
            return;
        }

        let progress = match self.phase {
            Phase::Out => self.progress,
            Phase::In => 1.0 - self.progress,
        };

        if progress <= 0.0 {
            return;
        }
        if progress >= 1.0 {
            renderer.fill_rect_off(
                Point::new(0, 0),
                Size::new(DISPLAY_WIDTH as u32, DISPLAY_HEIGHT as u32),
            );
            return;
        }

        if self.style == Style::Eyelids {
            eyelids::draw(renderer, eyelids::ease(progress));
            return;
        }

        // 8-pass scanline interlace: each pass clears every 8th row at a
        // different offset, adding ~12.5 % coverage per pass.
        let passes = (progress * 8.0) as i32 + 1;
        if passes >= 8 {
            renderer.fill_rect_off(
                Point::new(0, 0),
                Size::new(DISPLAY_WIDTH as u32, DISPLAY_HEIGHT as u32),
            );
        } else {
            for offset in 0..passes {
                let mut y = offset;
                while y < DISPLAY_HEIGHT as i32 {
                    renderer.fill_rect_off(
                        Point::new(0, y),
                        Size::new(DISPLAY_WIDTH as u32, 1),
                    );
                    y += 8;
                }
            }
        }
    }
}

#[cfg(all(test, feature = "desktop"))]
mod tests {
    use super::*;

    /// A touch while the eyes close opens them again, and the sleep (at
    /// the midpoint) never comes; and a scene change can cut in on them
    /// opening, or the menu that asked for it would be left stuck.
    #[test]
    fn eyelids_give_way() {
        let mut t = TransitionManager::new();
        assert!(t.start(Style::Eyelids));
        for _ in 0..5 {
            assert_eq!(t.update(MAX_DT, false), TransitionStep::Active);
        }
        assert!(!t.start(Style::Fade), "not while closing");
        t.reopen();
        assert_eq!(t.update(MAX_DT, false), TransitionStep::Active);
        assert!(t.start(Style::Fade));
        let midpoints = (0..20).filter(|_| t.update(MAX_DT, false) == TransitionStep::Midpoint).count();
        assert_eq!(midpoints, 1);

        t.start(Style::Eyelids);
        t.reopen();
        assert!((0..60).all(|_| t.update(MAX_DT, false) != TransitionStep::Midpoint));
        assert!(!t.is_active());
    }
}
