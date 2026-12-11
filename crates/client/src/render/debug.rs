use bevy::{
    diagnostic::{DiagnosticsStore, FrameTimeDiagnosticsPlugin},
    prelude::*,
};
use common::{
    game_settings::GameSettings,
    world::{components::Object, world_map::WorldMap},
};

use crate::controls::interaction::InteractionState;

#[derive(Component)]
pub struct DebugText;

pub fn setup_debug_ui(mut commands: Commands) {
    commands.spawn((
        Text::new("Debug information"),
        TextFont {
            font_size: FontSize::Px(16.0),
            ..default()
        },
        TextColor(Color::WHITE),
        Node {
            position_type: PositionType::Absolute,
            top: Val::Px(10.0),
            left: Val::Px(10.0),
            ..default()
        },
        DebugText,
    ));
}

pub fn update_debug_ui(
    mut text_query: Query<&mut Text, With<DebugText>>,
    camera_query: Query<(&Transform, &Projection), With<Camera2d>>,
    object_query: Query<&Object>,
    settings: Res<GameSettings>,
    world: Res<WorldMap>,
    diagnostics: Res<DiagnosticsStore>,
    state: Res<InteractionState>,
) {
    let Ok(mut text) = text_query.single_mut() else {
        return;
    };

    let Ok((camera_transform, projection)) = camera_query.single() else {
        return;
    };

    // Camera
    let camera_position = camera_transform.translation;

    let zoom = match projection {
        Projection::Orthographic(projection) => projection.scale,
        _ => 1.0,
    };

    // Objects
    let mut trees = 0;
    let mut bushes = 0;
    let mut stones = 0;

    for object in &object_query {
        match object {
            Object::Tree => trees += 1,
            Object::Bush => bushes += 1,
            Object::Stone => stones += 1,
        }
    }

    let total_objects = trees + bushes + stones;

    // FPS

    let fps = diagnostics
        .get(&FrameTimeDiagnosticsPlugin::FPS)
        .and_then(|diagnostic| diagnostic.smoothed())
        .unwrap_or(0.0);

    text.0 = format!(
        "=== DEBUG ===\n\
        FPS: {:.1}\n\
        \n\
        [Camera]\n\
        Position: ({:?})\n\
        Zoom: {:.2}\n\
        \n\
        [World]\n\
        Size: {} x {}\n\
        Seed: {}\n\
        \n\
        [Objects]\n\
        Total: {}\n\
        Trees: {}\n\
        Bushes: {}\n\
        Stones: {}\n\
        \n\
        [State]\n\
        {:#?}\n",
        fps,
        camera_position,
        zoom,
        world.width,
        world.height,
        settings.seed,
        total_objects,
        trees,
        bushes,
        stones,
        state,
    );
}
