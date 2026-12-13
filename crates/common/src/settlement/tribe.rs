use bevy::prelude::*;

#[derive(Component, Debug, Clone)]
pub struct Tribe {
    pub name: String,
}

#[derive(Component, Debug, Clone)]
pub struct Village {
    pub tribe: Entity,
    pub name: String,
}
