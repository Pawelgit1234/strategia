use bevy::prelude::*;
use common::{
    config::{OBJECT_SIZE, TILE_SIZE},
    world::components::Position,
};

use crate::{
    controls::interaction::{InteractionState, InteractionTarget},
    palette::{HOVER_COLOR, PRESSING_COLOR, SELECTION_COLOR},
};

#[derive(Component)]
pub struct HoverHighlight;

#[derive(Component)]
pub struct SelectionHighlight;

#[derive(Component)]
pub struct PressingHighlight;

pub fn setup_highlights(mut commands: Commands) {
    // Hover
    commands.spawn((
        Sprite::default(),
        Transform::from_xyz(0.0, 0.0, 10.0),
        Visibility::Hidden,
        HoverHighlight,
    ));

    // Selection
    commands.spawn((
        Sprite::default(),
        Transform::from_xyz(0.0, 0.0, 11.0),
        Visibility::Hidden,
        SelectionHighlight,
    ));

    // Pressing
    commands.spawn((
        Sprite::default(),
        Transform::from_xyz(0.0, 0.0, 12.0),
        Visibility::Hidden,
        PressingHighlight,
    ));
}

fn update_highlight(
    target: Option<InteractionTarget>,
    objects: &Query<&Position>,
    transform: &mut Transform,
    sprite: &mut Sprite,
    visibility: &mut Visibility,
    color: Color,
) {
    let Some(target) = target else {
        *visibility = Visibility::Hidden;
        return;
    };

    let (position, size) = match target {
        InteractionTarget::Tile(tile) => (tile, TILE_SIZE),
        InteractionTarget::Entity(entity, _) => {
            let Ok(position) = objects.get(entity) else {
                *visibility = Visibility::Hidden;
                return;
            };

            (*position, OBJECT_SIZE)
        }
    };

    transform.translation.x = position.x as f32 * TILE_SIZE;
    transform.translation.y = position.y as f32 * TILE_SIZE;

    sprite.custom_size = Some(Vec2::splat(size));
    sprite.color = color;

    *visibility = Visibility::Visible;
}

pub fn update_hover_highlight(
    state: Res<InteractionState>,
    objects: Query<&Position>,
    highlight: Single<(&mut Transform, &mut Sprite, &mut Visibility), With<HoverHighlight>>,
) {
    let (mut transform, mut sprite, mut visibility) = highlight.into_inner();

    update_highlight(
        state.hovered,
        &objects,
        &mut transform,
        &mut sprite,
        &mut visibility,
        HOVER_COLOR,
    );
}

pub fn update_selection_highlight(
    state: Res<InteractionState>,
    objects: Query<&Position>,
    highlight: Single<(&mut Transform, &mut Sprite, &mut Visibility), With<SelectionHighlight>>,
) {
    let (mut transform, mut sprite, mut visibility) = highlight.into_inner();

    update_highlight(
        state.selected,
        &objects,
        &mut transform,
        &mut sprite,
        &mut visibility,
        SELECTION_COLOR,
    );
}

pub fn update_pressing_highlight(
    state: Res<InteractionState>,
    highlight: Single<
        (&mut Transform, &mut Sprite, &mut Visibility),
        With<PressingHighlight>,
    >,
) {
    let (mut transform, mut sprite, mut visibility) = highlight.into_inner();

    let selection_pos = match state.selected {
        Some(InteractionTarget::Tile(position)) => position,
        Some(InteractionTarget::Entity(_, position)) => position,
        None => {
            *visibility = Visibility::Hidden;
            return;
        }
    };

    let Some(pressing_pos) = state.pressed else {
        *visibility = Visibility::Hidden;
        return;
    };

    let min_x = selection_pos.x.min(pressing_pos.x);
    let min_y = selection_pos.y.min(pressing_pos.y);

    let max_x = selection_pos.x.max(pressing_pos.x);
    let max_y = selection_pos.y.max(pressing_pos.y);

    let width = max_x - min_x + 1;
    let height = max_y - min_y + 1;

    transform.translation.x =
        (min_x as f32 + (width as f32 - 1.0) / 2.0) * TILE_SIZE;

    transform.translation.y =
        (min_y as f32 + (height as f32 - 1.0) / 2.0) * TILE_SIZE;

    sprite.color = PRESSING_COLOR;
    sprite.custom_size = Some(Vec2::new(
        width as f32 * TILE_SIZE,
        height as f32 * TILE_SIZE,
    ));

    *visibility = Visibility::Visible;
}
