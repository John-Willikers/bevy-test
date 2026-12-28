//! Saving and loading in the whole game, without rendering. Every test has a
//! folder of its own; none touches the player's real save.

use std::{
    fs,
    path::{Path, PathBuf},
    sync::atomic::{AtomicU32, Ordering},
    time::Duration,
};

use avian3d::prelude::*;
use bevy::{
    ecs::system::RunSystemOnce,
    input::mouse::{AccumulatedMouseMotion, AccumulatedMouseScroll},
    time::TimeUpdateStrategy,
};

use super::{format::*, storage::FILE_NAME, *};
use crate::{
    core::*,
    models::{ItemAssets, spawn_item},
    packing::restore_packing_box,
    shelving::{BoxPlace, PutBox, SendBox},
    warehouse::PackingBoxAssets,
};

const SECOND: usize = 64;

/// An empty folder that is deleted at the end.
struct TestFolder(PathBuf);

impl TestFolder {
    fn new() -> Self {
        static COUNT: AtomicU32 = AtomicU32::new(0);
        let number = COUNT.fetch_add(1, Ordering::Relaxed);
        let name = format!("warehouse-save-test-{}-{number}", std::process::id());
        let folder = std::env::temp_dir().join(name);
        fs::create_dir_all(&folder).unwrap();
        Self(folder)
    }

    fn with_save(content: &[u8]) -> Self {
        let folder = Self::new();
        fs::write(folder.file(), content).unwrap();
        folder
    }

    fn file(&self) -> PathBuf {
        self.0.join(FILE_NAME)
    }

    fn saved(&self) -> Option<SavedGame> {
        let json = fs::read(self.file()).ok()?;
        Some(SavedGame::from_json(&json).unwrap())
    }

    /// The names of the files in it, sorted.
    fn files(&self) -> Vec<String> {
        let mut names: Vec<String> = fs::read_dir(&self.0)
            .unwrap()
            .map(|entry| entry.unwrap().file_name().into_string().unwrap())
            .collect();
        names.sort();
        names
    }
}

impl Drop for TestFolder {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

/// The game in the main menu.
fn start(folder: &Path) -> App {
    let mut app = App::new();
    app.add_plugins((
        MinimalPlugins,
        TransformPlugin,
        AssetPlugin::default(),
        bevy::state::app::StatesPlugin,
        bevy::world_serialization::WorldSerializationPlugin,
    ))
    .init_asset::<Mesh>()
    .init_asset::<StandardMaterial>()
    // The rendering plugins do this in the game.
    .register_required_components::<Mesh3d, Visibility>()
    .init_resource::<ButtonInput<KeyCode>>()
    .init_resource::<ButtonInput<MouseButton>>()
    .init_resource::<AccumulatedMouseScroll>()
    .init_resource::<AccumulatedMouseMotion>()
    .add_plugins((
        PhysicsPlugins::default(),
        CorePlugin,
        crate::models::ModelsPlugin,
        crate::warehouse::WarehousePlugin,
        crate::player::PlayerPlugin,
        crate::spawning::SpawningPlugin,
        crate::carry::CarryPlugin,
        crate::packing::PackingPlugin,
        crate::shop::ShopPlugin,
        crate::shelving::ShelvingPlugin,
        crate::ui::UiPlugin,
        SavePlugin {
            folder: Some(folder.into()),
        },
    ))
    .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_secs_f64(
        1.0 / SECOND as f64,
    )));
    app.finish();
    app.cleanup();
    app.update();
    app
}

fn step(app: &mut App, frames: usize) {
    for _ in 0..frames {
        app.update();
    }
}

fn enter(app: &mut App, state: GameState) {
    app.world_mut()
        .resource_mut::<NextState<GameState>>()
        .set(state);
    app.update();
}

fn state(app: &App) -> GameState {
    *app.world().resource::<State<GameState>>().get()
}

fn finish_loading(app: &mut App) {
    for _ in 0..20 * SECOND {
        if state(app) != GameState::Loading {
            return;
        }
        app.update();
    }
    panic!("loading takes too long");
}

/// Quits, which saves, and returns what was saved.
fn quit(mut app: App, folder: &TestFolder) -> SavedGame {
    app.world_mut().write_message(AppExit::Success);
    app.update();
    folder.saved().expect("the game was saved")
}

fn coins(app: &App) -> u32 {
    app.world().resource::<Wallet>().coins
}

/// A new game with 1,152 items, in play. All kinds from `boxed` are in full,
/// taped boxes, which are returned; the rest lies on the floor.
fn new_game(folder: &TestFolder, boxed: usize) -> (App, Vec<Entity>) {
    let mut app = start(&folder.0);
    let boxes = app
        .world_mut()
        .run_system_once(
            move |mut commands: Commands, items: Res<ItemAssets>, assets: Res<PackingBoxAssets>| {
                let mut boxes = Vec::new();
                for kind in ItemKind::all() {
                    let twelve = [(); ITEMS_PER_KIND].map(|()| {
                        let at = Transform::from_xyz(0.0, 0.2, 8.0);
                        spawn_item(&mut commands, &items, kind, at)
                    });
                    if boxes.len() < boxed {
                        boxes.push(restore_packing_box(
                            &mut commands,
                            &assets,
                            Transform::default(),
                            Some(kind),
                            &twelve,
                            true,
                        ));
                    } else {
                        for (index, item) in twelve.into_iter().enumerate() {
                            let (x, z) = (kind.0 as f32, index as f32);
                            commands.entity(item).insert((
                                Transform::from_xyz(-14.0 + 0.29 * x, 0.2, 4.0 + 0.4 * z),
                                // Physics isn't what is tested here.
                                Sleeping,
                            ));
                        }
                    }
                }
                boxes
            },
        )
        .unwrap();
    (app, boxes)
}

