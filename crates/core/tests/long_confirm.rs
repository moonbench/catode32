//! The long prompt can't be confirmed before its end is on screen.

#![cfg(feature = "desktop")]

mod common;

use catode32_core::{
    input::Button,
    ui::{confirm::ConfirmResult, long_confirm::LongConfirm},
};
use common::with_press;

const TEXT: &str = "one two three four five six seven eight nine ten eleven twelve \
    thirteen fourteen fifteen sixteen seventeen eighteen nineteen twenty";

/// Press and release `button`, giving the prompt a frame of each.
fn press(p: &mut LongConfirm, button: Button) -> ConfirmResult {
    with_press(button, |b| p.handle_input(b, 1.0 / 12.0))
}

#[test]
fn confirms_only_at_the_end() {
    let mut p = LongConfirm::new();
    p.open([TEXT, TEXT]);
    assert!(press(&mut p, Button::A) == ConfirmResult::Pending, "A at the top");
    press(&mut p, Button::Down);
    assert!(press(&mut p, Button::A) == ConfirmResult::Pending, "A partway");
    for _ in 0..40 {
        press(&mut p, Button::Down);
    }
    assert!(press(&mut p, Button::A) == ConfirmResult::Confirmed, "A at the end");
    assert!(!p.is_open());

    p.open([TEXT, TEXT]);
    assert!(press(&mut p, Button::B) == ConfirmResult::Cancelled, "B at the top");
    assert!(!p.is_open());
}
