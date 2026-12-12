use bevy::prelude::*;
use serde::Deserialize;

use crate::{
    config::MAX_BUILD_LEVEL,
    world::{components::Position, world_map::WorldMap},
};

#[derive(Component, Debug, Clone, Copy)]
pub struct Building {
    pub building_type: BuildingType,
    pub level: u8,
    pub village: Option<Entity>,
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
}

#[derive(Debug)]
pub enum UpgradeError {
    MaxLevel,
}

pub fn create_building(request: BuildRequest) -> Building {
    Building {
        building_type: request.building_type,
        level: 0,
        village: None,
    }
}

pub fn validate_build_request<'a>(
    request: &BuildRequest,
    world_map: &WorldMap,
    occupied: impl IntoIterator<Item = &'a Position>,
) -> Result<(), BuildError> {
    let pos = request.position;

    if !world_map.is_land(pos.x, pos.y) {
        return Err(BuildError::NotLand);
    }

    if occupied.into_iter().any(|p| *p == pos) {
        return Err(BuildError::Occupied);
    }

    Ok(())
}

pub fn validate_upgrade_request(request: &UpgradeRequest) -> Result<(), UpgradeError> {
    if request.level == MAX_BUILD_LEVEL {
        return Err(UpgradeError::MaxLevel);
    }

    Ok(())
}
