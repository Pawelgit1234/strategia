use crate::palette::{
    BLACK, BLUE, DARK_BLUE, DARK_GRAY, DARK_GREEN, GRAY, GREEN, LIGHT_BLUE, LIGHT_GREEN, WHITE,
    YELLOW,
};
use bevy::prelude::*;
use common::{
    config::{BRIGHTNESS_FACTOR, PERLIN_SCALE, TILE_SIZE},
    settings::GameSettings,
    world::{
        object_atlas::ObjectAtlases,
        object_components::{ObjectPosition, WorldObject},
        world_map::{
            DEEP_WATER, FERTILE_SOIL, FOREST, MEDIUM_WATER, MOUNTAIN, ROCK, SAND, SHALLOW_WATER,
            SNOW_PEAK, SOIL, Tile,
        },
    },
};

use noise::{NoiseFn, Worley};

use common::world::world_map::WorldMap;

// TODO: trees and bushes on ferile land
// TODO: debug text on side in monocraft
// TODO: optimize => to much entities => make one picture instead of tousands of sprites

pub fn render_setup(mut commands: Commands) {
    commands.spawn(Camera2d);
}

fn worley_color(overlay: &Worley, color: u32, x: usize, y: usize) -> Color {
    let value = overlay.get([x as f64 * PERLIN_SCALE, y as f64 * PERLIN_SCALE]) as f32;

    let brightness = (1.0 + value * BRIGHTNESS_FACTOR).clamp(0.5, 1.5);

    let mut hsva = Hsva::from(Color::srgb_u32(color));

    hsva.value = (hsva.value * brightness).clamp(0.0, 1.0);

    Color::from(hsva)
}

fn get_terrain_color(tile: Tile) -> u32 {
    if DEEP_WATER.contains(&tile) {
        DARK_BLUE
    } else if MEDIUM_WATER.contains(&tile) {
        BLUE
    } else if SHALLOW_WATER.contains(&tile) {
        LIGHT_BLUE
    } else if SAND.contains(&tile) {
        YELLOW
    } else if SOIL.contains(&tile) {
        LIGHT_GREEN
    } else if FERTILE_SOIL.contains(&tile) {
        GREEN
    } else if FOREST.contains(&tile) {
        DARK_GREEN
    } else if ROCK.contains(&tile) {
        GRAY
    } else if MOUNTAIN.contains(&tile) {
        DARK_GRAY
    } else if SNOW_PEAK.contains(&tile) {
        WHITE
    } else {
        BLACK
    }
}

pub fn render_world(mut commands: Commands, world: Res<WorldMap>, settings: Res<GameSettings>) {
    let overlay = Worley::new(settings.seed);

    for y in 0..world.height {
        for x in 0..world.width {
            let Some(tile) = world.get(x, y) else {
                continue;
            };

            let base_color = get_terrain_color(tile);
            let color = worley_color(&overlay, base_color, x, y);

            commands.spawn((
                Sprite {
                    color,
                    custom_size: Some(Vec2::splat(TILE_SIZE)),
                    ..default()
                },
                Transform::from_xyz(x as f32 * TILE_SIZE, y as f32 * TILE_SIZE, 0.0),
            ));
        }
    }
}

pub fn render_objects(
    mut commands: Commands,
    query: Query<(&ObjectPosition, &WorldObject)>,
    atlases: Res<ObjectAtlases>,
) {
    for (position, object) in &query {
        let (image, layout, count) = match object {
            WorldObject::Tree => (
                atlases.trees_image.clone(),
                atlases.trees_layout.clone(),
                16,
            ),

            WorldObject::Bush => (
                atlases.bushes_image.clone(),
                atlases.bushes_layout.clone(),
                16,
            ),
        };

        let index = rand::random_range(0..count);

        commands.spawn((
            Sprite {
                image,
                texture_atlas: Some(TextureAtlas { layout, index }),
                ..default()
            },
            Transform::from_xyz(
                position.x as f32 * TILE_SIZE,
                position.y as f32 * TILE_SIZE,
                position.y as f32 * 0.001,
            ),
        ));
    }
}
