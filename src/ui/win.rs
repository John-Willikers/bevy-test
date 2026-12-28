//! The play time and the win screen that shows it.

use std::time::Duration;

use bevy::{prelude::*, ui_widgets::observe};

use super::{
    menu::enter_playing,
    style::{self, INK, SOFT_INK},
};
use crate::core::{GameState, PlayTime, Progress};

pub struct WinPlugin;

impl Plugin for WinPlugin {
    fn build(&self, app: &mut App) {
        let in_game = in_state(GameState::Playing).or_else(in_state(GameState::Shopping));
        app.add_systems(Update, count_play_time.run_if(in_game))
            .add_systems(OnEnter(GameState::Won), spawn_win_screen);
    }
}

fn count_play_time(time: Res<Time>, mut play_time: ResMut<PlayTime>) {
    play_time.0 += time.delta();
}

fn spawn_win_screen(mut commands: Commands, play_time: Res<PlayTime>, progress: Res<Progress>) {
    let overall = progress.overall();
    let summary = format!(
        "{} items are back in {} boxes",
        overall.items_packed, overall.boxes_shelved
    );
    commands.spawn((
        Name::new("Win Screen"),
        style::overlay(GameState::Won),
        children![(
            style::screen_panel(),
            children![
                style::label("Everything is tidy!", 44.0, INK),
                style::label(summary, 20.0, SOFT_INK),
                style::label(format!("Your time: {}", time_text(play_time.0)), 26.0, INK),
                (
                    Name::new("Keep Looking Around"),
                    style::button("Keep Looking Around"),
                    observe(enter_playing),
                ),
            ],
        )],
    ));
}

fn time_text(time: Duration) -> String {
    let seconds = time.as_secs();
    let (hours, minutes) = (seconds / 3600, seconds / 60 % 60);
    if hours > 0 {
        format!("{hours} h {minutes} min")
    } else if minutes > 0 {
        format!("{minutes} min {} s", seconds % 60)
    } else {
        format!("{seconds} s")
    }
}

#[cfg(test)]
mod tests {
    use bevy::ui_widgets::Activate;

    use super::*;
    use crate::ui::test_app::{enter, playing, state};

    #[test]
    fn times_read_naturally() {
        let text = |seconds| time_text(Duration::from_secs(seconds));
        assert_eq!(text(42), "42 s");
        assert_eq!(text(125), "2 min 5 s");
        assert_eq!(text(2 * 3600 + 7 * 60 + 9), "2 h 7 min");
    }

    #[test]
    fn only_playing_and_shopping_count_as_play_time() {
        let mut app = playing();
        let played = |app: &App| app.world().resource::<PlayTime>().0;
        for (next, counts) in [
            (GameState::Playing, true),
            (GameState::Shopping, true),
            (GameState::Paused, false),
            (GameState::Menu, false),
            (GameState::Won, false),
        ] {
            enter(&mut app, next);
            let before = played(&app);
            app.update();
            app.update();
            assert_eq!(played(&app) > before, counts, "{next:?}");
        }
    }

    #[test]
    fn the_win_screen_shows_the_time_and_returns_to_the_game() {
        let mut app = playing();
        app.world_mut().resource_mut::<PlayTime>().0 = Duration::from_secs(3720);
        enter(&mut app, GameState::Won);

        let mut texts = app.world_mut().query::<&Text>();
        assert!(
            texts
                .iter(app.world())
                .any(|text| text.0 == "Your time: 1 h 2 min")
        );
        let mut buttons = app
            .world_mut()
            .query_filtered::<Entity, With<bevy::ui_widgets::Button>>();
        let entity = buttons.single(app.world()).unwrap();
        app.world_mut().trigger(Activate { entity });
        app.update();
        assert_eq!(state(&app), GameState::Playing);
        assert!(buttons.single(app.world()).is_err());
    }
}
