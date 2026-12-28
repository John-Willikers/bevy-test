//! The menus, the in-game display and the win screen.

use bevy::prelude::*;

mod hints;
mod hud;
mod loading;
mod menu;
pub mod style;
mod toasts;
mod win;

pub struct UiPlugin;

impl Plugin for UiPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins((
            style::StylePlugin,
            hud::HudPlugin,
            toasts::ToastsPlugin,
            hints::HintsPlugin,
            menu::MenuPlugin,
            loading::LoadingPlugin,
            win::WinPlugin,
        ));
    }
}

/// Draw order of the root nodes: menus cover the in-game display, and pop-up
/// messages stay visible above the shop.
pub mod layer {
    pub const HUD: i32 = 0;
    pub const MENU: i32 = 10;
    pub const TOASTS: i32 = 20;
}

#[cfg(test)]
pub mod test_app {
    use std::time::Duration;

    use bevy::{prelude::*, state::app::StatesPlugin, time::TimeUpdateStrategy};

    use crate::core::{CorePlugin, GameState};

    /// The UI without a window, in `Playing`. Each update takes 0.1 s.
    pub fn playing() -> App {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, StatesPlugin, CorePlugin, super::UiPlugin))
            .init_resource::<ButtonInput<KeyCode>>()
            .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(
                100,
            )));
        enter(&mut app, GameState::Playing);
        app
    }

    pub fn enter(app: &mut App, state: GameState) {
        app.world_mut()
            .resource_mut::<NextState<GameState>>()
            .set(state);
        app.update();
    }

    pub fn state(app: &App) -> GameState {
        *app.world().resource::<State<GameState>>().get()
    }

    /// Presses a key for one update.
    pub fn tap(app: &mut App, key: KeyCode) {
        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .press(key);
        app.update();
        let mut keys = app.world_mut().resource_mut::<ButtonInput<KeyCode>>();
        keys.release(key);
        keys.clear();
    }
}
