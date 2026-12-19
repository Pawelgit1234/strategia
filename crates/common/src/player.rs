use bevy::prelude::*;

// TODO: 2.2 Вопрос: Клиент тоже должен валидировать, чтобы зря не слать запросы? Хорошая ли идея?
// 3. Выполни остальные todo

#[derive(Component, Debug, Clone)]
pub struct Player {
    pub nickname: String,
}

impl Player {
    fn new() -> Self {
        Self {
            nickname: String::from("foo"),
        }
    }
}

#[derive(Resource)]
pub struct LocalPlayer(pub Entity);

pub fn create_player(mut commands: Commands) {
    let player = commands
        .spawn(Player::new()) // TODO: change
        .id();

    commands.insert_resource(LocalPlayer(player));
}
