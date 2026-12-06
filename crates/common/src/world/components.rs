use bevy::prelude::*;

#[derive(Component, Copy, Clone, Debug)]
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
