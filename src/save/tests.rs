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

/// Chooses Continue in the main menu, and waits until the game goes on.
fn continue_game(folder: &TestFolder) -> App {
    let mut app = start(&folder.0);
    assert_eq!(*app.world().resource::<SaveStatus>(), SaveStatus::Ready);
    app.insert_resource(GameStart::SavedGame);
    enter(&mut app, GameState::Loading);
    finish_loading(&mut app);
    app
}

/// Leaves out what may change a little, such as where the loose items are, and
/// sorts what has no order.
fn without_places(mut saved: SavedGame) -> SavedGame {
    saved.play_time = Duration::ZERO;
    // The feet hover a hair above the floor.
    assert!((0.0..0.02).contains(&saved.player.position[1]));
    saved.player.position[1] = 0.0;
    saved.boxes.sort_by_key(|it| format!("{:?}", it.place));
    saved.loose_items.sort_by_key(|item| item.kind);
    for item in &mut saved.loose_items {
        item.position = [0.0; 3];
        item.rotation = [0.0; 4];
        item.at_rest = false;
    }
    saved
}

#[test]
fn everything_returns_as_often_as_the_game_is_continued() {
    let original = example();
    let folder = TestFolder::with_save(original.to_json().unwrap().as_bytes());
    for round in 0..3 {
        let mut app = continue_game(&folder);
        assert_eq!(state(&app), GameState::Playing);
        assert_eq!(coins(&app), 35);
        assert_eq!(app.world().resource::<Basket>().capacity, 24);
        assert_eq!(app.world().resource::<PackingStation>().open_slots, 8);
        assert_eq!(app.world().resource::<WalkSpeed>().multiplier, 1.3);
        let play_time = app.world().resource::<PlayTime>().0;
        let more = play_time - original.play_time;
        assert!(more < Duration::from_secs(1 + round), "{more:?} more");
        app.update();
        let overall = app.world().resource::<Progress>().overall();
        let expected = Tally {
            items_packed: 5 + 12 * 5,
            items_total: 1152,
            boxes_shelved: 1,
            boxes_total: 96,
        };
        assert_eq!(overall, expected);

        // Nobody is told about old work, so it isn't paid again.
        step(&mut app, 5);
        assert_eq!(coins(&app), 35);
        let mut saved = without_places(quit(app, &folder));
        // The station has put new boxes in the slots that were free.
        saved.boxes.retain(|it| it.kind.is_some());
        let mut expected = without_places(original.clone());
        expected.boxes.retain(|it| it.kind.is_some());
        assert_eq!(saved, expected);
    }
}

/// Where every item is.
fn item_places(app: &mut App) -> Vec<(u8, Vec3)> {
    let mut items = app.world_mut().query::<(&Item, &Transform)>();
    items
        .iter(app.world())
        .map(|(item, at)| (item.kind.0, at.translation))
        .collect()
}

/// How far each item of the first list is from the closest one of its kind in
/// the second.
fn distances(from: &[(u8, Vec3)], to: &[(u8, Vec3)]) -> Vec<f32> {
    from.iter()
        .map(|(kind, at)| {
            to.iter()
                .filter(|(other, _)| other == kind)
                .map(|(_, other)| other.distance(*at))
                .fold(f32::MAX, f32::min)
        })
        .collect()
}

#[test]
fn the_mess_lies_where_it_was_and_stays_there() {
    let folder = TestFolder::new();
    let mut app = start(&folder.0);
    enter(&mut app, GameState::Loading);
    finish_loading(&mut app);
    let original = item_places(&mut app);
    assert_eq!(original.len(), 1152);
    quit(app, &folder);

    // Nor does it wander off little by little.
    for _ in 0..4 {
        let mut app = continue_game(&folder);
        for _ in 0..2 {
            let places = item_places(&mut app);
            assert_eq!(places.len(), 1152);
            for distance in distances(&original, &places) {
                assert!(distance < 0.03, "an item moved {distance} m");
            }
            step(&mut app, 2 * SECOND);
        }
        quit(app, &folder);
    }
}

