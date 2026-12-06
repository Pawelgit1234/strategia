use bevy::prelude::*;

use crate::controls::{
    camera::{move_camera, zoom_camera},
    world::{Hovered, detect_hover},
};

pub struct ControlsPlugin;

impl Plugin for ControlsPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, (move_camera, zoom_camera, detect_hover))
            .insert_resource(Hovered::new());
    }
}
