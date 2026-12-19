use bevy::prelude::*;

use crate::{
    game_set::GameSet,
    player::create_player,
    settlement::building::{
        signals::{BuildMessage, UpgradeMessage},
        spawning::process_building_messages,
    },
};

pub struct SettlementPlugin;

impl Plugin for SettlementPlugin {
    fn build(&self, app: &mut App) {
        app.add_message::<BuildMessage>()
            .add_message::<UpgradeMessage>()
            .add_systems(Startup, create_player)
            .add_systems(Update, process_building_messages.in_set(GameSet::Logic));
    }
}
