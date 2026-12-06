use bevy::prelude::*;
use common::{
    config::{OBJECT_SIZE, TILE_SIZE},
    world::{components::Position, world_map::WorldMap},
};

#[derive(Resource, Default)]
pub struct Hovered {
    pub tile: Option<Position>,
    pub entity: Option<Entity>,
}

impl Hovered {
    pub fn new() -> Self {
        Self {
            tile: None,
            entity: None,
        }
    }
}

fn cursor_world_position(
    window: Single<&Window>,
    camera: Single<(&Camera, &GlobalTransform)>,
) -> Option<Vec2> {
    let cursor_position = window.cursor_position()?;

    let (camera, camera_transform) = *camera;

    camera
        .viewport_to_world_2d(camera_transform, cursor_position)
        .ok()
}

pub fn detect_hover(
    window: Single<&Window>,
    camera: Single<(&Camera, &GlobalTransform)>,
    world: Res<WorldMap>,
    objects: Query<(Entity, &Position)>,
    mut hovered: ResMut<Hovered>,
) {
    hovered.tile = None;
    hovered.entity = None;

    let Some(cursor) = cursor_world_position(window, camera) else {
        return;
    };

    let x = ((cursor.x + TILE_SIZE / 2.0) / TILE_SIZE).floor() as isize;
    let y = ((cursor.y + TILE_SIZE / 2.0) / TILE_SIZE).floor() as isize;

    if x < 0 || y < 0 {
        return;
    }

    let tile = Position {
        x: x as usize,
        y: y as usize,
    };

    if world.get(tile.x, tile.y).is_none() {
        return;
    }

    hovered.tile = Some(tile);

    hovered.entity = objects
        .iter()
        .find(|(_, position)| {
            let center = Vec2::new(position.x as f32 * TILE_SIZE, position.y as f32 * TILE_SIZE);

            let half_size = OBJECT_SIZE / 2.0;

            cursor.x >= center.x - half_size
                && cursor.x < center.x + half_size
                && cursor.y >= center.y - half_size
                && cursor.y < center.y + half_size
        })
        .map(|(entity, _)| entity);
}
