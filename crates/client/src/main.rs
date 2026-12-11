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

use common::game_settings::GameSettings;
use common::world::{generation::generate_world, world_map::WorldMap};

use crate::controls::plugin::ControlsPlugin;
use crate::render::plugin::RenderPlugin;

fn main() {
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
        .add_plugins((ControlsPlugin, RenderPlugin))
        .insert_resource(WorldMap::new(500, 500))
        .insert_resource(GameSettings::new(rand::random()))
        .add_systems(Startup, generate_world)
        .run();
}
