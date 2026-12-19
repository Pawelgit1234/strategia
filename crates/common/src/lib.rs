pub mod config;
pub mod game_set;
pub mod game_state;
pub mod player;

pub mod world {
    pub mod components;
    pub mod generation;
    pub mod world_map;
}

pub mod settlement {
    pub mod building {
        pub mod components;
        pub mod signals;
        pub mod spawning;
        pub mod validation;
    }
    pub mod combat;
    pub mod plugin;
    pub mod resources;
    pub mod utils;
    pub mod village;
    pub mod villager;
}
