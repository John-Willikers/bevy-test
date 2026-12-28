//! The cover over the room while items are put on the floor.

use bevy::prelude::*;

use super::style::{self, CREAM, INK, SOFT_INK};
use crate::core::GameState;

pub struct LoadingPlugin;

impl Plugin for LoadingPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(OnEnter(GameState::Loading), spawn_cover);
    }
}

fn spawn_cover(mut commands: Commands) {
    commands
        .spawn((
            Name::new("Loading Cover"),
            style::overlay(GameState::Loading),
            children![(
                Node {
                    flex_direction: FlexDirection::Column,
                    align_items: AlignItems::Center,
                    row_gap: px(12),
                    ..default()
                },
                children![
                    style::label("Opening the warehouse...", 40.0, INK),
                    style::label("Mind your step in there!", 18.0, SOFT_INK),
                ],
            )],
        ))
        // Nothing of the room shows through.
        .insert(BackgroundColor(CREAM));
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ui::test_app::{enter, playing};

    #[test]
    fn the_cover_hides_the_room_only_while_loading() {
        let mut app = playing();
        let covers = |app: &mut App| -> Vec<BackgroundColor> {
            app.world_mut()
                .query::<(&Name, &BackgroundColor)>()
                .iter(app.world())
                .filter(|(name, _)| name.as_str() == "Loading Cover")
                .map(|(_, background)| *background)
                .collect()
        };
        enter(&mut app, GameState::Loading);
        assert_eq!(covers(&mut app), [BackgroundColor(CREAM)]);
        assert!(CREAM.is_fully_opaque());
        enter(&mut app, GameState::Playing);
        assert!(covers(&mut app).is_empty());
    }
}
