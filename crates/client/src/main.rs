use bevy::prelude::*;

mod controls;
mod palette;
mod render;

use crate::controls::{move_camera, zoom_camera};
use crate::render::{render_objects, render_setup, render_world};

use common::settings::GameSettings;
use common::world::{
    generation::generate_world, object_atlas::load_object_atlases, world_map::WorldMap,
};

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
        .insert_resource(WorldMap::new(500, 500))
        .insert_resource(GameSettings::new(rand::random()))
        .add_systems(Startup, (load_object_atlases, render_setup, generate_world))
        .add_systems(PostStartup, (render_world, render_objects))
        .add_systems(Update, (move_camera, zoom_camera))
        .run();
}
