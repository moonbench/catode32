//! Desktop-only hooks for the headless balance simulator
//! (`crates/core/tests/balance.rs`). None of this exists on firmware.
//!
//! - A global switch that mutes the game's `println!` logging, which would
//!   otherwise print millions of lines over a simulated month.
//! - A per-thread observer that sees every stat change after damping, tagged
//!   with what caused it, so the simulator can attribute stat movement to
//!   behaviors and player actions.
//! - A per-thread input override that replaces the button snapshot in
//!   location scenes, so the simulator can steer a play session without
//!   going through the (wall-clock debounced) button layer.
//! - A per-thread training skill: while set, a training session's rounds
//!   are settled at that hit rate instead of being played with buttons.

use core::cell::{Cell, RefCell};
use core::sync::atomic::{AtomicBool, Ordering};

use crate::context::{InputSnapshot, StatId};

static LOG_QUIET: AtomicBool = AtomicBool::new(false);

/// Mute (or unmute) the game's `println!` logging for the whole process.
pub fn set_log_quiet(quiet: bool) {
    LOG_QUIET.store(quiet, Ordering::Relaxed);
}

pub fn log_quiet() -> bool {
    LOG_QUIET.load(Ordering::Relaxed)
}

/// Receives `(stat, applied delta, source)` for every stat change.
pub type StatObserver = Box<dyn FnMut(StatId, f32, &'static str)>;

std::thread_local! {
    static OBSERVER: RefCell<Option<StatObserver>> = const { RefCell::new(None) };
    static SOURCE: Cell<Option<&'static str>> = const { Cell::new(None) };
    static INPUT: Cell<Option<InputSnapshot>> = const { Cell::new(None) };
    static TRAINING_SKILL: Cell<Option<f32>> = const { Cell::new(None) };
    static MIND_STUB: Cell<bool> = const { Cell::new(false) };
}

/// Install (or with `None`, remove) this thread's stat observer.
pub fn set_stat_observer(observer: Option<StatObserver>) {
    OBSERVER.with(|o| *o.borrow_mut() = observer);
}

/// Label the stat changes made on this thread until cleared, overriding the
/// running behavior's name (e.g. "minigame:zoomies").
pub fn set_source(source: Option<&'static str>) {
    SOURCE.with(|s| s.set(source));
}

/// Called by `GameContext::apply_stat_changes` for each applied change.
/// `fixed` labels ignore the source override (metabolism ticks on whatever
/// the player happens to be doing).
pub(crate) fn notify_stat_change(stat: StatId, delta: f32, behavior: Option<&'static str>, fixed: bool) {
    OBSERVER.with(|o| {
        if let Some(cb) = o.borrow_mut().as_mut() {
            let over = if fixed { None } else { SOURCE.with(|s| s.get()) };
            let source = over.or(behavior).unwrap_or("unknown");
            cb(stat, delta, source);
        }
    });
}

std::thread_local! {
    static CREDIT: RefCell<Option<StatObserver>> = const { RefCell::new(None) };
}

/// Install (or remove) this thread's care-credit observer: sees what goes
/// into the slow stats' care memory, labeled like stat changes.
pub fn set_care_observer(observer: Option<StatObserver>) {
    CREDIT.with(|o| *o.borrow_mut() = observer);
}

/// Called by `care_memory` for every credit. `fixed` labels ignore the
/// source override, as for stat changes.
pub(crate) fn notify_care_credit(stat: StatId, amount: f32, label: Option<&'static str>, fixed: bool) {
    CREDIT.with(|o| {
        if let Some(cb) = o.borrow_mut().as_mut() {
            let over = if fixed { None } else { SOURCE.with(|s| s.get()) };
            let source = over.or(label).unwrap_or("unknown");
            cb(stat, amount, source);
        }
    });
}

/// Replace location-scene input with `input` on this thread until cleared.
pub fn set_input_override(input: Option<InputSnapshot>) {
    INPUT.with(|i| i.set(input));
}

pub(crate) fn input_override() -> Option<InputSnapshot> {
    INPUT.with(|i| i.get())
}

/// Settle training rounds at `skill` (0..=1, the share of rounds won) on
/// this thread until cleared, instead of reading buttons.
pub fn set_training_skill(skill: Option<f32>) {
    TRAINING_SKILL.with(|t| t.set(skill));
}

pub(crate) fn training_skill() -> Option<f32> {
    TRAINING_SKILL.with(|t| t.get())
}

/// Skip the cat's real problem solving (`spirit::mind`) on this thread: it
/// settles each problem with a roll instead, as it does with the screen
/// off, so the simulator doesn't spend its time hashing.
pub fn set_mind_stub(stub: bool) {
    MIND_STUB.with(|m| m.set(stub));
}

pub(crate) fn mind_stub() -> bool {
    MIND_STUB.with(|m| m.get())
}
