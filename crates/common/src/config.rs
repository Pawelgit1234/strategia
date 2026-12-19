use std::{collections::HashMap, fs};

use bevy::ecs::resource::Resource;
use serde::Deserialize;

use crate::settlement::{
    building::components::BuildingType,
    resources::{ResourceType, Resources},
};

pub const PERLIN_SCALE: f64 = 0.5;
pub const OBJECT_PERLIN_LIMIT: f64 = 0.8;

pub const TILE_SIZE: f32 = 16.0;
pub const OBJECT_SIZE: f32 = TILE_SIZE * 3.0;

pub const BRIGHTNESS_FACTOR: f32 = 0.05;

pub const CAMERA_SPEED: f32 = 2000.0;

/// Tree levels: 0, 1, 2
pub const MAX_BUILD_LEVEL: u8 = 2;

pub const MIN_BUILDING_DISTANCE: f32 = 6.0;

#[derive(Debug, Resource, Deserialize)]
pub struct GameConfig {
    pub buildings: HashMap<BuildingType, [BuildingLevelConfig; MAX_BUILD_LEVEL as usize + 1]>,
    pub world_size: (usize, usize),
    pub village_names: Vec<String>,
    pub seed: Option<u32>,
}

impl GameConfig {
    // TODO: доп проверка конфигурации,
    // чтобы только у TownHall был BuildingSpecialConfig::TownHall и т.д.
    pub fn load() -> Result<Self, Box<dyn std::error::Error>> {
        let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../assets/config.ron");

        let content = fs::read_to_string(path)?;
        let mut config: Self = ron::from_str(&content)?;

        if config.seed.is_none() {
            config.seed = Some(rand::random());
        }

        Ok(config)
    }

    pub fn get_random_village_name(&mut self) -> Option<String> {
        if self.village_names.is_empty() {
            return None;
        }

        let index = rand::random_range(0..self.village_names.len());
        Some(self.village_names.swap_remove(index))
    }
}

#[derive(Debug, Deserialize)]
pub struct BuildingLevelConfig {
    pub health: u32,
    pub cost: Resources,
    pub construction_time: f32,
    pub special: BuildingSpecialConfig,
}

#[derive(Debug, Deserialize)]
pub enum BuildingSpecialConfig {
    TownHall {
        radius: f32,
        population_capacity: u32,
        storage_capacity: Resources,
    },
    Production {
        capacity: Resources,
        resource: ResourceType,
        amount: u32,
    },
    Storage {
        capacity: Resources,
    },
    Housing {
        population_capacity: u32,
    },
}
