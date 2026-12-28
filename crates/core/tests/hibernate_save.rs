//! Hibernating saves first only when the player has something new they'd
//! miss: purchases, plants, scores. Stats and wear alone don't count.

#![cfg(feature = "desktop")]

mod common;

use catode32_core::{context::GameContext, save_marks::SaveMarks};
use common::maxed::maxed_context;

/// Whether `change`, made after a save, is worth another one.
fn worth_saving(change: impl FnOnce(&mut GameContext)) -> bool {
    let mut ctx = maxed_context();
    // Room for things to go up as well as down.
    ctx.food_stock = [5; catode32_core::context::FOOD_ITEM_COUNT];
    ctx.toys[0].durability = 5;
    ctx.accessories[0].condition = 5;
    ctx.telescope = false;
    let saved = SaveMarks::capture(&ctx);
    change(&mut ctx);
    saved.worth_saving(&SaveMarks::capture(&ctx))
}

#[test]
fn drift_is_not_worth_saving() {
    assert!(!worth_saving(|_| {}), "nothing changed");
    assert!(!worth_saving(|c| {
        c.fullness = 12.0;
        c.coins += 3;
        c.day_number += 1;
        c.wifi_familiar.clear();
        c.ble_recent.clear();
    }));
    assert!(!worth_saving(|c| c.food_stock[0] -= 1), "ate something");
    assert!(!worth_saving(|c| {
        c.toys[0].durability -= 1;
        c.accessories[0].condition -= 1;
    }), "wear");
    assert!(!worth_saving(|c| {
        c.plants[0].age_hours += 5;
        c.plants[0].water_debt += 1.0;
    }), "plants growing");
    assert!(!worth_saving(|c| c.plants.swap(0, 1)), "plant order");
}

#[test]
fn player_progress_is_worth_saving() {
    assert!(worth_saving(|c| c.food_stock[0] += 1), "bought food");
    assert!(worth_saving(|c| {
        c.food_stock[0] += 1;
        c.food_stock[1] -= 1;
    }), "bought one food, ate another");
    assert!(worth_saving(|c| c.toys[0].durability += 1), "repaired a toy");
    assert!(worth_saving(|c| c.accessories[0].condition += 1), "repaired an accessory");
    assert!(worth_saving(|c| c.telescope = true), "bought the telescope");
    assert!(worth_saving(|c| c.plants[0].x += 1), "moved a plant");
    assert!(worth_saving(|c| { c.plants.pop(); }), "removed a plant");
    assert!(worth_saving(|c| c.snake_high_score += 1), "new high score");
    assert!(worth_saving(|c| c.maze_best_time -= 1), "faster maze time");
}
