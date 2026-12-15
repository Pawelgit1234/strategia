use crate::{controls::building, palette::Palette, render::atlas::ObjectAtlases};
use bevy::{asset::RenderAssetUsages, prelude::*, render::render_resource::Extent3d, state::commands};
use common::{
    config::{BRIGHTNESS_FACTOR, GameConfig, OBJECT_SIZE, PERLIN_SCALE, TILE_SIZE}, settlement::{building::{Building, TownHallRadius}, village::{self, Village}}, world::{
        components::{Object, Position},
        world_map::{
            DEEP_WATER, FERTILE_SOIL, FOREST, MEDIUM_WATER, MOUNTAIN, ROCK, SAND, SHALLOW_WATER,
            SNOW_PEAK, SOIL, Tile,
        },
    },
};

use noise::{NoiseFn, Worley};

use common::world::world_map::WorldMap;

pub fn setup_render(mut commands: Commands) {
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
        Palette::DarkBlue as u32
    } else if MEDIUM_WATER.contains(&tile) {
        Palette::Blue as u32
    } else if SHALLOW_WATER.contains(&tile) {
        Palette::LightBlue as u32
    } else if SAND.contains(&tile) {
        Palette::Yellow as u32
    } else if SOIL.contains(&tile) {
        Palette::LightGreen as u32
    } else if FERTILE_SOIL.contains(&tile) {
        Palette::Green as u32
    } else if FOREST.contains(&tile) {
        Palette::DarkGreen as u32
    } else if ROCK.contains(&tile) {
        Palette::Gray as u32
    } else if MOUNTAIN.contains(&tile) {
        Palette::DarkGray as u32
    } else if SNOW_PEAK.contains(&tile) {
        Palette::White as u32
    } else {
        Palette::Black as u32
    }
}

pub fn render_world(
    mut commands: Commands,
    world: Res<WorldMap>,
    config: Res<GameConfig>,
    mut images: ResMut<Assets<Image>>,
) {
    let overlay = Worley::new(config.seed.unwrap());

    let mut image_data = Vec::with_capacity(world.width * world.height * 4);

    for y in (0..world.height).rev() {
        for x in 0..world.width {
            let Some(tile) = world.get(x, y) else {
                image_data.extend_from_slice(&[0, 0, 0, 0]);
                continue;
            };

            let base_color = get_terrain_color(tile);
            let color = worley_color(&overlay, base_color, x, y);

            image_data.extend_from_slice(&color.to_srgba().to_u8_array());
        }
    }

    let image = Image::new(
        Extent3d {
            width: world.width as u32,
            height: world.height as u32,
            depth_or_array_layers: 1,
        },
        bevy::render::render_resource::TextureDimension::D2,
        image_data,
        bevy::render::render_resource::TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::MAIN_WORLD | RenderAssetUsages::RENDER_WORLD,
    );

    let image_handle = images.add(image);
    commands.spawn((
        Sprite {
            image: image_handle,
            custom_size: Some(Vec2::new(
                world.width as f32 * TILE_SIZE,
                world.height as f32 * TILE_SIZE,
            )),
            ..default()
        },
        Transform::from_xyz(
            (world.width as f32 - 1.0) * TILE_SIZE / 2.0,
            (world.height as f32 - 1.0) * TILE_SIZE / 2.0,
            0.0,
        ),
    ));
}

pub fn render_objects(
    mut commands: Commands,
    query: Query<(Entity, &Position, &Object), Without<Sprite>>,
    atlases: Res<ObjectAtlases>,
) {
    for (entity, position, object) in &query {
        let (image, layout, count) = match object {
            Object::Tree => (
                atlases.trees_image.clone(),
                atlases.trees_layout.clone(),
                16,
            ),
            Object::Bush => (
                atlases.bushes_image.clone(),
                atlases.bushes_layout.clone(),
                16,
            ),
            Object::Stone => (
                atlases.stones_image.clone(),
                atlases.stones_layout.clone(),
                16,
            ),
        };

        let index = rand::random_range(0..count);

        commands.entity(entity).insert((
            Sprite {
                image,
                texture_atlas: Some(TextureAtlas { layout, index }),
                custom_size: Some(Vec2::splat(OBJECT_SIZE)),
                ..default()
            },
            Transform::from_xyz(
                position.x as f32 * TILE_SIZE,
                position.y as f32 * TILE_SIZE,
                -(position.y as f32) * 0.001 + 1.0,
            ),
        ));
    }
}

pub fn render_buildings(
    mut commands: Commands,
    query: Query<(Entity, &Position, &Building), Without<Sprite>>,
    atlases: Res<ObjectAtlases>,
) {
    for (entity, position, building) in &query {
        let index = (building.building_type as u8 * 3) + building.level;

        commands.entity(entity).insert((
            Sprite {
                image: atlases.buildings_image.clone(),
                texture_atlas: Some(TextureAtlas {
                    layout: atlases.buildings_layout.clone(),
                    index: index.into(),
                }),
                ..default()
            },
            Transform::from_xyz(
                position.x as f32 * TILE_SIZE,
                position.y as f32 * TILE_SIZE,
                -(position.y as f32) * 0.001 + 1.0,
            ),
        ));
    }
}

#[derive(Component)]
pub struct VillageNameLabel;

pub fn render_village_names(
    mut commands: Commands,
    town_halls: Query<(Entity, &Building), Added<TownHallRadius>>,
    villages: Query<&Village>,
) {
    for (entity, building) in &town_halls {
        let Some(village_entity) = building.village else {
            continue;
        };

        let Ok(village) = villages.get(village_entity) else {
            continue;
        };

        commands.entity(entity).with_children(|parent| {
            parent.spawn((
                Text2d::new(village.name.clone()),
                Transform::from_xyz(0.0, 30.0, 1.0), // TODO: make standart for z axis
                VillageNameLabel,
            ));
        });

    }
}
