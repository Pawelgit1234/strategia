use bevy::prelude::*;
use common::{
    settlement::building::{Building, BuildingType},
    world::{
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

// TODO: вынести создание в отдельную фукнцию в common. Клиент отвечает только за клавиши. Эта
// функцию вообще не должна спавнить entity. По идеи, сейчас она будет вызывать функцию, что будет
// создовать энтити, а в будущем, вызывать функцию, что будет отправлять запрос на сервер на
// создание entity. => спросить chat gpt, как лучше это с архитектурной точки зрения сделать

pub fn handle_building_input(
    mut commands: Commands,
    keyboard: Res<ButtonInput<KeyCode>>,
    world_map: Res<WorldMap>,
    state: Res<InteractionState>,
    occupied: Query<&Position, Or<(With<Object>, With<Building>)>>,
) {
    for key in keyboard.get_just_pressed() {
        let Some(building_type) = building_from_key(*key) else {
            continue;
        };

        let Some(target) = state.selected else {
            return;
        };

        let InteractionTarget::Tile(pos) = target else {
            return;
        };

        if !world_map.is_land(pos.x, pos.y) {
            return;
        }

        let is_occupied = occupied.iter().any(|position| position == &pos);
        if is_occupied {
            continue;
        }

        commands.spawn((
            pos.clone(),
            Building {
                building_type,
                level: 0,
                village: None,
            },
        ));
    }
}

pub fn handle_upgrading_input() {}
