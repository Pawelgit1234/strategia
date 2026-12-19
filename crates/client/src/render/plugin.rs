use bevy::prelude::*;
use common::game_set::{GameSet, StartupSet};

use crate::render::{
    atlas::load_object_atlases,
    debug::{setup_debug_ui, update_debug_ui},
    highlight::{
        setup_highlights, update_hover_highlight, update_pressing_highlight,
        update_selection_highlight,
    },
    render::{on_town_hall_created, render_buildings, render_objects, render_world, setup_render},
};

pub struct RenderPlugin;

impl Plugin for RenderPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            Startup,
            (
                load_object_atlases,
                setup_render,
                setup_debug_ui,
                setup_highlights,
                render_world,
            )
                .in_set(StartupSet::Rendering),
        )
        .add_systems(
            Update,
            (
                update_debug_ui,
                update_hover_highlight,
                update_selection_highlight,
                update_pressing_highlight,
                render_objects,
                render_buildings,
            )
                .in_set(GameSet::Rendering),
        )
        .add_observer(on_town_hall_created);
    }
}
