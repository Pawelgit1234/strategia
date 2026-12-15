use bevy::prelude::*;
use serde::Deserialize;

use crate::{
    config::{BuildingSpecialConfig, GameConfig, MAX_BUILD_LEVEL, MIN_BUILDING_DISTANCE}, player::LocalPlayer, settlement::{
        combat::Health,
        resources::{ResourceType, Resources, StorageCapacity, StorageInventory},
        village::Village,
    }, world::{components::Position, world_map::WorldMap},
};

#[derive(Component, Debug, Clone, Copy)]
pub struct Building {
    pub building_type: BuildingType,
    pub level: u8,
    pub village: Option<Entity>,
    pub upgrade_resources: Resources,
}

#[repr(u8)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Deserialize)]
pub enum BuildingType {
    TownHall,
    Quarry,
    Farm,
    Sawmill,
    Warehouse,
    House,
    Barracks,
    Port,
}

#[derive(Component, Debug, Clone, Copy)]
pub struct TownHallRadius(pub f32);

#[derive(Component, Debug, Clone, Copy)]
pub struct PopulationCapacity {
    pub current: u32,
    pub max: u32,
}

#[derive(Component, Debug, Clone, Copy)]
pub struct Production {
    pub resource: ResourceType,
    pub amount: u32,
}

#[derive(Debug, Clone, Copy)]
pub struct BuildRequest {
    pub building_type: BuildingType,
    pub position: Position,
}

#[derive(Debug, Clone, Copy)]
pub struct UpgradeRequest {
    pub level: u8,
}

#[derive(Debug)]
pub enum BuildError {
    NotLand,
    Occupied,
    OutsideTownHallRadius,
    TownHallRadiusOverlap,
}

#[derive(Debug)]
pub enum UpgradeError {
    MaxLevel,
}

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

pub fn validate_town_hall_rules<'a>(
    config: &GameConfig,
    request: &BuildRequest,
    pos: &Position,
    town_halls: impl IntoIterator<Item = (&'a Position, &'a TownHallRadius, &'a Building)>,
) -> Result<(), BuildError> {
    let is_town_hall = request.building_type == BuildingType::TownHall;

    let radius = if is_town_hall {
        match &config.buildings[&BuildingType::TownHall][MAX_BUILD_LEVEL as usize].special {
            BuildingSpecialConfig::TownHall { radius, .. } => radius * 2.0,
            _ => unreachable!("Invalid TownHall configuration"),
        }
    } else {
        return if find_village_for_building(pos, town_halls).is_some() {
            Ok(())
        } else {
            Err(BuildError::OutsideTownHallRadius)
        };
    };

    if town_halls
        .into_iter()
        .any(|(hall_pos, ..)| is_position_in_radius(hall_pos, &pos, radius))
    {
        return Err(BuildError::TownHallRadiusOverlap);
    }

    Ok(())
}

pub fn validate_build_request<'a>(
    config: &GameConfig,
    request: &BuildRequest,
    world_map: &WorldMap,
    occupied: impl IntoIterator<Item = &'a Position>,
    town_halls: impl IntoIterator<Item = (&'a Position, &'a TownHallRadius, &'a Building)>,
) -> Result<(), BuildError> {
    let pos = request.position;

    if !world_map.is_land(pos.x, pos.y) {
        return Err(BuildError::NotLand);
    }

    if occupied
        .into_iter()
        .any(|p| is_position_in_radius(&p, &pos, MIN_BUILDING_DISTANCE))
    {
        return Err(BuildError::Occupied);
    }

    validate_town_hall_rules(config, request, &pos, town_halls)?;

    Ok(())
}

pub fn validate_upgrade_request(request: &UpgradeRequest) -> Result<(), UpgradeError> {
    if request.level == MAX_BUILD_LEVEL {
        return Err(UpgradeError::MaxLevel);
    }

    Ok(())
}

pub fn spawn_building<'a>(
    commands: &mut Commands,
    request: &BuildRequest,
    config: &mut GameConfig,
    local_player: Entity,
    town_halls: impl IntoIterator<Item = (&'a Position, &'a TownHallRadius, &'a Building)>,
) {
    let village = if request.building_type == BuildingType::TownHall {
        let name = config.get_random_village_name().unwrap(); // TODO: remove unwrap
        Some(commands.spawn(Village { name, owner: local_player }).id())
    } else {
        find_village_for_building(&request.position, town_halls)
    };

    let level_config = &config.buildings[&request.building_type][0];

    let building = Building {
        building_type: request.building_type,
        level: 0,
        village,
        upgrade_resources: Resources::default(),
    };

    let health = Health {
        current: level_config.health,
        max: level_config.health,
    };

    let entity = commands.spawn((request.position, building, health)).id();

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
}
