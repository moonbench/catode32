//! The kitchen's water bowl stands on the midground, behind the cat's
//! floor, so it slides against the floor as the camera pans. A drinking cat
//! stays lined up with it.

#![cfg(feature = "desktop")]

use catode32_core::{
    behavior::{BehaviorId, NextBehavior},
    context::GameContext,
    environment::Layer,
    input::{ButtonPin, Buttons},
    led::Led,
    scene::{SceneId, SceneManager},
    storage,
};

const DT: f32 = 0.1;

/// The cat's screen x, less the bowl's.
fn cat_from_bowl(manager: &mut SceneManager, ctx: &GameContext) -> i32 {
    let (layer, bowl_x) = ctx.water_bowl.expect("the kitchen has a water bowl");
    let room = manager.location_mut().unwrap();
    let cat = room.character.pos.x - room.environment.camera_offset(Layer::Foreground);
    cat - (bowl_x - room.environment.camera_offset(layer))
}

#[test]
fn a_drinking_cat_stays_at_the_bowl_as_the_view_pans() {
    storage::lock();
    let mut ctx = GameContext::new(Led::new());
    ctx.pet_seed = 7;
    let mut manager = SceneManager::new(&mut ctx, SceneId::Kitchen);
    let mut b = Buttons::new([0, 1, 2, 3, 4, 5, 6, 7].map(ButtonPin::new));
    assert!(matches!(ctx.water_bowl, Some((Layer::Midground, _))));

    let room = manager.location_mut().unwrap();
    room.behaviors.trigger(NextBehavior::Drinking, &mut ctx, &mut room.character);

    // Walk over until it's lapping.
    let mut lapping = false;
    for _ in 0..400 {
        manager.update(&mut ctx, &mut b, DT);
        let room = manager.location_mut().unwrap();
        assert_eq!(room.behaviors.current_id(), BehaviorId::Drinking, "gave up on the bowl");
        if room.behaviors.current_progress() > 0.0 {
            lapping = true;
            break;
        }
    }
    assert!(lapping, "never got to the bowl");
    let at = cat_from_bowl(&mut manager, &ctx);
    assert!(at.abs() <= 31, "lapping {}px from the bowl", at);

    // Pan right across the room, then back: the cat keeps its place.
    for cam in [40, 120, 200, 60] {
        manager.location_mut().unwrap().environment.set_camera(cam);
        manager.update(&mut ctx, &mut b, DT);
        assert_eq!(manager.location_mut().unwrap().behaviors.current_id(), BehaviorId::Drinking);
        assert_eq!(cat_from_bowl(&mut manager, &ctx), at, "camera {}", cam);
    }
}
