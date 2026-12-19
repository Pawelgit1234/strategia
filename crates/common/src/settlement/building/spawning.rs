use bevy::prelude::*;

use crate::{
    config::{BuildingSpecialConfig, GameConfig},
    player::LocalPlayer,
    settlement::{
        building::{
            components::{Building, BuildingType, PopulationCapacity, Production, TownHallRadius},
            signals::{BuildMessage, TownHallCreated, UpgradeMessage},
            validation::{validate_build_request, validate_upgrade_message},
        },
        combat::Health,
        resources::{Resources, StorageCapacity, StorageInventory},
        utils::find_village_for_building,
        village::Village,
    },
    world::{
        components::{Object, Position},
        world_map::WorldMap,
    },
};

pub fn process_building_messages(
    mut messages: MessageReader<BuildMessage>,
    mut commands: Commands,
    mut config: ResMut<GameConfig>,
    world_map: Res<WorldMap>,
    local_player: Res<LocalPlayer>,
    occupied: Query<&Position, Or<(With<Object>, With<Building>)>>,
    town_halls: Query<(&Position, &TownHallRadius, &Building)>,
) {
    for request in messages.read() {
        if validate_build_request(
            &config,
            &request,
            &world_map,
            occupied.iter(),
            town_halls.iter(),
        )
        .is_err()
        {
            continue;
        }

        spawn_building(
            &mut commands,
            request,
            &mut config,
            local_player.0,
            town_halls.iter(),
        );
    }
}

pub fn process_upgrade_messages(
    mut messages: MessageReader<UpgradeMessage>,
    buildings: Query<&Building>,
) {
    for request in messages.read() {
        let Ok(building) = buildings.get(request.entity) else {
            continue;
        };

        if validate_upgrade_message(building.level).is_err() {
            continue;
        }

        // TODO: upgrade
    }
}

pub fn spawn_building<'a>(
    commands: &mut Commands,
    message: &BuildMessage,
    config: &mut GameConfig,
    local_player: Entity,
    town_halls: impl IntoIterator<Item = (&'a Position, &'a TownHallRadius, &'a Building)>,
) {
    let village = if message.building_type == BuildingType::TownHall {
        let name = config.get_random_village_name().unwrap(); // TODO: remove unwrap
        Some(
            commands
                .spawn(Village {
                    name,
                    owner: local_player,
                })
                .id(),
        )
    } else {
        find_village_for_building(&message.position, town_halls)
    };

    let level_config = &config.buildings[&message.building_type][0];

    let building = Building {
        building_type: message.building_type,
        level: 0,
        village,
        upgrade_resources: Resources::default(),
    };

    let health = Health {
        current: level_config.health,
        max: level_config.health,
    };

    let entity = commands.spawn((message.position, building, health)).id();

    match &level_config.special {
        BuildingSpecialConfig::TownHall {
            radius,
            population_capacity,
            storage_capacity,
        } => {
            commands.entity(entity).insert((
                TownHallRadius(*radius),
                PopulationCapacity {
                    max: *population_capacity,
                    current: 0,
                },
                StorageCapacity(*storage_capacity),
                StorageInventory(Resources::default()),
            ));
        }

        BuildingSpecialConfig::Production {
            resource,
            amount,
            capacity,
        } => {
            commands.entity(entity).insert((
                Production {
                    resource: *resource,
                    amount: *amount,
                },
                StorageCapacity(*capacity),
                StorageInventory(Resources::default()),
            ));
        }

        BuildingSpecialConfig::Storage { capacity } => {
            commands.entity(entity).insert((
                StorageCapacity(*capacity),
                StorageInventory(Resources::default()),
            ));
        }

        BuildingSpecialConfig::Housing {
            population_capacity,
        } => {
            commands.entity(entity).insert(PopulationCapacity {
                max: *population_capacity,
                current: 0,
            });
        }
    }

    if message.building_type == BuildingType::TownHall {
        if let Some(village) = village {
            commands.trigger(TownHallCreated { entity, village });
        }
    }
}
