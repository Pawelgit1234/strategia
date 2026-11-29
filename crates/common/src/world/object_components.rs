use bevy::prelude::*;

#[derive(Component)]
pub struct ObjectPosition {
    pub x: usize,
    pub y: usize,
}

#[derive(Component)]
pub enum WorldObject {
    Tree,
    Bush,
}
