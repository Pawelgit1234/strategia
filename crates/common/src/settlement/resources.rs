use bevy::prelude::*;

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

#[derive(Debug, Clone, Copy, Default)]
pub struct Resources {
    pub wood: u32,
    pub stone: u32,
    pub food: u32,
}
