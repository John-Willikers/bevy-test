//! The whole way of a box in the real warehouse, without rendering. The boxes
//! are full and taped from the start, and none are supplied.

use std::time::Duration;

use avian3d::prelude::*;
use bevy::{input::mouse::AccumulatedMouseScroll, time::TimeUpdateStrategy};

use super::*;
use crate::{
    carry::CarryPlugin,
    models::{ItemAssets, ModelsPlugin, spawn_item},
    packing::{
        BoxSupply, PackingPlugin, packed_place, restore_packing_box,
        test_support::is_found_by_physics,
    },
    warehouse::{BOX_SIZE, PackingBoxAssets, WarehousePlugin, spawn_packing_box},
};

const SECOND: usize = 64;

/// The warehouse with a camera, but without the player's body.
fn test_app() -> App {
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
    .add_plugins((
        PhysicsPlugins::default(),
        CorePlugin,
        ModelsPlugin,
        WarehousePlugin,
        CarryPlugin,
        PackingPlugin,
        ShelvingPlugin,
    ))
    .insert_resource(BoxSupply::paused())
    .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_secs_f64(
        1.0 / SECOND as f64,
    )));
    app.finish();
    app.cleanup();
    app.world_mut().spawn((
        PlayerCamera,
        Projection::default(),
        Transform::from_xyz(0.0, 1.6, 5.0),
    ));
    enter(&mut app, GameState::Playing);
    step(&mut app, 2);
    app
}

fn enter(app: &mut App, state: GameState) {
    app.world_mut()
        .resource_mut::<NextState<GameState>>()
        .set(state);
}

/// Runs frames, and does what the input plugin does after each.
fn step(app: &mut App, frames: usize) {
    for _ in 0..frames {
        app.update();
        let world = app.world_mut();
        world.resource_mut::<ButtonInput<KeyCode>>().clear();
        world.resource_mut::<ButtonInput<MouseButton>>().clear();
    }
}

/// One frame in which the button goes down.
fn click(app: &mut App, button: MouseButton) {
    let mut buttons = app.world_mut().resource_mut::<ButtonInput<MouseButton>>();
    buttons.release(button);
    buttons.clear();
    buttons.press(button);
    step(app, 1);
}

fn camera(app: &mut App) -> Mut<'_, Transform> {
    app.world_mut()
        .query_filtered::<&mut Transform, With<PlayerCamera>>()
        .single_mut(app.world_mut())
        .unwrap()
}

/// Looks at the upper edge of a box in this place, from in front of it.
fn look_at(app: &mut App, place: Entity) {
    let at = *app.world().get::<Transform>(place).unwrap();
    let aim = at.transform_point(Vec3::new(0.0, BOX_SIZE.y - 0.01, BOX_SIZE.z / 2.0));
    let eye = at.transform_point(Vec3::Z * 1.6).with_y(1.6);
    *camera(app) = Transform::from_translation(eye).looking_at(aim, Vec3::Y);
    step(app, 2);
}

fn find<T: Component>(app: &mut App, matches: impl Fn(&T) -> bool) -> Entity {
    let mut query = app.world_mut().query::<(Entity, &T)>();
    query
        .iter(app.world())
        .find(|(_, component)| matches(component))
        .unwrap()
        .0
}

fn station_slot(app: &mut App, index: u8) -> Entity {
    find::<StationSlot>(app, |slot| slot.index == index)
}

/// A box with a kind and items in it, which stands nowhere yet.
fn spawn_box(app: &mut App, kind: u8, taped: bool) -> Entity {
    let kind = ItemKind(kind);
    app.world_mut()
        .run_system_cached_with(
            |In((kind, taped)): In<(ItemKind, bool)>,
             mut commands: Commands,
             assets: Res<PackingBoxAssets>,
             item_assets: Res<ItemAssets>| {
                let at = Transform::default();
                let items: Vec<Entity> = (0..BOX_CAPACITY)
                    .map(|_| spawn_item(&mut commands, &item_assets, kind, at))
                    .collect();
                restore_packing_box(&mut commands, &assets, at, Some(kind), &items, taped)
            },
            (kind, taped),
        )
        .unwrap()
}

fn put(app: &mut App, packing_box: Entity, place: BoxPlace) {
    PutBox { packing_box, place }.apply(app.world_mut());
    step(app, 2);
}

