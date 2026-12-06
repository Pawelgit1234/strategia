use bevy::prelude::*;

#[derive(Component, Debug, Clone, Copy)]
pub struct Tribe;

#[derive(Component, Debug, Clone, Copy)]
pub struct Village {
    pub tribe: Entity,
}

#[derive(Component, Debug, Clone, Copy)]
pub struct Building {
    pub building_type: BuildingType,
    pub level: u8,
    pub village: Option<Entity>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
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
pub struct Villager {
    /// house the villager lives in
    pub residence: Option<Entity>,

    /// building the villager works in
    pub workplace: Option<Entity>,

    /// villagers profession
    pub profession: Option<Profession>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Profession {
    Mason,
    Farmer,
    Lumberjack,
    Master,
    Soldier,
}

#[derive(Component, Debug, Clone, Copy)]
pub struct Inventory {
    pub resources: Resources,
}

#[derive(Component, Debug, Clone, Copy)]
pub struct Capacity {
    pub resources: Resources,
}

#[derive(Debug, Clone, Copy, Default)]
pub struct Resources {
    pub wood: u32,
    pub stone: u32,
    pub food: u32,
}
