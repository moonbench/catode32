//! Plants left off every surface by a scene layout change are rehomed when
//! the scene opens: onto the same surface if it only moved layer, otherwise
//! down to the floor.

use catode32_core::{
    assets::plants::PotKind,
    context::GameContext,
    environment::Environment,
    gardening_ui::{rehome_stranded_plants, PlantSurface},
    led::Led,
    plant_system::{get_plant, place_empty_pot, PlantLayer},
    scene::SceneId,
};

const WORLD_W: i32 = 256;

/// A floor, and a shelf at y 36 that now sits on the background layer.
const SURFACES: &[PlantSurface] = &[
    PlantSurface { y_snap: 63, layer: PlantLayer::Foreground, x_min: 0, x_max: WORLD_W - 12 },
    PlantSurface { y_snap: 36, layer: PlantLayer::Background, x_min: 20, x_max: 104 },
];

fn ctx() -> GameContext {
    let mut ctx = GameContext::new(Led::new());
    ctx.plants.clear();
    ctx.pots = [1; 4];
    ctx
}

#[test]
fn a_plant_follows_its_shelf_to_another_layer() {
    let mut ctx = ctx();
    let id = place_empty_pot(&mut ctx, SceneId::Garage, PlantLayer::Midground, 50, 36, PotKind::Small).unwrap();

    rehome_stranded_plants(&mut ctx, SceneId::Garage, SURFACES, &Environment::new(WORLD_W));

    let p = get_plant(&ctx, id).unwrap();
    assert_eq!((p.layer, p.x, p.y_snap), (PlantLayer::Background, 50, 36));
}

#[test]
fn a_plant_whose_shelf_is_gone_lands_on_the_floor() {
    let mut ctx = ctx();
    let id = place_empty_pot(&mut ctx, SceneId::Garage, PlantLayer::Midground, 50, 29, PotKind::Small).unwrap();

    rehome_stranded_plants(&mut ctx, SceneId::Garage, SURFACES, &Environment::new(WORLD_W));

    let p = get_plant(&ctx, id).unwrap();
    assert_eq!((p.layer, p.y_snap), (PlantLayer::Foreground, 63));
}

#[test]
fn a_plant_follows_its_shelf_along_the_layer() {
    // The headboard moved right with the bed: same height, same layer.
    const MOVED: &[PlantSurface] = &[
        PlantSurface { y_snap: 63, layer: PlantLayer::Foreground, x_min: 0, x_max: WORLD_W - 12 },
        PlantSurface { y_snap: 12, layer: PlantLayer::Midground, x_min: 260, x_max: 264 },
    ];
    let mut ctx = ctx();
    ctx.pots = [2; 4];
    let id = place_empty_pot(&mut ctx, SceneId::Bedroom, PlantLayer::Midground, 208, 12, PotKind::Small).unwrap();
    let other = place_empty_pot(&mut ctx, SceneId::Bedroom, PlantLayer::Midground, 207, 12, PotKind::Small).unwrap();

    rehome_stranded_plants(&mut ctx, SceneId::Bedroom, MOVED, &Environment::new(WORLD_W));

    let p = get_plant(&ctx, id).unwrap();
    assert_eq!((p.layer, p.x, p.y_snap), (PlantLayer::Midground, 260, 12));
    // Only one fits on the spot it lands on: the other goes to the floor.
    let q = get_plant(&ctx, other).unwrap();
    assert_eq!((q.layer, q.y_snap), (PlantLayer::Foreground, 63));
}