/// A full, taped box in the first station slot, and the slot.
fn box_at_station(app: &mut App, kind: u8) -> (Entity, Entity) {
    let slot = station_slot(app, 0);
    let packing_box = spawn_box(app, kind, true);
    put(app, packing_box, BoxPlace::At(slot));
    (packing_box, slot)
}

fn carried(app: &App) -> Option<Entity> {
    app.world().resource::<CarriedBox>().0
}

fn in_slot(app: &App, slot: Entity) -> Option<Entity> {
    app.world().get::<StationSlot>(slot).unwrap().packing_box
}

fn transform(app: &App, entity: Entity) -> Transform {
    *app.world().get::<Transform>(entity).unwrap()
}

#[test]
fn a_click_lifts_a_taped_box_and_frees_its_slot_at_once() {
    let mut app = test_app();
    let (packing_box, slot) = box_at_station(&mut app, 0);
    look_at(&mut app, slot);
    assert_eq!(
        *app.world().resource::<LookTarget>(),
        LookTarget::Box(packing_box)
    );
    click(&mut app, MouseButton::Left);
    assert_eq!(carried(&app), Some(packing_box));
    assert_eq!(in_slot(&app, slot), None);

    // It goes to the arms and stays there while the player turns.
    for turn in 0..40 {
        camera(&mut app).rotate_y(turn as f32 * 0.01);
        step(&mut app, 1);
    }
    let eye = *camera(&mut app);
    let held = transform(&app, packing_box);
    assert!(held.translation.distance(eye.translation) < 0.3);
    let ahead = (held.translation - eye.translation).normalize();
    assert!(ahead.dot(*eye.forward()) > 0.8, "{ahead}");

    // Nothing notices the carried box, and the next click picks up no item.
    assert!(
        app.world()
            .entity(packing_box)
            .contains::<ColliderDisabled>()
    );
    click(&mut app, MouseButton::Left);
    assert!(app.world().resource::<Basket>().items.is_empty());
    assert_eq!(carried(&app), Some(packing_box));
}

#[test]
fn the_items_keep_their_places_in_a_moving_box() {
    let mut app = test_app();
    let (packing_box, slot) = box_at_station(&mut app, 30);
    look_at(&mut app, slot);
    click(&mut app, MouseButton::Left);
    let items = app
        .world()
        .get::<PackingBox>(packing_box)
        .unwrap()
        .items
        .clone();
    for frame in 0..SECOND {
        camera(&mut app).translation.x += 0.02;
        step(&mut app, 1);
        let global = |entity| *app.world().get::<GlobalTransform>(entity).unwrap();
        for (index, &item) in items.iter().enumerate() {
            let wanted =
                global(packing_box).transform_point(packed_place(ItemKind(30), index).translation);
            let at = global(item).translation();
            assert!(
                at.distance(wanted) < 1e-4,
                "{at}, not {wanted} in frame {frame}"
            );
        }
    }
}

#[test]
fn an_empty_box_wobbles_and_a_filled_one_does_not() {
    for (empty, wobbles) in [(true, true), (false, false)] {
        let mut app = test_app();
        let slot = station_slot(&mut app, 0);
        let packing_box = spawn_box(&mut app, 0, false);
        if empty {
            app.world_mut()
                .entity_mut(packing_box)
                .insert(PackingBox::default());
        }
        put(&mut app, packing_box, BoxPlace::At(slot));
        look_at(&mut app, slot);
        let place = transform(&app, slot);
        // The second click comes halfway through the first wobble.
        for _ in 0..2 {
            click(&mut app, MouseButton::Left);
            step(&mut app, 4);
            assert_eq!(transform(&app, packing_box) != place, wobbles);
        }
        step(&mut app, SECOND);
        assert_eq!(transform(&app, packing_box), place);
        assert_eq!(carried(&app), None);
        assert_eq!(in_slot(&app, slot), Some(packing_box));
    }
}

#[test]
fn a_click_that_takes_the_last_item_out_does_not_wobble_the_box() {
    let mut app = test_app();
    let slot = station_slot(&mut app, 0);
    let packing_box = spawn_box(&mut app, 0, false);
    let extra = {
        let mut contents = app.world_mut().get_mut::<PackingBox>(packing_box).unwrap();
        contents.items.split_off(1)
    };
    for item in extra {
        app.world_mut().despawn(item);
    }
    put(&mut app, packing_box, BoxPlace::At(slot));
    look_at(&mut app, slot);
    click(&mut app, MouseButton::Left);
    assert_eq!(app.world().resource::<Basket>().items.len(), 1);
    assert_eq!(
        app.world().get::<PackingBox>(packing_box).unwrap().kind,
        None
    );
    assert!(!app.world().entity(packing_box).contains::<Wobble>());
}

