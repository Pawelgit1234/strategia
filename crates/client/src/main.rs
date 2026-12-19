use bevy::diagnostic::FrameTimeDiagnosticsPlugin;
use bevy::prelude::*;

mod palette;
mod render {
    pub mod atlas;
    pub mod debug;
    pub mod highlight;
    pub mod plugin;
    pub mod render;
}
mod controls {
    pub mod building;
    pub mod camera;
    pub mod interaction;
    pub mod plugin;
}

use common::config::GameConfig;
use common::game_set::{GameSet, StartupSet};
use common::game_state::GameState;
use common::settlement::plugin::SettlementPlugin;
use common::world::{generation::generate_world, world_map::WorldMap};

use crate::controls::plugin::ControlsPlugin;
use crate::render::plugin::RenderPlugin;

fn main() {
    let config = GameConfig::load().expect("Failed to load game config");

    App::new()
        .add_plugins(
            DefaultPlugins
                .set(AssetPlugin {
                    file_path: "../../assets".to_string(),
                    ..default()
                })
                .set(ImagePlugin::default_nearest()),
        )
        .add_plugins(FrameTimeDiagnosticsPlugin::default())
        .add_plugins((ControlsPlugin, RenderPlugin, SettlementPlugin))
        .insert_resource(WorldMap::new(config.world_size.0, config.world_size.1))
        .insert_resource(config)
        .init_state::<GameState>()
        .configure_sets(
            Startup,
            (StartupSet::WorldGeneration, StartupSet::Rendering)
                .chain()
                .run_if(in_state(GameState::Loading)),
        )
        .configure_sets(
            Update,
            (GameSet::Input, GameSet::Logic, GameSet::Rendering)
                .chain()
                .run_if(in_state(GameState::Playing)),
        )
        .add_systems(Startup, generate_world.in_set(StartupSet::WorldGeneration))
        .add_systems(Startup, |mut next_state: ResMut<NextState<GameState>>| {
            next_state.set(GameState::Playing)
        })
        .run();
}
