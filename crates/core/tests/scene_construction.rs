//! Scenes are built in place (`ActiveScene::write_from_id`) so the firmware
//! never holds a scene-sized temporary on its small stack. That code writes
//! the enum's tag and payload by hand, so check it builds exactly the
//! variant `from_id` does, for every scene, and that swapping through all
//! of them in a `SceneManager` (drop in place, rebuild in place) works.

#![cfg(feature = "desktop")]

use core::mem::{discriminant, MaybeUninit};

use catode32_core::{
    context::GameContext,
    led::Led,
    scene::{SceneId, SceneManager},
    scenes::ActiveScene,
};

fn all_scenes() -> Vec<SceneId> {
    (0..=u8::MAX).map_while(SceneId::from_u8).collect()
}

#[test]
fn in_place_construction_matches_by_value_for_every_scene() {
    for id in all_scenes() {
        let mut slot = MaybeUninit::uninit();
        let in_place = ActiveScene::write_from_id(&mut slot, id);
        let by_value = ActiveScene::from_id(id);
        assert_eq!(discriminant(in_place), discriminant(&by_value), "{id:?}");
        // SAFETY: `write_from_id` initialised the slot; drop it like a value.
        unsafe { slot.assume_init_drop() };
    }
}

#[test]
fn swapping_through_every_scene_rebuilds_each_in_place() {
    let mut ctx = GameContext::new(Led::new());
    ctx.pet_seed = 99;
    let mut manager = SceneManager::new(&mut ctx, SceneId::Inside);
    for id in all_scenes() {
        manager.swap_to(&mut ctx, id);
        assert_eq!(manager.current_id(), id);
    }
    manager.swap_to(&mut ctx, SceneId::Inside);
    assert_eq!(manager.current_id(), SceneId::Inside);
}