#[test]
fn a_box_that_wobbles_for_both_buttons_ends_up_straight() {
    let mut app = test_app();
    // The kind of the item in the basket has another box.
    let other = spawn_box(&mut app, 0, false);
    let slots = [0, 1].map(|index| station_slot(&mut app, index));
    put(&mut app, other, BoxPlace::At(slots[1]));
    let item = app.world_mut().get_mut::<PackingBox>(other).unwrap().items[11];
    look_at(&mut app, slots[1]);
    click(&mut app, MouseButton::Left);
    assert_eq!(app.world().resource::<Basket>().items, [item]);

    let empty = spawn_box(&mut app, 1, false);
    let items = std::mem::take(
        app.world_mut()
            .get_mut::<PackingBox>(empty)
            .unwrap()
            .as_mut(),
    );
    for item in items.items {
        app.world_mut().despawn(item);
    }
    put(&mut app, empty, BoxPlace::At(slots[0]));
    look_at(&mut app, slots[0]);
    for (first, second) in [
        (MouseButton::Left, MouseButton::Right),
        (MouseButton::Right, MouseButton::Left),
    ] {
        click(&mut app, first);
        step(&mut app, 5);
        assert_ne!(transform(&app, empty), transform(&app, slots[0]));
        click(&mut app, second);
        step(&mut app, SECOND);
        assert_eq!(transform(&app, empty), transform(&app, slots[0]));
        assert!(!app.world().entity(empty).contains::<Wobble>());
    }
    assert_eq!(app.world().resource::<Basket>().items, [item]);
}

#[test]
fn the_click_that_leaves_a_menu_lifts_nothing() {
    let mut app = test_app();
    let (packing_box, slot) = box_at_station(&mut app, 0);
    look_at(&mut app, slot);
    enter(&mut app, GameState::Shopping);
    step(&mut app, 2);
    enter(&mut app, GameState::Playing);
    click(&mut app, MouseButton::Left);
    assert_eq!(carried(&app), None);
    click(&mut app, MouseButton::Left);
    assert_eq!(carried(&app), Some(packing_box));
}

#[test]
fn what_stood_on_a_lifted_box_falls() {
    let mut app = test_app();
    let (packing_box, slot) = box_at_station(&mut app, 0);
    let place = transform(&app, slot);
    let loaf = app
        .world_mut()
        .run_system_cached_with(
            |In(at): In<Transform>, mut commands: Commands, assets: Res<ItemAssets>| {
                spawn_item(&mut commands, &assets, ItemKind(12), at)
            },
            Transform::from_translation(place.translation + Vec3::Y * (BOX_SIZE.y + 0.08)),
        )
        .unwrap();
    step(&mut app, 5 * SECOND);
    assert!(app.world().entity(loaf).contains::<Sleeping>());
    let before = transform(&app, loaf).translation.y;

    look_at(&mut app, slot);
    click(&mut app, MouseButton::Left);
    assert_eq!(carried(&app), Some(packing_box));
    step(&mut app, SECOND);
    let after = transform(&app, loaf).translation.y;
    assert!(after < before - 0.15, "from {before} to {after}");
}

fn box_spot(app: &mut App, department: Department, shelf: u8, level: u8) -> Entity {
    let shelf = find::<Shelf>(app, |found| {
        found.department == department && found.index == shelf
    });
    find::<BoxSpot>(app, |spot| spot.shelf == shelf && spot.level == level)
}

fn on_shelf(app: &App, spot: Entity) -> Option<Entity> {
    app.world().get::<BoxSpot>(spot).unwrap().packing_box
}

/// The material and transform of the ghost, if it is there to see.
fn ghost(app: &mut App) -> Option<(Handle<StandardMaterial>, Transform)> {
    let mut query = app.world_mut().query_filtered::<(
        &MeshMaterial3d<StandardMaterial>,
        &Transform,
        &Visibility,
    ), With<ghost::Ghost>>();
    let (material, transform, visibility) = query.single(app.world()).unwrap();
    (*visibility != Visibility::Hidden).then(|| (material.0.clone(), *transform))
}

