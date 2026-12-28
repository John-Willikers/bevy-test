//! The whole way of a box in the real warehouse, without rendering. The boxes
//! are full and taped by hand, as the packing area isn't needed for this.

use std::time::Duration;

use avian3d::prelude::*;
use bevy::{input::mouse::AccumulatedMouseScroll, time::TimeUpdateStrategy};

use super::*;
use crate::{
    carry::CarryPlugin,
    models::{ItemAssets, ModelsPlugin, spawn_item},
    warehouse::{
        BOX_SIZE, PackingBoxAssets, WarehousePlugin, compartment_position, spawn_packing_box,
    },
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
        ShelvingPlugin,
    ))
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
                let packing_box = spawn_packing_box(&mut commands, &assets, Transform::default());
                let items = (0..BOX_CAPACITY)
                    .map(|index| {
                        let at = Transform::from_translation(compartment_position(index));
                        let item = spawn_item(&mut commands, &item_assets, kind, at);
                        commands.entity(item).insert((
                            Packed { packing_box },
                            RigidBodyDisabled,
                            ColliderDisabled,
                            ChildOf(packing_box),
                        ));
                        item
                    })
                    .collect();
                commands.entity(packing_box).insert(PackingBox {
                    kind: Some(kind),
                    items,
                    taped,
                });
                packing_box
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
            let wanted = global(packing_box).transform_point(compartment_position(index));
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
    put(&mut app, packing_box, BoxPlace::At(slot));
    look_at(&mut app, slot);
    // What the packing area does with the click.
    app.add_systems(
        Update,
        |buttons: Res<ButtonInput<MouseButton>>, mut boxes: Query<&mut PackingBox>| {
            if buttons.just_pressed(MouseButton::Left) {
                boxes.single_mut().unwrap().items.clear();
            }
        },
    );
    click(&mut app, MouseButton::Left);
    assert!(!app.world().entity(packing_box).contains::<Wobble>());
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
