//! The main menu and the pause menu.

use bevy::{
    audio::Volume,
    prelude::*,
    ui::UiSystems,
    ui_widgets::{
        Activate, Slider, SliderPrecision, SliderRange, SliderThumb, SliderValue, TrackClick,
        ValueChange, observe,
    },
};

use super::style::{self, INK, PEACH, SAND, SOFT_INK};
use crate::core::GameState;

const SLIDER_WIDTH: f32 = 240.0;
const THUMB_SIZE: f32 = 26.0;

pub struct MenuPlugin;

impl Plugin for MenuPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<GlobalVolume>()
            .add_systems(OnEnter(GameState::Menu), spawn_main_menu)
            .add_systems(OnEnter(GameState::Paused), (spawn_pause_menu, stop_time))
            .add_systems(OnExit(GameState::Paused), resume_time)
            .add_systems(Update, toggle_pause)
            .add_systems(
                PostUpdate,
                (
                    show_volume.before(UiSystems::Prepare),
                    apply_volume.run_if(resource_changed::<GlobalVolume>),
                ),
            );
    }
}

fn spawn_main_menu(mut commands: Commands) {
    commands.spawn((
        Name::new("Main Menu"),
        style::overlay(GameState::Menu),
        children![(
            style::screen_panel(),
            children![
                style::label("Warehouse Tidy-Up", 46.0, INK),
                style::label("What a mess! Let's put it all back.", 18.0, SOFT_INK),
                (
                    Name::new("Play"),
                    style::button("Play"),
                    observe(enter_playing)
                ),
                (Name::new("Quit"), style::button("Quit"), observe(quit)),
            ],
        )],
    ));
}

fn spawn_pause_menu(mut commands: Commands) {
    commands.spawn((
        Name::new("Pause Menu"),
        style::overlay(GameState::Paused),
        children![(
            style::screen_panel(),
            children![
                style::label("Paused", 40.0, INK),
                volume_setting(),
                (
                    Name::new("Resume"),
                    style::button("Resume"),
                    observe(enter_playing)
                ),
                (Name::new("Quit"), style::button("Quit"), observe(quit)),
            ],
        )],
    ));
}

/// Reacts to a button that starts or continues playing.
pub fn enter_playing(_: On<Activate>, mut next: ResMut<NextState<GameState>>) {
    next.set(GameState::Playing);
}

fn quit(_: On<Activate>, mut exit: MessageWriter<AppExit>) {
    exit.write(AppExit::Success);
}

/// Esc pauses and resumes. The shop closes itself on Esc, so an Esc press
/// that was held or used while entering a state does nothing here.
fn toggle_pause(
    keys: Res<ButtonInput<KeyCode>>,
    state: Res<State<GameState>>,
    mut next: ResMut<NextState<GameState>>,
) {
    if state.is_changed() || !keys.just_pressed(KeyCode::Escape) {
        return;
    }
    match state.get() {
        GameState::Playing => next.set(GameState::Paused),
        GameState::Paused => next.set(GameState::Playing),
        GameState::Menu | GameState::Shopping | GameState::Won => {}
    }
}

/// Physics and gameplay timers stand still while paused.
fn stop_time(mut time: ResMut<Time<Virtual>>) {
    time.pause();
}

fn resume_time(mut time: ResMut<Time<Virtual>>) {
    time.unpause();
}

// ---------------------------------------------------------------------------
// Volume

#[derive(Component)]
struct VolumeText;

fn volume_setting() -> impl Bundle {
    (
        Node {
            align_items: AlignItems::Center,
            column_gap: px(16),
            margin: UiRect::vertical(px(8)),
            ..default()
        },
        children![
            style::label("Volume", 20.0, INK),
            volume_slider(),
            (
                Node {
                    width: px(52),
                    justify_content: JustifyContent::End,
                    ..default()
                },
                children![(VolumeText, style::label("", 20.0, INK))],
            ),
        ],
    )
}

fn volume_slider() -> impl Bundle {
    (
        Name::new("Volume Slider"),
        Slider {
            track_click: TrackClick::Snap,
            ..default()
        },
        SliderValue(1.0),
        SliderRange::new(0.0, 1.0),
        SliderPrecision(2),
        observe(
            |change: On<ValueChange<f32>>, mut volume: ResMut<GlobalVolume>| {
                volume.volume = Volume::Linear(change.value);
            },
        ),
        Node {
            width: px(SLIDER_WIDTH),
            height: px(THUMB_SIZE),
            align_items: AlignItems::Center,
            ..default()
        },
        children![
            (
                Node {
                    width: percent(100),
                    height: px(10),
                    border_radius: BorderRadius::MAX,
                    ..default()
                },
                BackgroundColor(SAND),
                Pickable::IGNORE,
            ),
            // The thumb's centre moves along a track that is one thumb shorter.
            (
                Node {
                    position_type: PositionType::Absolute,
                    left: px(0),
                    right: px(THUMB_SIZE),
                    height: px(THUMB_SIZE),
                    ..default()
                },
                Pickable::IGNORE,
                children![(
                    SliderThumb,
                    Node {
                        position_type: PositionType::Absolute,
                        width: px(THUMB_SIZE),
                        height: px(THUMB_SIZE),
                        border: UiRect::all(px(3)),
                        border_radius: BorderRadius::MAX,
                        ..default()
                    },
                    BackgroundColor(PEACH),
                    BorderColor::all(SOFT_INK),
                )],
            ),
        ],
    )
}

