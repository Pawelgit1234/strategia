use bevy::prelude::*;

use crate::player::create_player;

pub struct SettlementPlugin;

impl Plugin for SettlementPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, create_player);
    }
}