fn rejections(app: &App) -> usize {
    let messages = app.world().resource::<Messages<BoxRejected>>();
    messages.get_cursor().read(messages).count()
}

#[test]
fn a_box_goes_to_any_free_spot_of_its_own_department_and_stays_there() {
    let mut app = test_app();
    for (shelf, level) in [(0, 0), (1, 5), (0, 3)] {
        let packing_box = spawn_box(&mut app, 24 + shelf + level, true);
        put(&mut app, packing_box, BoxPlace::Arms);
        let spot = box_spot(&mut app, Department::Pantry, shelf, level);
        look_at(&mut app, spot);
        let place = transform(&app, spot);
        assert_eq!(ghost(&mut app).unwrap().1, place);

        click(&mut app, MouseButton::Right);
        assert_eq!(carried(&app), None);
        assert_eq!(on_shelf(&app, spot), Some(packing_box));
        assert!(ghost(&mut app).is_none());
        step(&mut app, SECOND);
        assert_eq!(transform(&app, packing_box), place);
        let entity = app.world().entity(packing_box);
        assert!(!entity.contains::<ColliderDisabled>());
        assert_eq!(entity.get::<Collider>().unwrap().scale(), Vec3::ONE);
        assert_eq!(entity.get::<Position>().unwrap().0, place.translation);

        click(&mut app, MouseButton::Left);
        assert_eq!(
            *app.world().resource::<LookTarget>(),
            LookTarget::Box(packing_box)
        );
        assert_eq!(carried(&app), None, "a shelved box can't be lifted");
        assert_eq!(rejections(&app), 0);
    }
}

#[test]
fn another_department_refuses_the_box_and_the_ghost_wobbles() {
    let mut app = test_app();
    let packing_box = spawn_box(&mut app, 0, true);
    put(&mut app, packing_box, BoxPlace::Arms);
    let own = box_spot(&mut app, Department::Produce, 0, 2);
    look_at(&mut app, own);
    let (welcome, _) = ghost(&mut app).unwrap();

    let spot = box_spot(&mut app, Department::Toys, 0, 2);
    look_at(&mut app, spot);
    let (refused, still) = ghost(&mut app).unwrap();
    assert_ne!(welcome, refused);
    click(&mut app, MouseButton::Right);
    assert_eq!(rejections(&app), 1);
    step(&mut app, 3);
    assert_ne!(ghost(&mut app).unwrap().1, still);
    step(&mut app, SECOND);
    assert_eq!(ghost(&mut app).unwrap().1, still);
    assert_eq!(carried(&app), Some(packing_box));
    assert_eq!(on_shelf(&app, spot), None);
}

#[test]
fn a_taken_spot_and_the_floor_and_the_station_refuse_the_box() {
    let mut app = test_app();
    let shelved = spawn_box(&mut app, 0, true);
    let spot = box_spot(&mut app, Department::Produce, 0, 2);
    put(&mut app, shelved, BoxPlace::At(spot));
    let packing_box = spawn_box(&mut app, 1, true);
    put(&mut app, packing_box, BoxPlace::Arms);

    let slot = station_slot(&mut app, 0);
    for place in [spot, slot] {
        look_at(&mut app, place);
        click(&mut app, MouseButton::Right);
        assert_eq!(carried(&app), Some(packing_box));
        assert!(ghost(&mut app).is_none());
    }
    *camera(&mut app) = Transform::from_xyz(5.0, 1.6, 7.0).looking_to(Vec3::NEG_Y, Vec3::X);
    step(&mut app, 2);
    click(&mut app, MouseButton::Right);
    assert_eq!(carried(&app), Some(packing_box));
    assert_eq!(on_shelf(&app, spot), Some(shelved));
    assert_eq!(in_slot(&app, slot), None);
}

