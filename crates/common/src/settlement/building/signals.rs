use bevy::prelude::*;

use crate::{settlement::building::components::BuildingType, world::components::Position};

#[derive(Message, Debug, Clone, Copy)]
pub struct BuildMessage {
    pub building_type: BuildingType,
    pub position: Position,
}

#[derive(Message, Debug, Clone, Copy)]
pub struct UpgradeMessage {
    pub entity: Entity,
}

#[derive(EntityEvent, Debug)]
pub struct TownHallCreated {
    pub entity: Entity,
    pub village: Entity,
}
