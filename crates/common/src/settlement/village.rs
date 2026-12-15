use bevy::prelude::*;

#[derive(Component, Debug, Clone)]
pub struct Village {
    /// Player who owns the village
    pub owner: Entity,

    /// Name of the village
    pub name: String,
}
