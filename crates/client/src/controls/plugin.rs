use bevy::prelude::*;
use common::game_set::GameSet;

use crate::controls::{
    building::{handle_building_input, handle_upgrading_input},
    camera::{move_camera, zoom_camera},
    interaction::{InteractionState, detect_hover, detect_pressed, detect_selection},
};

pub struct ControlsPlugin;

impl Plugin for ControlsPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            Update,
            (
                move_camera,
                zoom_camera,
                detect_hover,
                detect_selection,
                detect_pressed,
                handle_building_input,
                handle_upgrading_input,
            )
                .chain()
                .in_set(GameSet::Input),
        )
        .insert_resource(InteractionState::new());
    }
}
