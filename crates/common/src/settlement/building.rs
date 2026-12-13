use bevy::prelude::*;
use serde::Deserialize;

use crate::{
    config::{BuildingSpecialConfig, GameConfig, MAX_BUILD_LEVEL, MIN_BUILDING_DISTANCE}, settlement::{
        combat::Health,
        resources::{ResourceType, Resources, StorageCapacity, StorageInventory},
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
}

#[derive(Debug)]
pub enum UpgradeError {
    MaxLevel,
}

pub fn is_position_in_radius(
    center: &Position,
    target: &Position,
    radius: f32,
) -> bool {
    let dx = (center.x as f32 + 0.5) - (target.x as f32 + 0.5);
    let dy = (center.y as f32 + 0.5) - (target.y as f32 + 0.5);

    dx * dx + dy * dy <= radius * radius
}

pub fn validate_build_request<'a>(
    request: &BuildRequest,
    world_map: &WorldMap,
    occupied: impl IntoIterator<Item = &'a Position>,
    town_halls: impl IntoIterator<Item = (&'a Position, &'a TownHallRadius)>,
) -> Result<(), BuildError> {
    let pos = request.position;

    if !world_map.is_land(pos.x, pos.y) {
        return Err(BuildError::NotLand);
    }

    if occupied.into_iter().any(|p| {
        is_position_in_radius(&p, &pos, MIN_BUILDING_DISTANCE)
    }) {
        return Err(BuildError::Occupied);
    }


    if request.building_type != BuildingType::TownHall {
        let in_town_hall_radius = town_halls.into_iter().any(|(hall_pos, radius)| {
            is_position_in_radius(hall_pos, &pos, radius.0)
        });

        if !in_town_hall_radius {
            return Err(BuildError::OutsideTownHallRadius);
        }
    }

    Ok(())
}

pub fn validate_upgrade_request(request: &UpgradeRequest) -> Result<(), UpgradeError> {
    if request.level == MAX_BUILD_LEVEL {
        return Err(UpgradeError::MaxLevel);
    }

    Ok(())
}

pub fn spawn_building(commands: &mut Commands, request: &BuildRequest, config: &GameConfig) {
    let building = Building {
        building_type: request.building_type,
        level: 0,
        village: None,
        upgrade_resources: Resources::default(),
    };
    let health = Health {
        current: config.buildings[&request.building_type][0].health,
        max: config.buildings[&request.building_type][0].health,
    };

    let entity = commands.spawn((request.position, building, health)).id();

    match config.buildings[&request.building_type][0].special {
        BuildingSpecialConfig::TownHall {
            radius,
            population_capacity,
            storage_capacity,
        } => {
            commands.entity(entity).insert((
                TownHallRadius(radius),
                PopulationCapacity {
                    max: population_capacity,
                    current: 0,
                },
                StorageCapacity(storage_capacity),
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
                    resource: resource,
                    amount: amount,
                },
                StorageCapacity(capacity),
                StorageInventory(Resources::default()),
            ));
        }

        BuildingSpecialConfig::Storage { capacity } => {
            commands.entity(entity).insert((
                StorageCapacity(capacity),
                StorageInventory(Resources::default()),
            ));
        }

        BuildingSpecialConfig::Housing {
            population_capacity,
        } => {
            commands.entity(entity).insert(PopulationCapacity {
                max: population_capacity,
                current: 0,
            });
        }
    }
}
