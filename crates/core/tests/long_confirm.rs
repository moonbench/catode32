//! The long prompt can't be confirmed before its end is on screen. Kept in
//! its own test binary because desktop button state is a process-wide static.

#![cfg(feature = "desktop")]

use catode32_core::{
    input::{set_desktop_button, Button, ButtonPin, Buttons},
    ui::{confirm::ConfirmResult, long_confirm::LongConfirm},
};

const TEXT: &str = "one two three four five six seven eight nine ten eleven twelve \
    thirteen fourteen fifteen sixteen seventeen eighteen nineteen twenty";

/// Press and release `button`, giving the prompt a frame of each.
fn press(p: &mut LongConfirm, button: Button) -> ConfirmResult {
    let mut b = Buttons::new([0, 1, 2, 3, 4, 5, 6, 7].map(ButtonPin::new));
    set_desktop_button(button as usize, true);
    let result = p.handle_input(&mut b, 1.0 / 12.0);
    set_desktop_button(button as usize, false);
    result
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
