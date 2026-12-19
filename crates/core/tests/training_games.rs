//! Training is a short game: the gains follow the score, the costs follow
//! the time put in, and the game waits while a menu is open.

#![cfg(feature = "desktop")]

use std::cell::RefCell;
use std::rc::Rc;

use catode32_core::{
    behavior::{BehaviorId, BehaviorManager, NextBehavior, TrainingKind},
    context::{GameContext, StatId},
    entities::character::Character,
    led::Led,
    sim_hooks, storage,
};
use embedded_graphics::prelude::Point;

const DT: f32 = 1.0 / 12.0;
const KINDS: [TrainingKind; 4] = [
    TrainingKind::Fitness,
    TrainingKind::Intelligence,
    TrainingKind::Behavior,
    TrainingKind::Sociability,
];

/// What training paid: (stat, amount) from stat changes and care credits.
type Paid = Rc<RefCell<Vec<(StatId, f32)>>>;

struct Session {
    ctx: GameContext,
    character: Character,
    mgr: BehaviorManager,
    paid: Paid,
}

impl Session {
    fn start(kind: TrainingKind) -> Self {
        storage::lock();
        let mut ctx = GameContext::new(Led::new());
        // Well above the refusal thresholds, so the cat always plays.
        ctx.energy = 80.0;
        ctx.focus = 80.0;
        ctx.courage = 80.0;
        ctx.sociability = 80.0;
        ctx.sickness = 0.0;
        ctx.input.focused = true;
        let paid: Paid = Rc::default();
        for set in [sim_hooks::set_stat_observer, sim_hooks::set_care_observer] {
            let p = paid.clone();
            set(Some(Box::new(move |stat, amount, source| {
                if source == "training" {
                    p.borrow_mut().push((stat, amount));
                }
            })));
        }
        let mut character = Character::new(Point::new(64, 60));
        let mut mgr = BehaviorManager::new();
        mgr.start(&mut ctx, &mut character);
        mgr.trigger(NextBehavior::Training(kind), &mut ctx, &mut character);
        assert_eq!(mgr.current_id(), BehaviorId::Training);
        Self { ctx, character, mgr, paid }
    }

    fn step(&mut self) {
        self.mgr.update(&mut self.ctx, &mut self.character, DT);
    }

    fn training(&self) -> bool {
        self.mgr.current_id() == BehaviorId::Training
    }

    /// Play until training ends; false if it's still going after `secs`.
    fn run_out(&mut self, secs: f32) -> bool {
        for _ in 0..(secs / DT) as usize {
            if !self.training() {
                return true;
            }
            self.step();
        }
        !self.training()
    }

    fn paid(&self, stat: StatId) -> f32 {
        self.paid.borrow().iter().filter(|(s, _)| *s == stat).map(|(_, a)| a).sum()
    }

    fn gains(&self) -> f32 {
        self.paid.borrow().iter().map(|(_, a)| a.max(0.0)).sum()
    }
}

impl Drop for Session {
    fn drop(&mut self) {
        sim_hooks::set_stat_observer(None);
        sim_hooks::set_care_observer(None);
        sim_hooks::set_training_skill(None);
    }
}

/// With a menu open the game doesn't move on, however long it's left.
#[test]
fn game_waits_while_a_menu_is_open() {
    for kind in KINDS {
        let mut s = Session::start(kind);
        s.ctx.input.focused = false;
        for _ in 0..(120.0 / DT) as usize {
            s.step();
        }
        assert!(s.training(), "{kind:?} ended behind a menu");
        assert_eq!(s.mgr.current_progress(), 0.0, "{kind:?} moved on behind a menu");
    }
}

/// Every game times out its rounds, so a session nobody plays still ends.
/// It tires the cat but trains nothing.
#[test]
fn unplayed_session_ends_and_only_tires() {
    for kind in KINDS {
        let mut s = Session::start(kind);
        assert!(s.run_out(180.0), "{kind:?} never ended without input");
        assert_eq!(s.gains(), 0.0, "{kind:?} paid gains for no hits");
        assert!(s.paid(StatId::Energy) < 0.0, "{kind:?} cost no energy");
    }
}

/// Rounds won pay the gains; stopping with B halfway pays a smaller share.
#[test]
fn won_rounds_pay_and_quitting_pays_less() {
    let mut full = Session::start(TrainingKind::Intelligence);
    sim_hooks::set_training_skill(Some(1.0));
    assert!(full.run_out(180.0));
    let full_gain = full.paid(StatId::Intelligence);
    assert!(full_gain > 0.0);
    drop(full);

    let mut half = Session::start(TrainingKind::Intelligence);
    sim_hooks::set_training_skill(Some(1.0));
    while half.mgr.current_progress() < 0.5 {
        assert!(half.training());
        half.step();
    }
    half.ctx.input.b_just_pressed = true;
    half.step();
    assert!(!half.training(), "B didn't stop the session");
    let half_gain = half.paid(StatId::Intelligence);
    assert!(half_gain > 0.0 && half_gain < full_gain, "quit paid {half_gain}, full {full_gain}");
}
