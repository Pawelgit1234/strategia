use bevy::prelude::*;
use common::{
    config::GameConfig, settlement::building::{
        BuildRequest, Building, BuildingType, TownHallRadius, UpgradeRequest, spawn_building, validate_build_request, validate_upgrade_request,
    }, world::{
        components::{Object, Position},
        world_map::WorldMap,
    },
};

use crate::controls::interaction::{InteractionState, InteractionTarget};

pub fn building_from_key(key: KeyCode) -> Option<BuildingType> {
    match key {
        KeyCode::Digit1 => Some(BuildingType::TownHall),
        KeyCode::Digit2 => Some(BuildingType::Quarry),
        KeyCode::Digit3 => Some(BuildingType::Farm),
        KeyCode::Digit4 => Some(BuildingType::Sawmill),
        KeyCode::Digit5 => Some(BuildingType::Warehouse),
        KeyCode::Digit6 => Some(BuildingType::House),
        KeyCode::Digit7 => Some(BuildingType::Barracks),
        KeyCode::Digit8 => Some(BuildingType::Port),
        _ => None,
    }
}

pub fn handle_building_input(
    mut commands: Commands,
    keyboard: Res<ButtonInput<KeyCode>>,
    world_map: Res<WorldMap>,
    state: Res<InteractionState>,
    config: Res<GameConfig>,
    occupied: Query<&Position, Or<(With<Object>, With<Building>)>>,
    town_halls: Query<(&Position, &TownHallRadius)>
) {
    let Some(InteractionTarget::Tile(pos)) = state.selected else {
        return;
    };

    let Some(request) = keyboard.get_just_pressed().find_map(|key| {
        let building_type = building_from_key(*key)?;

        Some(BuildRequest {
            building_type,
            position: pos,
        })
    }) else {
        return;
    };

    if validate_build_request(&request, &world_map, occupied.iter(), town_halls.iter()).is_err() {
        return;
    }

    spawn_building(&mut commands, &request, &config);
}

pub fn handle_upgrading_input(
    keyboard: Res<ButtonInput<KeyCode>>,
    state: Res<InteractionState>,
    mut buildings: Query<(&mut Building, &mut Sprite)>,
) {
    let Some(InteractionTarget::Entity(entity, _)) = state.selected else {
        return;
    };

    if !keyboard.just_pressed(KeyCode::KeyU) {
        return;
    }

    let Ok((mut building, mut sprite)) = buildings.get_mut(entity) else {
        return;
    };

    let request = UpgradeRequest {
        level: building.level,
    };

    if validate_upgrade_request(&request).is_err() {
        return;
    }

    building.level += 1;

    let index = (building.building_type as usize * 3) + building.level as usize;
    if let Some(atlas) = sprite.texture_atlas.as_mut() {
        atlas.index = index;
    }
}