fn put(app: &mut App, packing_box: Entity, place: BoxPlace) {
    PutBox { packing_box, place }.apply(app.world_mut());
    app.world_mut().flush();
}

/// The spots of all shelves, by department.
fn shelf_spots(app: &mut App) -> Vec<Entity> {
    let mut spots = app.world_mut().query::<(Entity, &BoxSpot)>();
    let mut spots: Vec<_> = spots
        .iter(app.world())
        .map(|(entity, spot)| {
            let shelf = app.world().get::<Shelf>(spot.shelf).unwrap();
            (shelf.department.index(), entity)
        })
        .collect();
    spots.sort();
    spots.into_iter().map(|(_, entity)| entity).collect()
}

/// Sends the box from the player's arms to a shelf, as a click does.
fn shelve(app: &mut App, packing_box: Entity, place: Entity) {
    put(app, packing_box, BoxPlace::Arms);
    app.update();
    SendBox {
        packing_box,
        place,
        approach: Vec3::Z * 0.4,
    }
    .apply(app.world_mut());
}

#[test]
fn a_new_game_is_saved_after_a_minute_on_pause_after_a_purchase_and_on_exit() {
    let folder = TestFolder::new();
    let (mut app, _) = new_game(&folder, 0);
    let saves = |app: &mut App| {
        app.update();
        let saved = folder.saved();
        let _ = fs::remove_file(folder.file());
        saved
    };
    assert_eq!(*app.world().resource::<SaveStatus>(), SaveStatus::None);
    assert!(saves(&mut app).is_none());

    enter(&mut app, GameState::Playing);
    app.insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(
        250,
    )));
    for _ in 0..4 * 58 {
        assert!(saves(&mut app).is_none());
    }
    assert!((0..4 * 4).any(|_| saves(&mut app).is_some()));

    enter(&mut app, GameState::Paused);
    assert!(folder.saved().is_some());
    fs::remove_file(folder.file()).unwrap();
    // Only once, however long the pause is.
    assert!((0..4 * 70).all(|_| saves(&mut app).is_none()));

    enter(&mut app, GameState::Shopping);
    assert!(saves(&mut app).is_none());
    app.world_mut().write_message(UpgradeBought {
        kind: UpgradeKind::Shoes,
    });
    assert!(saves(&mut app).is_some());
    assert!(saves(&mut app).is_none());

    app.world_mut().write_message(AppExit::Success);
    assert!(saves(&mut app).is_some());
    assert_eq!(folder.files(), [] as [&str; 0]);
}

#[test]
fn quitting_from_the_menu_or_while_loading_keeps_the_old_save() {
    let json = example().to_json().unwrap();
    for state in [GameState::Menu, GameState::Loading] {
        let folder = TestFolder::with_save(json.as_bytes());
        let mut app = start(&folder.0);
        enter(&mut app, state);
        step(&mut app, 3);
        app.world_mut().write_message(AppExit::Success);
        app.update();
        assert_eq!(fs::read(folder.file()).unwrap(), json.as_bytes());
    }
}

#[test]
fn a_game_that_breaks_the_rules_does_not_replace_a_good_save() {
    let folder = TestFolder::new();
    let (mut app, _) = new_game(&folder, 0);
    enter(&mut app, GameState::Playing);
    enter(&mut app, GameState::Paused);
    let good = fs::read(folder.file()).unwrap();
    let mut items = app.world_mut().query_filtered::<Entity, With<Item>>();
    let item = items.iter(app.world()).next().unwrap();
    app.world_mut().despawn(item);
    app.world_mut().write_message(AppExit::Success);
    app.update();
    assert_eq!(fs::read(folder.file()).unwrap(), good);
}

/// A box needs some time to land on its shelf. Whenever the player quits
/// meanwhile, the box is on the shelf and has been paid for, exactly once.
#[test]
fn quitting_while_a_box_lands_loses_no_coins() {
    for frames in [0, 1, 20, 38, 39, 40, 41, 42, 43, 44, 45, 60] {
        let folder = TestFolder::new();
        let (mut app, boxes) = new_game(&folder, 12);
        let spots = shelf_spots(&mut app);
        for index in 0..11 {
            put(&mut app, boxes[index], BoxPlace::At(spots[index]));
        }
        enter(&mut app, GameState::Playing);
        shelve(&mut app, boxes[11], spots[11]);
        step(&mut app, frames);
        let saved = quit(app, &folder);
        // For the box and for the department it completes.
        assert_eq!(saved.coins, 60, "after {frames} frames");
        assert_eq!(saved.boxes.iter().filter(|it| it.taped).count(), 12);
        assert!(
            (saved.boxes.iter().filter(|it| it.taped))
                .all(|it| matches!(it.place, SavedPlace::Shelf { .. }))
        );
    }
}

#[test]
fn a_save_on_the_timer_waits_for_a_landing_box() {
    let folder = TestFolder::new();
    let (mut app, boxes) = new_game(&folder, 1);
    let spots = shelf_spots(&mut app);
    enter(&mut app, GameState::Playing);
    step(&mut app, 60 * SECOND - 20);
    assert!(folder.saved().is_none());
    shelve(&mut app, boxes[0], spots[0]);
    step(&mut app, 30);
    assert!(folder.saved().is_none());
    step(&mut app, 30);
    assert_eq!(folder.saved().unwrap().coins, 10);
}
