use bevy::prelude::*;

use crate::render::{
    atlas::load_object_atlases, debug::{setup_debug_ui, update_debug_ui}, hover::{setup_hover_highlights, update_object_highlight, update_tile_highlight}, render::{render_objects, render_setup, render_world},
};

pub struct RenderPlugin;

impl Plugin for RenderPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            Startup,
            (
                load_object_atlases,
                render_setup,
                setup_debug_ui,
                setup_hover_highlights,
            ),
        )
        .add_systems(PostStartup, (render_world, render_objects))
        .add_systems(Update, (update_debug_ui, update_tile_highlight, update_object_highlight));
    }
}
