//! The cat's own care can keep its needs up, but not past a ceiling, and
//! that ceiling falls when it's sick, hungry, lonely, or dirty.

#![cfg(feature = "desktop")]

use catode32_core::{
    context::{GameContext, StatId},
    led::Led,
};

fn well() -> GameContext {
    let mut ctx = GameContext::new(Led::new());
    ctx.fullness = 80.0;
    ctx.cleanliness = 80.0;
    ctx.affection = 80.0;
    ctx.sickness = 0.0;
    ctx.comfort = 10.0;
    // Start the care memory, as the game does within a few minutes.
    catode32_core::care_memory::tick(&mut ctx, catode32_core::care_memory::TICK_SECS);
    ctx
}

fn comfort_after_lots_of_self_care(ctx: &mut GameContext) -> f32 {
    for _ in 0..200 {
        ctx.apply_stat_changes(&[(StatId::Comfort, 5.0)]);
    }
    ctx.comfort
}

#[test]
fn self_care_stops_short_of_the_top() {
    let mut c = well();
    let top = comfort_after_lots_of_self_care(&mut c);
    assert!(top < 90.0, "self-care lifted comfort to {top}");
    // The player's care isn't held back.
    c.apply_care(catode32_core::care_memory::CareKind::Affection, &[(StatId::Comfort, 20.0)]);
    assert!(c.comfort > top);
}

#[test]
fn a_cat_in_a_bad_way_cant_keep_itself_comfortable() {
    let mut fine = well();
    let mut poorly = well();
    poorly.sickness = 5.0;
    poorly.fullness = 10.0;
    poorly.affection = 10.0;
    let a = comfort_after_lots_of_self_care(&mut fine);
    let b = comfort_after_lots_of_self_care(&mut poorly);
    assert!(b < a - 20.0, "well {a}, poorly {b}");
}