fn show_volume(
    mut commands: Commands,
    volume: Res<GlobalVolume>,
    sliders: Query<(Entity, &SliderValue)>,
    mut thumb: Query<&mut Node, With<SliderThumb>>,
    mut text: Query<&mut Text, With<VolumeText>>,
) {
    let value = volume.volume.to_linear();
    for (slider, shown) in &sliders {
        if shown.0 != value {
            commands.entity(slider).insert(SliderValue(value));
        }
    }
    let left = percent(value * 100.0);
    for mut thumb in &mut thumb {
        if thumb.left != left {
            thumb.left = left;
        }
    }
    for mut text in &mut text {
        text.set_if_neq(Text(format!("{:.0}%", value * 100.0)));
    }
}

/// Bevy applies the global volume only when a sound starts, so sounds that
/// already play, such as music, need this.
fn apply_volume(
    volume: Res<GlobalVolume>,
    mut sinks: Query<(&PlaybackSettings, &mut AudioSink)>,
    mut spatial_sinks: Query<(&PlaybackSettings, &mut SpatialAudioSink)>,
) {
    for (settings, mut sink) in &mut sinks {
        sink.set_volume(settings.volume * volume.volume);
    }
    for (settings, mut sink) in &mut spatial_sinks {
        sink.set_volume(settings.volume * volume.volume);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ui::test_app::{enter, playing, state, tap};

    fn named(app: &mut App, name: &str) -> Option<Entity> {
        let mut names = app.world_mut().query::<(Entity, &Name)>();
        names
            .iter(app.world())
            .find(|(_, other)| other.as_str() == name)
            .map(|(entity, _)| entity)
    }

    fn click(app: &mut App, name: &str) {
        let entity = named(app, name).expect("the button exists");
        app.world_mut().trigger(Activate { entity });
        app.update();
    }

    #[test]
    fn play_starts_the_game() {
        let mut app = playing();
        enter(&mut app, GameState::Menu);
        click(&mut app, "Play");
        assert_eq!(state(&app), GameState::Playing);
        assert!(named(&mut app, "Main Menu").is_none());
    }

    #[test]
    fn esc_pauses_and_resumes() {
        let mut app = playing();
        app.update();
        tap(&mut app, KeyCode::Escape);
        app.update();
        assert_eq!(state(&app), GameState::Paused);
        assert!(app.world().resource::<Time<Virtual>>().is_paused());

        tap(&mut app, KeyCode::Escape);
        app.update();
        assert_eq!(state(&app), GameState::Playing);
        assert!(!app.world().resource::<Time<Virtual>>().is_paused());

        tap(&mut app, KeyCode::Escape);
        app.update();
        click(&mut app, "Resume");
        assert_eq!(state(&app), GameState::Playing);
        assert!(named(&mut app, "Pause Menu").is_none());
    }

    #[test]
    fn esc_in_the_shop_does_not_pause() {
        let mut app = playing();
        enter(&mut app, GameState::Shopping);
        app.update();
        tap(&mut app, KeyCode::Escape);
        app.update();
        assert_eq!(state(&app), GameState::Shopping);

        // The shop closes in the frame of the press, before this system runs.
        app.world_mut()
            .resource_mut::<NextState<GameState>>()
            .set(GameState::Playing);
        tap(&mut app, KeyCode::Escape);
        app.update();
        assert_eq!(state(&app), GameState::Playing);
    }

    #[test]
    fn quit_ends_the_app() {
        let mut app = playing();
        enter(&mut app, GameState::Paused);
        assert!(app.should_exit().is_none());
        click(&mut app, "Quit");
        assert_eq!(app.should_exit(), Some(AppExit::Success));
    }

    #[test]
    fn the_slider_sets_the_volume_and_keeps_it() {
        let mut app = playing();
        enter(&mut app, GameState::Paused);
        let source = named(&mut app, "Volume Slider").unwrap();
        app.world_mut().trigger(ValueChange {
            source,
            value: 0.25_f32,
            is_final: true,
        });
        app.update();
        let volume = app.world().resource::<GlobalVolume>().volume;
        assert_eq!(volume, Volume::Linear(0.25));

        enter(&mut app, GameState::Playing);
        enter(&mut app, GameState::Paused);
        app.update();
        let slider = named(&mut app, "Volume Slider").unwrap();
        assert_eq!(app.world().get::<SliderValue>(slider).unwrap().0, 0.25);
        let mut texts = app.world_mut().query_filtered::<&Text, With<VolumeText>>();
        assert_eq!(texts.single(app.world()).unwrap().0, "25%");
    }
}