#[test]
fn items_stay_on_a_bought_table_and_fall_from_the_air() {
    let mut saved = example();
    let slot = crate::warehouse::station_slot(6).translation;
    let [on_table, in_air] = [0, 1].map(|index| {
        let height = [0.0, 0.5][index];
        let item = &mut saved.loose_items[index];
        let y = slot.y + ItemKind(item.kind).def().size.y / 2.0 + height;
        let at = [Vec3::new(slot.x, y, slot.z), Vec3::new(2.0, y, 5.0)][index];
        item.position = at.to_array();
        item.rotation = Quat::IDENTITY.to_array();
        item.at_rest = index == 0;
        at
    });
    let folder = TestFolder::with_save(saved.to_json().unwrap().as_bytes());
    let mut app = continue_game(&folder);
    let places = item_places(&mut app);
    let offset = |at: Vec3| distances(&[(saved.loose_items[0].kind, at)], &places)[0];
    assert!(offset(on_table) < 0.01, "{} m", offset(on_table));
    // It has landed behind the cover.
    let on_floor = in_air.with_y(0.0);
    assert!(offset(in_air) > 0.5 && offset(on_floor) < 0.3);
}

#[test]
fn lost_items_and_a_lost_player_come_back() {
    let mut saved = example();
    saved.loose_items[0].position = [1e30, 0.0, 0.0];
    saved.loose_items[1].position = [0.0, -3.0, 25.0];
    saved.player.position = [0.0, -900.0, 0.0];
    let folder = TestFolder::with_save(saved.to_json().unwrap().as_bytes());
    let mut app = continue_game(&folder);
    step(&mut app, 3 * SECOND);
    let half = crate::warehouse::ROOM / 2.0;
    let saved = quit(app, &folder);
    assert_eq!(saved.player.position[2], crate::player::START.z);
    for item in &saved.loose_items {
        let at = Vec3::from(item.position);
        assert!(at.xz().abs().cmplt(half.xz()).all() && at.y > 0.0, "{at}");
    }
}

#[test]
fn a_carried_box_is_shelved_and_paid_for_once_after_continuing() {
    let folder = TestFolder::with_save(example().to_json().unwrap().as_bytes());
    let mut app = continue_game(&folder);
    let carried = app.world().resource::<CarriedBox>().0.unwrap();
    assert_eq!(
        app.world().get::<PackingBox>(carried).unwrap().kind,
        Some(ItemKind(20))
    );
    let spot = shelf_spots(&mut app)[12];
    shelve(&mut app, carried, spot);
    step(&mut app, SECOND);
    assert_eq!(coins(&app), 45);
    assert_eq!(quit(app, &folder).coins, 45);
    for _ in 0..3 {
        let mut app = continue_game(&folder);
        step(&mut app, 10);
        assert_eq!(quit(app, &folder).coins, 45);
    }
}

/// The win screen returns until the player has closed it, also if they quit in
/// the moment before it appears.
#[test]
fn the_win_is_neither_lost_nor_repeated() {
    for frames in [0, 30, 41, 42, 43, 100] {
        let folder = TestFolder::new();
        let (mut app, boxes) = new_game(&folder, 96);
        let spots = shelf_spots(&mut app);
        for index in 0..95 {
            put(&mut app, boxes[index], BoxPlace::At(spots[index]));
        }
        enter(&mut app, GameState::Playing);
        shelve(&mut app, boxes[95], spots[95]);
        step(&mut app, frames);
        // The other boxes and departments weren't put there by the player.
        let saved = quit(app, &folder);
        assert_eq!((saved.coins, saved.celebrated), (60, false));

        let mut app = continue_game(&folder);
        assert_eq!(state(&app), GameState::Won, "after {frames} frames");
        step(&mut app, SECOND);
        assert_eq!(coins(&app), 60);
        enter(&mut app, GameState::Playing);
        let saved = quit(app, &folder);
        assert!(saved.celebrated);

        let mut app = continue_game(&folder);
        step(&mut app, SECOND);
        assert_eq!((state(&app), coins(&app)), (GameState::Playing, 60));
    }
}

#[test]
fn without_a_save_continuing_leads_back_to_the_menu() {
    let folder = TestFolder::new();
    let mut app = start(&folder.0);
    app.insert_resource(GameStart::SavedGame);
    enter(&mut app, GameState::Loading);
    step(&mut app, 2);
    assert_eq!(state(&app), GameState::Menu);
    // A new game still works.
    app.insert_resource(GameStart::NewMess);
    enter(&mut app, GameState::Loading);
    finish_loading(&mut app);
    assert_eq!(item_places(&mut app).len(), 1152);
}
