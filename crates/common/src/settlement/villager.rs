use bevy::prelude::*;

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
