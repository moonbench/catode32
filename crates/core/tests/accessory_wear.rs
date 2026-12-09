//! Accessories: owning, wearing, the wear roll after each full rest (later
//! rests in a day counting less), and repair.

use catode32_core::{
    assets::accessories::{AccessoryId, ALL_ACCESSORIES},
    context::{accessory_wear_chance, GameContext, ACCESSORY_MAX_CONDITION},
    led::Led,
    scene::SceneId,
};

fn ctx_wearing(id: AccessoryId) -> GameContext {
    let mut ctx = GameContext::new(Led::new());
    assert!(ctx.add_accessory(id));
    assert!(ctx.wear_accessory(Some(id)));
    ctx
}

fn condition(ctx: &GameContext, id: AccessoryId) -> u16 {
    ctx.find_accessory(id).unwrap().condition
}

#[test]
fn only_owned_wearable_accessories_can_be_worn() {
    let mut ctx = GameContext::new(Led::new());
    assert!(!ctx.wear_accessory(Some(AccessoryId::Cape)), "not owned");
    assert_eq!(ctx.accessory_worn, None);

    assert!(ctx.add_accessory(AccessoryId::Cape));
    assert!(!ctx.add_accessory(AccessoryId::Cape), "one of each");
    assert!(ctx.wear_accessory(Some(AccessoryId::Cape)));
    assert!(ctx.wear_accessory(None));
    assert_eq!(ctx.accessory_worn, None);

    ctx.accessories[0].condition = 0;
    assert!(ctx.accessory_is_damaged(AccessoryId::Cape));
    assert!(!ctx.wear_accessory(Some(AccessoryId::Cape)), "too damaged");

    assert!(ctx.repair_accessory(AccessoryId::Cape));
    assert_eq!(condition(&ctx, AccessoryId::Cape), ACCESSORY_MAX_CONDITION);
    assert!(ctx.wear_accessory(Some(AccessoryId::Cape)));
}

#[test]
fn later_rests_in_a_day_wear_less() {
    for &id in ALL_ACCESSORIES {
        for room in [SceneId::Outside, SceneId::Inside, SceneId::Bedroom] {
            let mut prev = accessory_wear_chance(id, room, 0);
            assert!(prev > 0.0 && prev <= 1.0);
            let mut day = prev;
            for rest in 1..=255u8 {
                let c = accessory_wear_chance(id, room, rest);
                assert!(c <= prev, "{id:?} rest {rest} wears more than the one before");
                prev = c;
                day += c;
            }
            // However much it sleeps, a day adds up to a few first rests.
            assert!(day < 5.0 * accessory_wear_chance(id, room, 0) + 1e-6);
        }
    }
}

#[test]
fn the_rest_count_starts_over_each_day() {
    let mut ctx = ctx_wearing(AccessoryId::Tie);
    ctx.day_number = 10;
    for _ in 0..3 {
        ctx.wear_accessory_after_rest();
    }
    assert_eq!((ctx.accessory_wear_day, ctx.accessory_rests_today), (Some(10), 3));
    ctx.day_number = 11;
    ctx.wear_accessory_after_rest();
    assert_eq!((ctx.accessory_wear_day, ctx.accessory_rests_today), (Some(11), 1));
}

#[test]
fn rough_rooms_and_delicate_items_wear_faster() {
    let tie = |room| accessory_wear_chance(AccessoryId::Tie, room, 0);
    assert!(tie(SceneId::Outside) > tie(SceneId::Inside));
    assert!(tie(SceneId::Inside) > tie(SceneId::Bedroom));
    let inside = |id| accessory_wear_chance(id, SceneId::Inside, 0);
    assert!(inside(AccessoryId::Flower) > inside(AccessoryId::Tie));
    assert!(inside(AccessoryId::Tie) > inside(AccessoryId::Scarf));
}

#[test]
fn nothing_wears_when_nothing_is_worn() {
    let mut ctx = ctx_wearing(AccessoryId::Tie);
    ctx.wear_accessory(None);
    for day in 0..400 {
        ctx.day_number = day;
        ctx.wear_accessory_after_rest();
    }
    assert_eq!(condition(&ctx, AccessoryId::Tie), ACCESSORY_MAX_CONDITION);
}

#[test]
fn a_worn_out_accessory_comes_off() {
    let mut ctx = ctx_wearing(AccessoryId::Bowtie);
    ctx.last_main_scene = SceneId::Garage;
    ctx.accessories[0].condition = 1;
    let mut day = 0;
    while ctx.accessory_worn.is_some() {
        day += 1;
        assert!(day < 10_000, "never wore out");
        ctx.day_number = day;
        ctx.wear_accessory_after_rest();
    }
    assert!(ctx.accessory_is_damaged(AccessoryId::Bowtie));
    // Still owned, waiting for a repair.
    assert!(ctx.find_accessory(AccessoryId::Bowtie).is_some());
}

#[test]
fn accessory_ids_round_trip() {
    for &id in ALL_ACCESSORIES {
        assert_eq!(AccessoryId::from_id(id.id()), Some(id));
    }
    assert_eq!(AccessoryId::from_id(0xFF), None);
}
