use bevy::prelude::*;

// TODO: 1. допилить до того состояния, чтобы деревня создовалась с именем >
// 2. Почистить код, разложить на файлы (особенно building.rs)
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
        .spawn(Player {
            nickname: String::from("Foo"),
        }) // TODO: change
        .id();

    commands.insert_resource(LocalPlayer(player));
}
