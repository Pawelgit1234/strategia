use bevy::prelude::*;
use serde::Deserialize;

use crate::settlement::resources::{ResourceType, Resources};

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
