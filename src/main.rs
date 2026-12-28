use avian3d::prelude::*;
use bevy::prelude::*;

mod dev_tools;

fn main() -> AppExit {
    App::new()
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                title: "Warehouse Tidy-Up".into(),
                ..default()
            }),
            ..default()
        }))
        .add_plugins((PhysicsPlugins::default(), dev_tools::DevToolsPlugin))
        .run()
}