#[test]
fn a_loose_item_on_the_board_moves_out_of_the_way() {
    let mut app = test_app();
    let spot = box_spot(&mut app, Department::Produce, 1, 3);
    let place = transform(&app, spot);
    let item = app
        .world_mut()
        .run_system_cached_with(
            |In(at): In<Transform>, mut commands: Commands, assets: Res<ItemAssets>| {
                spawn_item(&mut commands, &assets, ItemKind(12), at)
            },
            Transform::from_translation(place.translation + Vec3::Y * 0.09),
        )
        .unwrap();
    step(&mut app, 3 * SECOND);
    assert!(
        transform(&app, item)
            .translation
            .distance(place.translation)
            < 0.2
    );

    let packing_box = spawn_box(&mut app, 0, true);
    put(&mut app, packing_box, BoxPlace::Arms);
    look_at(&mut app, spot);
    click(&mut app, MouseButton::Right);
    step(&mut app, 3 * SECOND);
    assert_eq!(on_shelf(&app, spot), Some(packing_box));
    let at = transform(&app, item).translation;
    assert!(at.y < 0.2 && at.distance(place.translation) > 1.0, "{at}");
}

#[test]
fn a_pause_lands_the_box() {
    let mut app = test_app();
    let packing_box = spawn_box(&mut app, 0, true);
    put(&mut app, packing_box, BoxPlace::Arms);
    let spot = box_spot(&mut app, Department::Produce, 0, 4);
    look_at(&mut app, spot);
    click(&mut app, MouseButton::Right);
    step(&mut app, 5);
    assert_ne!(transform(&app, packing_box), transform(&app, spot));
    enter(&mut app, GameState::Paused);
    step(&mut app, 1);
    assert_eq!(transform(&app, packing_box), transform(&app, spot));
}

fn on_pallet(app: &App, spot: Entity) -> Option<Entity> {
    app.world().get::<PalletSpot>(spot).unwrap().packing_box
}

/// From above, as the boxes in front hide those behind them.
fn look_down_at(app: &mut App, place: Entity) {
    let at = transform(app, place).translation + Vec3::Y * 0.1;
    let eye = (at + Vec3::Z * 0.7).with_y(1.6);
    *camera(app) = Transform::from_translation(eye).looking_at(at, Vec3::Y);
    step(app, 2);
}

#[test]
fn the_pallet_holds_six_boxes_that_can_be_lifted_again() {
    let mut app = test_app();
    let spots: Vec<Entity> = (0..6)
        .map(|index| find::<PalletSpot>(&mut app, |spot| spot.index == index))
        .collect();
    let boxes: Vec<Entity> = spots
        .iter()
        .enumerate()
        .map(|(index, &spot)| {
            // Any department will do.
            let (packing_box, slot) = box_at_station(&mut app, index as u8 * 15);
            look_at(&mut app, slot);
            click(&mut app, MouseButton::Left);
            assert_eq!(carried(&app), Some(packing_box));
            look_down_at(&mut app, spot);
            assert!(ghost(&mut app).is_some());
            click(&mut app, MouseButton::Right);
            assert_eq!(carried(&app), None);
            assert_eq!(on_pallet(&app, spot), Some(packing_box));
            step(&mut app, SECOND);
            assert_eq!(transform(&app, packing_box), transform(&app, spot));
            packing_box
        })
        .collect();
    assert_eq!(rejections(&app), 0);

    // A full pallet takes no more, and a shelf only takes its own.
    let spare = spawn_box(&mut app, 90, true);
    put(&mut app, spare, BoxPlace::Arms);
    look_down_at(&mut app, spots[2]);
    click(&mut app, MouseButton::Right);
    assert_eq!(carried(&app), Some(spare));
    let shelf_spot = box_spot(&mut app, Department::StationeryGarden, 0, 1);
    look_at(&mut app, shelf_spot);
    click(&mut app, MouseButton::Right);
    assert_eq!(on_shelf(&app, shelf_spot), Some(spare));

    look_down_at(&mut app, spots[3]);
    click(&mut app, MouseButton::Left);
    assert_eq!(carried(&app), Some(boxes[3]));
    assert_eq!(on_pallet(&app, spots[3]), None);
    for index in [0, 1, 2, 4, 5] {
        assert_eq!(on_pallet(&app, spots[index]), Some(boxes[index]));
    }
}

