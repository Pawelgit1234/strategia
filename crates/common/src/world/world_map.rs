use bevy::prelude::*;

pub type Tile = i8;

pub const DEEP_WATER: std::ops::Range<Tile> = -128..-70;
pub const MEDIUM_WATER: std::ops::Range<Tile> = -70..-35;
pub const SHALLOW_WATER: std::ops::Range<Tile> = -35..-10;
pub const SAND: std::ops::Range<Tile> = -10..-5;
pub const SOIL: std::ops::Range<Tile> = -5..20;
pub const FERTILE_SOIL: std::ops::Range<Tile> = 20..40;
pub const FOREST: std::ops::Range<Tile> = 40..55;
pub const ROCK: std::ops::Range<Tile> = 55..70;
pub const MOUNTAIN: std::ops::Range<Tile> = 70..90;
pub const SNOW_PEAK: std::ops::RangeInclusive<Tile> = 90..=127;

#[derive(Resource)]
pub struct WorldMap {
    pub width: usize,
    pub height: usize,
    tiles: Vec<Tile>,
}

impl WorldMap {
    pub fn new(width: usize, height: usize) -> Self {
        Self {
            width,
            height,
            tiles: vec![0; width * height],
        }
    }

    pub fn get(&self, x: usize, y: usize) -> Option<Tile> {
        if x >= self.width || y >= self.height {
            return None;
        }

        Some(self.tiles[y * self.width + x])
    }

    pub fn set(&mut self, x: usize, y: usize, tile: Tile) {
        if x < self.width && y < self.height {
            self.tiles[y * self.width + x] = tile;
        }
    }

    pub fn is_land(&self, x: usize, y: usize) -> bool {
        let Some(tile) = self.get(x, y) else {
            return false;
        };
        tile >= SAND.start
    }
}
