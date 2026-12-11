use bevy::prelude::*;

#[derive(Component, Debug, Clone, Copy)]
pub struct Tribe {
    pub color: u32,
}

#[derive(Component, Debug, Clone, Copy)]
pub struct Village {
    pub tribe: Entity,
}
