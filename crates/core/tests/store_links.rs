//! Store links can open the store on a given section, and Back from that
//! section goes to the store's top menu before leaving.

#![cfg(feature = "desktop")]

mod common;

use catode32_core::{
    input::Button,
    scene::{SceneId, SceneManager},
    scenes::store_scene::StoreSection,
};
use common::{fresh, own_buttons, press};

#[test]
fn section_link_opens_section_and_back_goes_to_store_top_first() {
    let _buttons = own_buttons();
    let mut ctx = fresh();
    ctx.pet_seed = 99;
    ctx.last_main_scene = SceneId::Kitchen;
    ctx.store_section = Some(StoreSection::Trips);

    let mut manager = SceneManager::new(&mut ctx, SceneId::Store);
    assert_eq!(ctx.store_section, None, "the store consumes the request on entry");

    assert_eq!(press(&mut manager, &mut ctx, Button::B), None, "first Back stays in the store");
    assert_eq!(
        press(&mut manager, &mut ctx, Button::B),
        Some(SceneId::Kitchen),
        "second Back leaves the store",
    );
}

#[test]
fn plain_store_entry_leaves_on_first_back() {
    let _buttons = own_buttons();
    let mut ctx = fresh();
    ctx.pet_seed = 99;
    ctx.last_main_scene = SceneId::Kitchen;

    let mut manager = SceneManager::new(&mut ctx, SceneId::Store);
    assert_eq!(press(&mut manager, &mut ctx, Button::B), Some(SceneId::Kitchen));
}