#[test]
fn a_box_can_be_lifted_while_it_is_still_landing() {
    let mut app = test_app();
    let packing_box = spawn_box(&mut app, 0, true);
    put(&mut app, packing_box, BoxPlace::Arms);
    let spot = find::<PalletSpot>(&mut app, |spot| spot.index == 4);
    look_down_at(&mut app, spot);
    click(&mut app, MouseButton::Right);
    assert!(!is_found_by_physics(&mut app, packing_box));
    step(&mut app, 5);
    click(&mut app, MouseButton::Left);
    assert_eq!(carried(&app), Some(packing_box));
    assert!(!is_found_by_physics(&mut app, packing_box));
    step(&mut app, SECOND);
    assert!(!is_found_by_physics(&mut app, packing_box));
    assert_eq!(on_pallet(&app, spot), None);
    let held = transform(&app, packing_box);
    assert!(held.translation.distance(camera(&mut app).translation) < 0.3);
}

/// Reads all messages of a type, each once.
struct Reader<M: Message>(bevy::ecs::message::MessageCursor<M>);

impl<M: Message + Clone> Reader<M> {
    fn new(app: &App) -> Self {
        Self(app.world().resource::<Messages<M>>().get_cursor_current())
    }

    fn read(&mut self, app: &App) -> Vec<M> {
        self.0
            .read(app.world().resource::<Messages<M>>())
            .cloned()
            .collect()
    }
}

fn state(app: &App) -> GameState {
    *app.world().resource::<State<GameState>>().get()
}

fn boxes_shelved(app: &App) -> usize {
    app.world().resource::<Progress>().overall().boxes_shelved
}

#[test]
fn shelving_every_box_completes_each_department_and_wins_once() {
    let mut app = test_app();
    let mut shelved = Reader::<BoxShelved>::new(&app);
    let mut completed = Reader::<DepartmentCompleted>::new(&app);
    // All but the last box of each department are put there directly, like
    // loading does.
    let mut last_boxes = Vec::new();
    for kind in ItemKind::all() {
        let (shelf, level) = (kind.0 % 12 / 6, kind.0 % 6);
        let spot = box_spot(&mut app, kind.department(), shelf, level);
        let packing_box = app
            .world_mut()
            .run_system_cached_with(
                |In(kind): In<ItemKind>, mut commands: Commands, assets: Res<PackingBoxAssets>| {
                    let packing_box =
                        spawn_packing_box(&mut commands, &assets, Transform::default());
                    commands.entity(packing_box).insert(PackingBox {
                        kind: Some(kind),
                        items: Vec::new(),
                        taped: true,
                    });
                    packing_box
                },
                kind,
            )
            .unwrap();
        if kind.0 % 12 == 11 {
            last_boxes.push((packing_box, spot, kind));
        } else {
            PutBox {
                packing_box,
                place: BoxPlace::At(spot),
            }
            .apply(app.world_mut());
        }
    }
    step(&mut app, 2);
    assert_eq!(boxes_shelved(&app), 88);
    assert!(shelved.read(&app).is_empty());

    for (index, (packing_box, spot, kind)) in last_boxes.into_iter().enumerate() {
        assert_eq!(state(&app), GameState::Playing);
        put(&mut app, packing_box, BoxPlace::Arms);
        look_at(&mut app, spot);
        click(&mut app, MouseButton::Right);
        assert_eq!(boxes_shelved(&app), 88 + index, "it is still on its way");
        let (mut messages, mut departments) = (Vec::new(), Vec::new());
        for _ in 0..SECOND {
            step(&mut app, 1);
            messages.extend(shelved.read(&app));
            departments.extend(completed.read(&app).iter().map(|it| it.department));
        }
        assert_eq!(messages.len(), 1);
        assert_eq!(
            (messages[0].packing_box, messages[0].kind),
            (packing_box, kind)
        );
        assert_eq!(boxes_shelved(&app), 89 + index);
        assert_eq!(departments, [kind.department()]);
    }
    assert_eq!(boxes_shelved(&app), 96);
    assert_eq!(state(&app), GameState::Won);

    // Keep Looking Around.
    enter(&mut app, GameState::Playing);
    step(&mut app, SECOND);
    for button in [MouseButton::Left, MouseButton::Right] {
        click(&mut app, button);
    }
    step(&mut app, SECOND);
    assert_eq!(state(&app), GameState::Playing);
    assert!(completed.read(&app).is_empty());
}

