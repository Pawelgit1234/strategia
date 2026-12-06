use bevy::prelude::*;
use common::{config::{OBJECT_SIZE, TILE_SIZE}, world::components::Position};

use crate::controls::world::Hovered;

#[derive(Component)]
pub struct TileHighlight;

#[derive(Component)]
pub struct ObjectHighlight;

pub fn setup_hover_highlights(mut commands: Commands) {
    commands.spawn((
        Sprite {
            color: Color::srgba(1.0, 1.0, 1.0, 0.25),
            custom_size: Some(Vec2::splat(TILE_SIZE)),
            ..default()
        },
        Transform::from_xyz(0.0, 0.0, 10.0),
        Visibility::Hidden,
        TileHighlight,
    ));

    commands.spawn((
        Sprite {
            color: Color::srgba(1.0, 1.0, 0.0, 0.25),
            custom_size: Some(Vec2::splat(OBJECT_SIZE)),
            ..default()
        },
        Transform::from_xyz(0.0, 0.0, 11.0),
        Visibility::Hidden,
        ObjectHighlight,
    ));
}

pub fn update_tile_highlight(
    hovered: Res<Hovered>,
    mut query: Single<(&mut Transform, &mut Visibility), With<TileHighlight>>,
) {
    let (mut transform, mut visibility) = query.into_inner();

    match hovered.tile {
        Some(tile) => {
            transform.translation.x = tile.x as f32 * TILE_SIZE;
            transform.translation.y = tile.y as f32 * TILE_SIZE;
            *visibility = Visibility::Visible;
        }
        None => *visibility = Visibility::Hidden
    }
}

pub fn update_object_highlight(
    hovered: Res<Hovered>,
    objects: Query<&Position>,
    mut query: Single<(&mut Transform, &mut Visibility), With<ObjectHighlight>>,
) {
    let (mut transform, mut visibility) = query.into_inner();

    let position = hovered.entity
        .and_then(|entity| objects.get(entity).ok());

    match position {
        Some(position) => {
            transform.translation.x = position.x as f32 * TILE_SIZE;
            transform.translation.y = position.y as f32 * TILE_SIZE;
            *visibility = Visibility::Visible;
        }
        None => *visibility = Visibility::Hidden,
    }
}
