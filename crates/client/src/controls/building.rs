use bevy::prelude::*;
use common::settlement::building::{
    components::BuildingType,
    signals::{BuildMessage, UpgradeMessage},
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
    keyboard: Res<ButtonInput<KeyCode>>,
    state: Res<InteractionState>,
    mut messages: MessageWriter<BuildMessage>,
) {
    let Some(InteractionTarget::Tile(pos)) = state.selected else {
        return;
    };

    let Some(message) = keyboard.get_just_pressed().find_map(|key| {
        let building_type = building_from_key(*key)?;

        Some(BuildMessage {
            building_type,
            position: pos,
        })
    }) else {
        return;
    };

    messages.write(message);
}

pub fn handle_upgrading_input(
    keyboard: Res<ButtonInput<KeyCode>>,
    state: Res<InteractionState>,
    mut messages: MessageWriter<UpgradeMessage>,
) {
    let Some(InteractionTarget::Entity(entity, _)) = state.selected else {
        return;
    };

    if !keyboard.just_pressed(KeyCode::KeyU) {
        return;
    }

    // let Ok((mut building, mut sprite)) = buildings.get_mut(entity) else {
    //     return;
    // };

    messages.write(UpgradeMessage { entity });

    // if validate_upgrade_request(&request).is_err() {
    //     return;
    // }
    //
    // building.level += 1;
    //
    // // TODO: change town hall radius
    //
    // let index = (building.building_type as usize * 3) + building.level as usize;
    // if let Some(atlas) = sprite.texture_atlas.as_mut() {
    //     atlas.index = index;
    // }
}