#[test]
fn messages_about_things_that_are_no_box_change_nothing() {
    let mut app = test_app();
    let dummy = app.world_mut().spawn_empty().id();
    let kind = ItemKind(0);
    for _ in 0..100 {
        app.world_mut().write_message(BoxShelved {
            packing_box: dummy,
            kind,
        });
        app.world_mut().write_message(BoxRejected {
            packing_box: dummy,
            spot: dummy,
        });
    }
    step(&mut app, 2);
    let gone = app.world_mut().spawn_empty().id();
    app.world_mut().despawn(gone);
    for packing_box in [dummy, gone] {
        put(&mut app, packing_box, BoxPlace::Arms);
        LandBox(packing_box).apply(app.world_mut());
    }
    assert_eq!(boxes_shelved(&app), 0);
    assert_eq!(carried(&app), None);
    assert_eq!(state(&app), GameState::Playing);
}

#[test]
fn a_box_can_be_put_straight_into_every_kind_of_place() {
    let mut app = test_app();
    let packing_box = spawn_box(&mut app, 0, true);
    let slot = station_slot(&mut app, 2);
    let pallet = find::<PalletSpot>(&mut app, |spot| spot.index == 5);
    let shelf = box_spot(&mut app, Department::Produce, 1, 1);
    let mut shelved = Reader::<BoxShelved>::new(&app);
    for place in [
        BoxPlace::At(slot),
        BoxPlace::Arms,
        BoxPlace::At(pallet),
        BoxPlace::Arms,
        BoxPlace::At(shelf),
    ] {
        put(&mut app, packing_box, place);
        let holds = |entity, held: Option<Entity>| {
            assert_eq!(held == Some(packing_box), place == BoxPlace::At(entity));
        };
        holds(slot, in_slot(&app, slot));
        holds(pallet, on_pallet(&app, pallet));
        holds(shelf, on_shelf(&app, shelf));
        assert_eq!(carried(&app).is_some(), place == BoxPlace::Arms);
        if let BoxPlace::At(entity) = place {
            assert_eq!(transform(&app, packing_box), transform(&app, entity));
        }
    }
    assert_eq!(boxes_shelved(&app), 1);
    assert!(shelved.read(&app).is_empty());

    // A place holds one box, and so do the arms.
    let other = spawn_box(&mut app, 1, true);
    put(&mut app, other, BoxPlace::At(shelf));
    assert_eq!(on_shelf(&app, shelf), Some(packing_box));
}

fn press_f6(app: &mut App, shift: bool) {
    let mut keys = app.world_mut().resource_mut::<ButtonInput<KeyCode>>();
    keys.reset_all();
    if shift {
        keys.press(KeyCode::ShiftLeft);
    }
    keys.press(KeyCode::F6);
    step(app, 3);
}

/// Checks that no kind has more than one box or 12 items.
fn assert_no_extras(app: &mut App) {
    let (mut items, mut boxes) = ([0; 96], [0; 96]);
    let world = app.world_mut();
    for item in world.query::<&Item>().iter(world) {
        items[item.kind.0 as usize] += 1;
    }
    for packing_box in world.query::<&PackingBox>().iter(world) {
        if let Some(kind) = packing_box.kind {
            boxes[kind.0 as usize] += 1;
            assert!(packing_box.items.len() <= BOX_CAPACITY);
        }
    }
    assert!(items.iter().all(|&count| count <= 12), "{items:?}");
    assert!(boxes.iter().all(|&count| count <= 1), "{boxes:?}");
}

