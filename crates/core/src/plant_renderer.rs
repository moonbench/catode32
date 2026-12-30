//! Per-layer plant draw helper. Scenes call
//! `draw_plants(ctx, renderer, layer)` directly inside their `draw()`
//! after the corresponding environment layer has been drawn.

use embedded_graphics::prelude::Point;

use crate::{
    assets::plants::{plant_sprite, pot_sprite, PotKind},
    context::GameContext,
    environment::Environment,
    plant_system::{display_stage, Plant, PlantLayer},
    render::{Renderer, Sprite, SpriteOpts},
    scene::SceneId,
};

const DISPLAY_WIDTH: i32 = 128;

/// Draw the pots and plants for one scene + one layer that stand on a
/// `y_snap` that `keep` says to. The plant with id
/// `hidden` (if any) is skipped, e.g. while it is being moved and drawn at
/// the placement cursor instead.
pub fn draw_plants_layer(
    ctx: &GameContext,
    renderer: &mut Renderer,
    env: &Environment,
    scene: SceneId,
    layer: PlantLayer,
    keep: fn(i32) -> bool,
    hidden: Option<u32>,
) {
    let offset = env.camera_offset(layer.to_env());
    for plant in ctx.plants.iter() {
        if plant.scene != scene || plant.layer != layer || Some(plant.id) == hidden || !keep(plant.y_snap) {
            continue;
        }
        draw_plant_at(renderer, plant, plant.x - offset, plant.y_snap);
    }
}

/// Draw the host's plants for one layer, as a guest on a visit sees them
/// (see [`crate::visit_world`]).
pub fn draw_shown_plants(
    renderer: &mut Renderer,
    env: &Environment,
    scene: SceneId,
    layer: PlantLayer,
    keep: fn(i32) -> bool,
    plants: &[crate::visit_world::ShownPlant],
) {
    let offset = env.camera_offset(layer.to_env());
    for shown in plants.iter().filter(|p| p.layer == layer && keep(p.y as i32)) {
        let plant = shown.to_plant(scene);
        draw_plant_at(renderer, &plant, plant.x - offset, plant.y_snap);
    }
}

/// Draw one plant (pot and plant sprite) with its pot's left edge at
/// `screen_x` and its base resting on `y_snap`.
pub fn draw_plant_at(renderer: &mut Renderer, plant: &Plant, screen_x: i32, y_snap: i32) {
    if screen_x + 30 < 0 || screen_x > DISPLAY_WIDTH {
        return;
    }

    let mut pot_h: i32 = 0;
    let mut pot_w: i32 = 0;
    if let Some(pot) = pot_sprite(plant.pot) {
        pot_h = pot.height as i32;
        pot_w = pot.width as i32;
        renderer.draw_sprite(
            pot,
            Point::new(screen_x, y_snap - pot_h),
            SpriteOpts {
                mirror_h: plant.mirror,
                ..Default::default()
            },
        );
    }

    // Ground plants have no pot, fall back to centering on the cursor x
    // with a small reference width so the seedling sits where it was placed.
    let center_x = if plant.pot == PotKind::Ground {
        screen_x
    } else {
        screen_x + pot_w / 2
    };

    if let Some(seed) = plant.seed {
        if let Some(spr) = plant_sprite(seed, display_stage(plant)) {
            draw_plant_sprite(renderer, spr, center_x, y_snap - pot_h, plant.mirror);
        }
    }
}

fn draw_plant_sprite(
    renderer: &mut Renderer,
    sprite: &'static Sprite,
    center_x: i32,
    base_y: i32,
    mirror: bool,
) {
    let pos = Point::new(
        center_x - (sprite.width as i32) / 2,
        base_y - sprite.height as i32,
    );
    renderer.draw_sprite(
        sprite,
        pos,
        SpriteOpts {
            mirror_h: mirror,
            ..Default::default()
        },
    );
}
