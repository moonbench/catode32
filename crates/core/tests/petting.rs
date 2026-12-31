#![cfg(feature = "desktop")]
//! Petting a cat through its rest: it stays as it is and carries on after.

use catode32_core::{
    behavior::{AffectionVariant, BehaviorId, BehaviorManager, NextBehavior, PlayVariant},
    context::GameContext,
    entities::character::Character,
    led::Led,
    storage,
};
use embedded_graphics::prelude::Point;

const DT: f32 = 0.1;

fn step(mgr: &mut BehaviorManager, ctx: &mut GameContext, cat: &mut Character) {
    mgr.update(ctx, cat, DT);
    cat.set_pose(mgr.current_pose());
}

/// A trusting, serene cat, a little way into its sleep.
fn asleep() -> (GameContext, Character, BehaviorManager) {
    // Waking saves; keep the desktop save image untouched.
    storage::lock();
    let mut ctx = GameContext::new(Led::new());
    ctx.affection = 90.0;
    ctx.comfort = 90.0;
    ctx.sociability = 90.0;
    ctx.courage = 90.0;
    ctx.serenity = 100.0;
    let mut cat = Character::new(Point::new(60, 60));
    let mut mgr = BehaviorManager::new();
    mgr.start(&mut ctx, &mut cat);
    mgr.trigger(NextBehavior::Sleeping, &mut ctx, &mut cat);
    for _ in 0..5000 {
        if mgr.current_id() == BehaviorId::Sleeping && mgr.current_progress() > 0.1 {
            break;
        }
        step(&mut mgr, &mut ctx, &mut cat);
    }
    assert!(cat.pose_id.asleep());
    (ctx, cat, mgr)
}

#[test]
fn a_sleeping_cat_is_petted_as_it_is_and_sleeps_on() {
    for care in [NextBehavior::Affection(AffectionVariant::Pets), NextBehavior::BeingGroomed] {
        let (mut ctx, mut cat, mut mgr) = asleep();
        ctx.medicine_pending = true;
        ctx.in_cat_bed = true;
        cat.draw_y_offset = -4;
        let (pose, progress) = (cat.pose_id, mgr.current_progress());

        let id = care.id();
        mgr.trigger(care, &mut ctx, &mut cat);
        assert_eq!(mgr.current_id(), id);
        for _ in 0..500 {
            if mgr.current_id() != id {
                break;
            }
            assert_eq!(mgr.current_pose(), pose);
            step(&mut mgr, &mut ctx, &mut cat);
        }
        assert_eq!(mgr.current_id(), BehaviorId::Sleeping);
        assert_eq!(mgr.current_pose(), pose);
        assert!(mgr.current_progress() >= progress);
        assert!(ctx.medicine_pending && ctx.in_cat_bed && cat.draw_y_offset == -4);
    }
}

/// Playing with it mid-petting ends the sleep it was petted through, paying
/// for that sleep just once (seen in the healing it does).
#[test]
fn playing_mid_petting_ends_the_sleep_once() {
    let sick = |petted: bool| {
        let (mut ctx, mut cat, mut mgr) = asleep();
        // Under the level that changes what it does.
        ctx.sickness = 1.5;
        if petted {
            mgr.trigger(NextBehavior::Affection(AffectionVariant::Pets), &mut ctx, &mut cat);
        }
        mgr.trigger(NextBehavior::Playing(PlayVariant::Hand, false), &mut ctx, &mut cat);
        assert_eq!(mgr.current_id(), BehaviorId::Playing);
        let once = ctx.sickness;
        mgr.leave(&mut ctx);
        assert_eq!(ctx.sickness, once);
        once
    };
    let plain = sick(false);
    assert!(plain < 1.5);
    assert_eq!(sick(true), plain);
}