#[test]
fn the_debug_key_brings_every_box_once_and_uses_what_is_there() {
    let mut app = test_app();
    // Three loose baguettes, one of them in the basket, and a box with four
    // more at the station.
    let slot = station_slot(&mut app, 0);
    let open = spawn_box(&mut app, 13, false);
    let extra = {
        let mut packing_box = app.world_mut().get_mut::<PackingBox>(open).unwrap();
        packing_box.items.split_off(4)
    };
    for &item in &extra[..5] {
        app.world_mut().despawn(item);
    }
    for (index, &item) in extra[5..].iter().enumerate() {
        app.world_mut()
            .entity_mut(item)
            .remove::<(Packed, ChildOf, RigidBodyDisabled, ColliderDisabled)>()
            .insert(Transform::from_xyz(index as f32, 0.3, 9.0));
    }
    put(&mut app, open, BoxPlace::At(slot));
    assert!(app.world_mut().resource_mut::<Basket>().add(extra[5]));
    app.world_mut().entity_mut(extra[5]).insert(Carried);
    step(&mut app, 2);

    for department in Department::ALL {
        for spot in 0..12 {
            let spot = box_spot(&mut app, department, spot / 6, spot % 6);
            look_at(&mut app, spot);
            press_f6(&mut app, false);
            let carried = carried(&app).unwrap();
            let packing_box = app.world().get::<PackingBox>(carried).unwrap();
            assert!(packing_box.taped && packing_box.is_full());
            assert_eq!(packing_box.department(), Some(department));
            // Does nothing with full arms.
            press_f6(&mut app, false);
            assert_eq!(self::carried(&app), Some(carried));
            assert_eq!(state(&app), GameState::Playing);
            click(&mut app, MouseButton::Right);
            assert_eq!(on_shelf(&app, spot), Some(carried));
            step(&mut app, SECOND);
        }
        assert_no_extras(&mut app);
    }
    assert_eq!(state(&app), GameState::Won);
    assert!(app.world().resource::<Basket>().items.is_empty());
    assert_eq!(in_slot(&app, slot), None);
    assert_eq!(app.world().get::<PackingBox>(open).unwrap().items.len(), 12);
    let overall = app.world().resource::<Progress>().overall();
    assert_eq!(overall.boxes_shelved, 96);

    enter(&mut app, GameState::Playing);
    step(&mut app, 2);
    press_f6(&mut app, false);
    press_f6(&mut app, true);
    assert_eq!(carried(&app), None);
    assert_no_extras(&mut app);
}

#[test]
fn the_debug_key_with_shift_leaves_one_box_to_shelve() {
    let mut app = test_app();
    press_f6(&mut app, true);
    assert_eq!(boxes_shelved(&app), 95);
    assert_eq!(state(&app), GameState::Playing);
    assert_no_extras(&mut app);
    let last = carried(&app).unwrap();
    let department = app
        .world()
        .get::<PackingBox>(last)
        .unwrap()
        .department()
        .unwrap();
    let spot = (0..12)
        .map(|spot| box_spot(&mut app, department, spot / 6, spot % 6))
        .collect::<Vec<_>>()
        .into_iter()
        .find(|&spot| on_shelf(&app, spot).is_none())
        .unwrap();
    press_f6(&mut app, true);
    assert_eq!(carried(&app), Some(last));
    look_at(&mut app, spot);
    click(&mut app, MouseButton::Right);
    step(&mut app, SECOND);
    assert_eq!(state(&app), GameState::Won);
}

#[test]
fn a_pause_that_lands_the_last_box_wins_once() {
    let mut app = test_app();
    press_f6(&mut app, true);
    let last = carried(&app).unwrap();
    let kind = app.world().get::<PackingBox>(last).unwrap().kind.unwrap();
    let spot = (0..12)
        .map(|spot| box_spot(&mut app, kind.department(), spot / 6, spot % 6))
        .collect::<Vec<_>>()
        .into_iter()
        .find(|&spot| on_shelf(&app, spot).is_none())
        .unwrap();
    look_at(&mut app, spot);
    let mut shelved = Reader::<BoxShelved>::new(&app);
    let mut completed = Reader::<DepartmentCompleted>::new(&app);
    click(&mut app, MouseButton::Right);
    step(&mut app, 5);
    assert_eq!(boxes_shelved(&app), 95);

    enter(&mut app, GameState::Paused);
    let (mut messages, mut departments) = (Vec::new(), Vec::new());
    for _ in 0..SECOND {
        step(&mut app, 1);
        messages.extend(shelved.read(&app).iter().map(|it| it.packing_box));
        departments.extend(completed.read(&app).iter().map(|it| it.department));
    }
    assert_eq!(messages, [last]);
    assert_eq!(departments, [kind.department()]);
    assert_eq!(boxes_shelved(&app), 96);
    assert_eq!(state(&app), GameState::Won);
}

#[test]
fn the_debug_key_uses_empty_boxes_when_there_are_96() {
    let mut app = test_app();
    app.insert_resource(BoxSupply::default());
    step(&mut app, SECOND);
    press_f6(&mut app, true);
    step(&mut app, SECOND);
    assert_no_extras(&mut app);
    let world = app.world_mut();
    assert_eq!(world.query::<&PackingBox>().iter(world).count(), 96);
    let overall = world.resource::<Progress>().overall();
    assert_eq!((overall.boxes_shelved, overall.items_packed), (95, 96 * 12));
}
