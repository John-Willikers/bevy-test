use avian3d::prelude::*;
use bevy::prelude::*;

mod audio;
mod carry;
mod catalogue;
mod core;
mod dev_tools;
#[cfg(debug_assertions)]
mod gallery;
mod models;
mod packing;
mod player;
mod save;
mod shelving;
mod shop;
mod spawning;
mod test_scene;
mod ui;
mod warehouse;

fn main() -> AppExit {
    #[cfg(debug_assertions)]
    if let Some(department) = gallery::requested(std::env::args()) {
        return gallery::run(department);
    }

    App::new()
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                title: "Warehouse Tidy-Up".into(),
                ..default()
            }),
            ..default()
        }))
        .add_plugins((
            PhysicsPlugins::default(),
            dev_tools::DevToolsPlugin,
            core::CorePlugin,
            models::ModelsPlugin,
            test_scene::TestScenePlugin,
        ))
        .add_plugins((
            warehouse::WarehousePlugin,
            player::PlayerPlugin,
            spawning::SpawningPlugin,
            carry::CarryPlugin,
            packing::PackingPlugin,
            shop::ShopPlugin,
            shelving::ShelvingPlugin,
            ui::UiPlugin,
            audio::AudioPlugin,
            save::SavePlugin,
        ))
        .run()
}
