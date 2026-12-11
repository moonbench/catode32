//! The screens around hibernation: the countdown with the sleeping cat
//! (B cancels it),
//! and the message when the save before it fails. Both block the game loop;
//! hibernation itself is `Game::enter_hibernate`.
//!
//! Only on boards where a button can wake the chip from deep sleep (the
//! `deep_wake` cfg from `build.rs`), so never on desktop.

use embedded_graphics::prelude::Point;
use heapless::String;

use crate::{
    assets::{accessories::AccessoryId, character::PoseId},
    board::config::DEEP_WAKE_BUTTONS,
    character::{draw_pose, PoseAnim},
    input::{Button, Buttons},
    platform::{
        time::{self, Duration, Instant},
        watchdog,
    },
    render::Renderer,
    t,
    ui::popup::Popup,
};

/// Seconds counted down before the chip goes to sleep.
const COUNTDOWN_SECS: u64 = 5;
/// How long the save-failed message stays up.
const MESSAGE_TIME: Duration = Duration::from_secs(2);
/// Same frame rate as the game.
const FRAME: Duration = Duration::from_millis(1000 / 12);

/// The sleep behavior's usual pose.
const POSE: PoseId = PoseId::SleepingSideModest;
/// Where the cat's feet go: centred, leaving room for a hat above and two
/// lines of text below.
const CAT_POS: Point = Point::new(66, 33);
const COUNT_Y: i32 = 39;
const HINT_Y: i32 = 53;
const SCREEN_W: i32 = 128;
const BIG_CHAR_W: i32 = 6;
const SMALL_CHAR_W: i32 = 4;

/// Show the cat (wearing `accessory`) asleep over a countdown. True when it
/// reaches zero (the caller sleeps the chip straight after), false if the
/// player pressed B to cancel.
pub fn countdown(
    renderer: &mut Renderer,
    buttons: &mut Buttons,
    accessory: Option<AccessoryId>,
    seed: u32,
) -> bool {
    let pose = POSE.data();
    let mut anim = PoseAnim::new(seed);
    anim.reseed_for(pose);
    let hint = wake_hint();

    renderer.set_invert(false);
    // Only a press made during the countdown cancels.
    buttons.consume_all();
    let start = Instant::now();
    let end = start + Duration::from_secs(COUNTDOWN_SECS);
    let mut last = start;
    loop {
        let now = Instant::now();
        if now >= end {
            return true;
        }
        if buttons.was_just_pressed(Button::B) {
            return false;
        }
        watchdog::feed();
        let dt = (now.duration_since_epoch() - last.duration_since_epoch()).as_millis() as f32 / 1000.0;
        last = now;
        anim.update(pose, dt);

        // Whole seconds left, rounded up: 5, 4, 3, 2, 1.
        let left_ms = (end.duration_since_epoch() - now.duration_since_epoch()).as_millis();
        let left = left_ms.div_ceil(1000);
        let mut count: String<48> = String::new();
        fill(&mut count, t!("Hibernating in {n}"), "{n}", |s| {
            let _ = core::fmt::write(s, format_args!("{left}"));
        });

        renderer.clear();
        draw_pose(renderer, pose, &anim, CAT_POS, false, None, accessory);
        renderer.draw_text(&count, Point::new(centred(&count, BIG_CHAR_W), COUNT_Y));
        renderer.draw_text_small(&hint, Point::new(centred(&hint, SMALL_CHAR_W), HINT_Y));
        renderer.flush();

        time::delay_until((now + FRAME).min(end));
    }
}

/// Show `text` in a box on an otherwise black screen for `MESSAGE_TIME`.
pub fn message(renderer: &mut Renderer, text: &str) {
    let mut popup = Popup::new(4, 0, 120, 24);
    popup.set_text(text, true, true);
    popup.fit_height(24, 32);
    renderer.set_invert(false);
    renderer.clear();
    popup.draw(renderer, false);
    renderer.flush();
    let until = Instant::now() + MESSAGE_TIME;
    while Instant::now() < until {
        watchdog::feed();
        time::delay(Duration::from_millis(50));
    }
}

/// X that centres `text` in a font `char_w` pixels wide. Counts characters,
/// not bytes, so accented letters don't push it off centre.
fn centred(text: &str, char_w: i32) -> i32 {
    ((SCREEN_W - text.chars().count() as i32 * char_w) / 2).max(0)
}

/// `template` with `placeholder` replaced by what `value` writes.
fn fill<const N: usize>(
    out: &mut String<N>,
    template: &str,
    placeholder: &str,
    value: impl FnOnce(&mut String<N>),
) {
    let (before, after) = template.split_once(placeholder).unwrap_or((template, ""));
    let _ = out.push_str(before);
    value(out);
    let _ = out.push_str(after);
}

/// Which button wakes this board. Any of `DEEP_WAKE_BUTTONS` does; name A
/// where it's one of them (C3, C6), else the D-pad when all four
/// directions are (H2), else the first one.
fn wake_hint() -> String<64> {
    let wakes = |b: Button| DEEP_WAKE_BUTTONS.contains(&b);
    let mut out = String::new();
    if wakes(Button::A) {
        let _ = out.push_str(t!("Press A to wake"));
    } else if [Button::Up, Button::Down, Button::Left, Button::Right].into_iter().all(wakes) {
        let _ = out.push_str(t!("Press the D-pad to wake"));
    } else {
        fill(&mut out, t!("Press {button} to wake"), "{button}", |s| {
            let _ = s.push_str(DEEP_WAKE_BUTTONS[0].label());
        });
    }
    out
}
