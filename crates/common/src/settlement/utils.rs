use crate::{
    settlement::building::components::{Building, TownHallRadius},
    world::components::Position,
};
use bevy::prelude::*;

pub fn is_position_in_radius(center: &Position, target: &Position, radius: f32) -> bool {
    let dx = (center.x as f32 + 0.5) - (target.x as f32 + 0.5);
    let dy = (center.y as f32 + 0.5) - (target.y as f32 + 0.5);

    dx * dx + dy * dy <= radius * radius
}

pub fn find_village_for_building<'a>(
    pos: &Position,
    town_halls: impl IntoIterator<Item = (&'a Position, &'a TownHallRadius, &'a Building)>,
) -> Option<Entity> {
    town_halls
        .into_iter()
        .find_map(|(hall_pos, radius, building)| {
            (is_position_in_radius(hall_pos, pos, radius.0)).then_some(building.village?)
        })
}
