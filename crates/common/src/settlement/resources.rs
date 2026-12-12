use bevy::prelude::*;
use serde::Deserialize;

/// Inventory and Capacity are separated components, because Objects (trees, bushes, stones)
/// do not need capacity.

#[derive(Component, Debug, Clone, Copy)]
pub struct Inventory {
    pub resources: Resources,
}

#[derive(Component, Debug, Clone, Copy)]
pub struct Capacity {
    pub resources: Resources,
}

#[derive(Debug, Clone, Copy, Default, Deserialize)]
pub struct Resources {
    pub wood: u32,
    pub stone: u32,
    pub food: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Deserialize)]
pub enum ResourceType {
    Wood,
    Stone,
    Food,
}
