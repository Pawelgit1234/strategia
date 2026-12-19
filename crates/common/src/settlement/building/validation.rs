use bevy::prelude::*;

use crate::{
    config::{BuildingSpecialConfig, GameConfig, MAX_BUILD_LEVEL, MIN_BUILDING_DISTANCE},
    settlement::{
        building::{
            components::{Building, BuildingType, TownHallRadius},
            signals::{BuildMessage, UpgradeMessage},
        },
        utils::{find_village_for_building, is_position_in_radius},
    },
    world::{components::Position, world_map::WorldMap},
};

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

pub fn validate_town_hall_rules<'a>(
    config: &GameConfig,
    request: &BuildMessage,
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
    message: &BuildMessage,
    world_map: &WorldMap,
    occupied: impl IntoIterator<Item = &'a Position>,
    town_halls: impl IntoIterator<Item = (&'a Position, &'a TownHallRadius, &'a Building)>,
) -> Result<(), BuildError> {
    let pos = message.position;

    if !world_map.is_land(pos.x, pos.y) {
        return Err(BuildError::NotLand);
    }

    if occupied
        .into_iter()
        .any(|p| is_position_in_radius(&p, &pos, MIN_BUILDING_DISTANCE))
    {
        return Err(BuildError::Occupied);
    }

    validate_town_hall_rules(config, message, &pos, town_halls)?;

    Ok(())
}

pub fn validate_upgrade_message(level: u8) -> Result<(), UpgradeError> {
    if level == MAX_BUILD_LEVEL {
        return Err(UpgradeError::MaxLevel);
    }

    Ok(())
}
