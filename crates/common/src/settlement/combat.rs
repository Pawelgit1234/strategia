use bevy::prelude::*;

#[derive(Debug, Clone, Copy, Component)]
pub struct Health {
    pub current: u32,
    pub max: u32,
}

#[derive(Debug, Clone, Copy, Component)]
pub struct Damage {
    pub damage: u32,
}
