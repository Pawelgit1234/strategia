use bevy::prelude::*;

#[derive(Component, Copy, Clone, Debug, PartialEq, Eq)]
pub struct Position {
    pub x: usize,
    pub y: usize,
}

#[derive(Component)]
pub enum Object {
    Tree,
    Bush,
    Stone,
}
