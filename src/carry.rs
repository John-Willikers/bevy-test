//! Picking up items and carrying them in the basket.

// Systems ask for everything they need as parameters.
#![allow(clippy::too_many_arguments, clippy::type_complexity)]

mod basket_view;
mod targeting;

pub use basket_view::BasketShake;

use avian3d::{dynamics::solver::islands::WakeBody, prelude::*};
use bevy::{
    input::mouse::{AccumulatedMouseScroll, MouseScrollUnit},
    prelude::*,
};

use crate::core::*;

/// Seconds between two items while the button is held.
const COLLECT_INTERVAL: f32 = 0.12;

/// How far in front of the eyes an item is dropped, if there is room.
const DROP_DISTANCE: f32 = 1.0;
/// Space kept between a dropped item and what is in front of it.
const DROP_MARGIN: f32 = 0.02;
/// Speed of a dropped item away from the player.
const DROP_SPEED: f32 = 0.6;
/// How far a touchpad scrolls to select the next item.
const PIXELS_PER_STEP: f32 = 100.0;

pub struct CarryPlugin;

impl Plugin for CarryPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins((targeting::TargetingPlugin, basket_view::BasketViewPlugin))
            .add_systems(
                Update,
                (
                    (select_item, drop_item).run_if(hands_are_free),
                    collect_items,
                )
                    .chain()
                    .after(UpdateLookTarget)
                    .run_if(in_state(GameState::Playing)),
            )
            .add_observer(leave_physics);
    }
}

/// The basket is put away while the player carries a box.
fn hands_are_free(carried_box: Res<CarriedBox>) -> bool {
    carried_box.0.is_none()
}

/// How the current press of the collect button is going.
#[derive(Default)]
struct Collecting {
    /// The press began while playing with free hands.
    active: bool,
    /// The full basket has already been shaken for this press.
    refused: bool,
    /// Seconds until the next item.
    wait: f32,
}

fn collect_items(
    mut commands: Commands,
    time: Res<Time>,
    state: Res<State<GameState>>,
    carried_box: Res<CarriedBox>,
    buttons: Res<ButtonInput<MouseButton>>,
    look_target: Res<LookTarget>,
    items: Query<&Item>,
    mut basket: ResMut<Basket>,
    mut picked_up: MessageWriter<ItemPickedUp>,
    mut shake: ResMut<BasketShake>,
    mut collecting: Local<Collecting>,
) {
    // A press that was used on a menu button, or while the basket was put
    // away, does nothing here.
    if state.is_changed() || !hands_are_free(carried_box) {
        collecting.active = false;
        return;
    }
    if buttons.just_pressed(MouseButton::Left) {
        *collecting = Collecting {
            active: true,
            refused: false,
            wait: 0.0,
        };
    } else if !buttons.pressed(MouseButton::Left) {
        collecting.active = false;
    }
    collecting.wait -= time.delta_secs();
    if !collecting.active || collecting.wait > 0.0 {
        return;
    }

    let LookTarget::Item(entity) = *look_target else {
        return;
    };
    let Ok(item) = items.get(entity) else {
        return;
    };
    if basket.is_full() {
        if !collecting.refused {
            collecting.refused = true;
            shake.start();
        }
    } else if basket.add(entity) {
        collecting.wait = COLLECT_INTERVAL;
        commands.entity(entity).insert(Carried);
        picked_up.write(ItemPickedUp {
            item: entity,
            kind: item.kind,
        });
    }
}

/// Scrolling down selects the next item.
fn select_item(
    scroll: Res<AccumulatedMouseScroll>,
    mut basket: ResMut<Basket>,
    // Touchpads scroll by less than a step at a time.
    mut remainder: Local<f32>,
) {
    if scroll.delta.y == 0.0 {
        return;
    }
    *remainder -= match scroll.unit {
        MouseScrollUnit::Line => scroll.delta.y,
        MouseScrollUnit::Pixel => scroll.delta.y / PIXELS_PER_STEP,
    };
    let steps = remainder.trunc();
    *remainder -= steps;
    if steps != 0.0 {
        basket.select_by(steps as i32);
    }
}

/// Puts the selected item back in the world, in front of the player.
fn drop_item(
    mut commands: Commands,
    keys: Res<ButtonInput<KeyCode>>,
    spatial: SpatialQuery,
    camera: Single<(Entity, &GlobalTransform), With<PlayerCamera>>,
    parents: Query<&ChildOf>,
    sensors: Query<(), With<Sensor>>,
    items: Query<&Collider, (With<Item>, With<Carried>)>,
    loose_items: Query<(), (With<Item>, Without<Carried>)>,
    mut basket: ResMut<Basket>,
) {
    if !keys.just_pressed(KeyCode::KeyQ) {
        return;
    }
    let Some(item) = basket.selected_item() else {
        return;
    };
    let Ok(collider) = items.get(item) else {
        return;
    };
    // In the basket, physics scales it down along with the item.
    let mut collider = collider.clone();
    collider.set_scale(Vec3::ONE, 10);

    let (camera, eye) = *camera;
    let origin = eye.translation();
    // Forwards even when the player looks straight down or up.
    let forward = Vec3::Y.cross(*eye.right()).normalize_or(Vec3::NEG_Z);
    let rotation = Transform::default().looking_to(forward, Vec3::Y).rotation;
    let height = eye.forward().y.clamp(-0.7, 0.2) - 0.2;
    let direction = Dir3::new(forward + Vec3::Y * height).unwrap_or(Dir3::NEG_Z);

    // Stop at the first obstacle, so it can't end up behind or inside a wall,
    // the floor or another item.
    let player = parents.root_ancestor(camera);
    let around_eye = spatial.point_intersections(origin, &SpatialQueryFilter::DEFAULT);
    let hit = spatial.cast_shape_predicate(
        &collider,
        origin,
        rotation,
        direction,
        &ShapeCastConfig::from_max_distance(DROP_DISTANCE),
        &SpatialQueryFilter::DEFAULT,
        &|entity| {
            !sensors.contains(entity)
                && parents.root_ancestor(entity) != player
                && (loose_items.contains(entity) || !around_eye.contains(&entity))
        },
    );
    let distance = hit.map_or(DROP_DISTANCE, |hit| (hit.distance - DROP_MARGIN).max(0.0));
    let position = origin + direction * distance;
    let transform = Transform::from_translation(position).with_rotation(rotation);

    basket.remove(item);
    commands
        .entity(item)
        .insert((
            transform,
            GlobalTransform::from(transform),
            Position(position),
            Rotation(rotation),
            LinearVelocity(forward * DROP_SPEED),
            AngularVelocity::ZERO,
        ))
        .remove::<(Carried, RigidBodyDisabled, ColliderDisabled)>();
}

fn leave_physics(
    carried: On<Add<Carried>>,
    sleeping: Query<(), With<Sleeping>>,
    mut commands: Commands,
) {
    // Whatever leans on a sleeping item has to fall when it is gone.
    if sleeping.contains(carried.entity) {
        commands.queue_silenced(WakeBody(carried.entity));
    }
    commands
        .entity(carried.entity)
        // An item from a box has them. Adding them again would make physics
        // find its collider.
        .insert_if_new((RigidBodyDisabled, ColliderDisabled))
        .insert((LinearVelocity::ZERO, AngularVelocity::ZERO))
        .remove::<ChildOf>();
}

#[cfg(test)]
pub mod test_support {
    use std::time::Duration;

    use avian3d::prelude::*;
    use bevy::{input::mouse::AccumulatedMouseScroll, prelude::*, time::TimeUpdateStrategy};

    use super::CarryPlugin;
    use crate::{
        core::{CorePlugin, GameState, ItemKind, PlayerCamera},
        models::{ItemAssets, ModelsPlugin, spawn_item},
    };

    pub const EYE_HEIGHT: f32 = 1.6;

    /// The basket and physics without rendering: a floor, and a camera that
    /// looks along -Z. Tests set the input resources themselves.
    pub fn test_app() -> App {
        test_app_with(|_| {})
    }

    /// The same, with more plugins.
    pub fn test_app_with(add_plugins: impl FnOnce(&mut App)) -> App {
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
            CarryPlugin,
        ))
        .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_secs_f64(
            1.0 / 64.0,
        )));
        add_plugins(&mut app);
        app.finish();
        app.cleanup();
        // The game starts in the menu.
        app.world_mut()
            .resource_mut::<NextState<GameState>>()
            .set(GameState::Playing);

        app.world_mut().spawn((
            RigidBody::Static,
            Collider::cuboid(100.0, 1.0, 100.0),
            Transform::from_xyz(0.0, -0.5, 0.0),
        ));
        app.world_mut().spawn((
            PlayerCamera,
            Projection::default(),
            Transform::from_xyz(0.0, EYE_HEIGHT, 0.0),
        ));
        app.update();
        app
    }

    pub fn spawn_test_item(app: &mut App, kind: u8, transform: Transform) -> Entity {
        let world = app.world_mut();
        let item = world.resource_scope(|world, assets: Mut<ItemAssets>| {
            spawn_item(&mut world.commands(), &assets, ItemKind(kind), transform)
        });
        world.flush();
        item
    }

    /// An item that hangs in the air.
    pub fn spawn_still_item(app: &mut App, kind: u8, transform: Transform) -> Entity {
        let item = spawn_test_item(app, kind, transform);
        app.world_mut().entity_mut(item).insert(GravityScale(0.0));
        item
    }

    pub fn press<T: Copy + Eq + std::hash::Hash + Send + Sync + 'static>(app: &mut App, input: T) {
        app.world_mut()
            .resource_mut::<ButtonInput<T>>()
            .press(input);
        step(app, 1);
    }

    pub fn release<T: Copy + Eq + std::hash::Hash + Send + Sync + 'static>(
        app: &mut App,
        input: T,
    ) {
        app.world_mut()
            .resource_mut::<ButtonInput<T>>()
            .release(input);
        step(app, 1);
    }

    /// Turns the mouse wheel by some steps; down is negative.
    pub fn scroll(app: &mut App, steps: f32) {
        app.world_mut()
            .resource_mut::<AccumulatedMouseScroll>()
            .delta
            .y = steps;
        step(app, 1);
    }

    /// Runs frames of 1/64 s, and does what the input plugin does after each.
    pub fn step(app: &mut App, frames: usize) {
        for _ in 0..frames {
            app.update();
            let world = app.world_mut();
            world.resource_mut::<ButtonInput<KeyCode>>().clear();
            world.resource_mut::<ButtonInput<MouseButton>>().clear();
            *world.resource_mut::<AccumulatedMouseScroll>() = default();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{test_support::*, *};

    const SECOND: usize = 64;

    fn basket(app: &App) -> &Basket {
        app.world().resource::<Basket>()
    }

    fn ahead(distance: f32) -> Transform {
        Transform::from_xyz(0.0, EYE_HEIGHT, -distance)
    }

    /// Apples in a row away from the player, nearest first.
    fn spawn_row(app: &mut App, count: usize) -> Vec<Entity> {
        let items = (0..count)
            .map(|index| spawn_still_item(app, 0, ahead(1.0 + 0.2 * index as f32)))
            .collect();
        step(app, 2);
        items
    }

    #[test]
    fn a_click_picks_up_one_item() {
        let mut app = test_app();
        let items = spawn_row(&mut app, 2);
        press(&mut app, MouseButton::Left);
        release(&mut app, MouseButton::Left);
        step(&mut app, SECOND);

        assert_eq!(basket(&app).items, items[..1]);
        let world = app.world();
        assert!(world.entity(items[0]).contains::<Carried>());
        assert!(world.entity(items[0]).contains::<RigidBodyDisabled>());
        assert!(!world.entity(items[1]).contains::<Carried>());
    }

    #[test]
    fn holding_the_button_collects_everything_in_view() {
        let mut app = test_app();
        let items = spawn_row(&mut app, 5);
        press(&mut app, MouseButton::Left);
        let mut messages = 0;
        let mut cursor = app
            .world()
            .resource::<Messages<ItemPickedUp>>()
            .get_cursor();
        for _ in 0..SECOND {
            step(&mut app, 1);
            messages += cursor
                .read(app.world().resource::<Messages<ItemPickedUp>>())
                .count();
        }
        assert_eq!(basket(&app).items, items);
        assert_eq!(messages, 5);
    }

    #[test]
    fn a_button_held_since_the_menu_collects_nothing() {
        let mut app = test_app();
        spawn_row(&mut app, 1);
        enter(&mut app, GameState::Menu);
        step(&mut app, 2);
        press(&mut app, MouseButton::Left);
        enter(&mut app, GameState::Playing);
        step(&mut app, SECOND);
        assert!(basket(&app).items.is_empty());
    }

    #[test]
    fn packed_items_are_left_alone() {
        let mut app = test_app();
        let items = spawn_row(&mut app, 1);
        let packing_box = app.world_mut().spawn(PackingBox::default()).id();
        app.world_mut()
            .entity_mut(items[0])
            .insert(Packed { packing_box });
        press(&mut app, MouseButton::Left);
        assert_eq!(
            *app.world().resource::<LookTarget>(),
            LookTarget::Box(packing_box)
        );
        assert!(basket(&app).items.is_empty());
    }

    #[test]
    fn what_rested_on_a_picked_up_item_falls() {
        let mut app = test_app();
        // Two bread loaves, the upper one resting on the lower one.
        let lower = spawn_test_item(&mut app, 12, Transform::from_xyz(0.0, 0.08, -1.0));
        let upper = spawn_test_item(&mut app, 12, Transform::from_xyz(0.0, 0.235, -1.0));
        step(&mut app, 5 * SECOND);
        let height = |app: &App| app.world().get::<Transform>(upper).unwrap().translation.y;
        assert!(app.world().entity(lower).contains::<Sleeping>());
        assert!(height(&app) > 0.2);

        assert!(app.world_mut().resource_mut::<Basket>().add(lower));
        app.world_mut().entity_mut(lower).insert(Carried);
        step(&mut app, 2 * SECOND);
        assert!(height(&app) < 0.1, "{}", height(&app));
    }

    /// A basket that is exactly full, with items of different kinds.
    fn fill(app: &mut App, count: usize) -> Vec<Entity> {
        app.world_mut().resource_mut::<Basket>().capacity = count;
        let items: Vec<Entity> = (0..count)
            .map(|index| {
                let kind = (index * 5 % 96) as u8;
                let item = spawn_test_item(app, kind, Transform::from_xyz(0.0, 0.5, 3.0));
                assert!(app.world_mut().resource_mut::<Basket>().add(item));
                app.world_mut().entity_mut(item).insert(Carried);
                item
            })
            .collect();
        step(app, SECOND);
        items
    }

    fn turn_camera(app: &mut App, pitch: f32) {
        let mut cameras = app
            .world_mut()
            .query_filtered::<&mut Transform, With<PlayerCamera>>();
        cameras.single_mut(app.world_mut()).unwrap().rotation = Quat::from_rotation_x(pitch);
        step(app, 1);
    }

    #[test]
    fn dropped_items_land_on_the_floor_at_their_own_size() {
        for pitch in [0.0, -1.5, 1.5] {
            let mut app = test_app();
            let items = fill(&mut app, 24);
            turn_camera(&mut app, pitch);
            for _ in 0..24 {
                press(&mut app, KeyCode::KeyQ);
                release(&mut app, KeyCode::KeyQ);
                step(&mut app, 4);
            }
            assert!(basket(&app).items.is_empty());
            step(&mut app, 10 * SECOND);

            for item in items {
                let entity = app.world().entity(item);
                let transform = entity.get::<Transform>().unwrap();
                let place = transform.translation;
                assert!((0.02..0.8).contains(&place.y), "{place} at pitch {pitch}");
                // Round items may roll away a little.
                assert!(place.xz().length() < 8.0, "{place} at pitch {pitch}");
                assert_eq!(transform.scale, Vec3::ONE);
                assert_eq!(entity.get::<Collider>().unwrap().scale(), Vec3::ONE);
                assert!(!entity.contains::<Carried>());
                assert!(!entity.contains::<RigidBodyDisabled>());
                assert!(!entity.contains::<ColliderDisabled>());
            }
        }
    }

    #[test]
    fn a_dropped_item_stays_on_this_side_of_a_wall() {
        let mut app = test_app();
        app.world_mut().spawn((
            RigidBody::Static,
            Collider::cuboid(4.0, 4.0, 0.1),
            ahead(0.5),
        ));
        let items = fill(&mut app, 12);
        for _ in 0..12 {
            press(&mut app, KeyCode::KeyQ);
            release(&mut app, KeyCode::KeyQ);
            step(&mut app, 4);
        }
        assert!(basket(&app).items.is_empty());
        step(&mut app, 5 * SECOND);
        for item in items {
            assert!(!app.world().entity(item).contains::<Carried>());
            let place = app.world().get::<Transform>(item).unwrap().translation;
            assert!(place.z > -0.45 && place.y > 0.0, "{place}");
        }
    }

    #[test]
    fn a_dropped_item_can_be_picked_up_again() {
        let mut app = test_app();
        let items = fill(&mut app, 1);
        turn_camera(&mut app, -0.8);
        press(&mut app, KeyCode::KeyQ);
        release(&mut app, KeyCode::KeyQ);
        assert!(basket(&app).items.is_empty());
        step(&mut app, 2 * SECOND);
        let place = app.world().get::<Transform>(items[0]).unwrap().translation;
        let mut cameras = app
            .world_mut()
            .query_filtered::<&mut Transform, With<PlayerCamera>>();
        cameras
            .single_mut(app.world_mut())
            .unwrap()
            .look_at(place, Vec3::Y);
        step(&mut app, 2);
        press(&mut app, MouseButton::Left);
        assert_eq!(basket(&app).items, items);
    }

    #[test]
    fn a_full_basket_shakes_and_picks_up_nothing() {
        let mut app = test_app();
        let items = spawn_row(&mut app, 3);
        app.world_mut().resource_mut::<Basket>().capacity = 2;
        press(&mut app, MouseButton::Left);
        step(&mut app, 12);
        assert!(!app.world().resource::<BasketShake>().is_shaking());
        step(&mut app, 8);
        assert!(app.world().resource::<BasketShake>().is_shaking());
        step(&mut app, 2 * SECOND);
        assert!(!app.world().resource::<BasketShake>().is_shaking());

        assert_eq!(basket(&app).items, items[..2]);
        assert!(!app.world().entity(items[2]).contains::<Carried>());
    }

    #[test]
    fn the_basket_is_put_away_while_a_box_is_carried() {
        let mut app = test_app();
        let mut items = fill(&mut app, 3);
        app.world_mut().resource_mut::<Basket>().capacity = 12;
        let loose = spawn_row(&mut app, 1)[0];
        let packing_box = app.world_mut().spawn(PackingBox::default()).id();
        let visibility = |app: &App, item| *app.world().get::<Visibility>(item).unwrap();
        assert_eq!(visibility(&app, items[0]), Visibility::Inherited);

        app.world_mut().resource_mut::<CarriedBox>().0 = Some(packing_box);
        step(&mut app, 2);
        press(&mut app, KeyCode::KeyQ);
        release(&mut app, KeyCode::KeyQ);
        press(&mut app, MouseButton::Left);
        release(&mut app, MouseButton::Left);
        scroll(&mut app, -1.0);
        assert_eq!(basket(&app).items, items);
        assert_eq!(basket(&app).selected, 0);
        for &item in &items {
            assert_eq!(visibility(&app, item), Visibility::Hidden);
        }

        app.world_mut().resource_mut::<CarriedBox>().0 = None;
        step(&mut app, 2);
        press(&mut app, MouseButton::Left);
        items.push(loose);
        assert_eq!(basket(&app).items, items);
        step(&mut app, 1);
        for &item in &items {
            assert_eq!(visibility(&app, item), Visibility::Inherited);
        }
    }

    #[test]
    fn a_raised_capacity_takes_effect_with_items_inside() {
        let mut app = test_app();
        let mut items = fill(&mut app, 12);
        let loose = spawn_row(&mut app, 1)[0];
        press(&mut app, MouseButton::Left);
        release(&mut app, MouseButton::Left);
        assert_eq!(basket(&app).items, items);

        app.world_mut().resource_mut::<Basket>().capacity = 24;
        press(&mut app, MouseButton::Left);
        items.push(loose);
        assert_eq!(basket(&app).items, items);
    }

    #[test]
    fn the_wheel_selects_the_item_that_is_dropped() {
        let mut app = test_app();
        let items = fill(&mut app, 4);
        scroll(&mut app, -1.0);
        scroll(&mut app, -1.0);
        scroll(&mut app, 1.0);
        // Half steps, as from a touchpad, add up.
        scroll(&mut app, -0.5);
        assert_eq!(basket(&app).selected, 1);
        scroll(&mut app, -0.5);
        assert_eq!(basket(&app).selected, 2);

        press(&mut app, KeyCode::KeyQ);
        assert_eq!(basket(&app).items, [items[0], items[1], items[3]]);
        assert_eq!(basket(&app).selected_item(), Some(items[3]));
    }

    fn enter(app: &mut App, state: GameState) {
        app.world_mut()
            .resource_mut::<NextState<GameState>>()
            .set(state);
    }

    #[test]
    fn a_press_in_the_frame_play_starts_collects_nothing() {
        let mut app = test_app();
        spawn_row(&mut app, 1);
        enter(&mut app, GameState::Menu);
        step(&mut app, 2);
        enter(&mut app, GameState::Playing);
        press(&mut app, MouseButton::Left);
        step(&mut app, SECOND);
        assert!(basket(&app).items.is_empty());
        release(&mut app, MouseButton::Left);
        press(&mut app, MouseButton::Left);
        assert_eq!(basket(&app).items.len(), 1);
    }

    #[test]
    fn a_pause_ends_collecting() {
        let mut app = test_app();
        // Nothing in view yet when the button goes down.
        press(&mut app, MouseButton::Left);
        enter(&mut app, GameState::Paused);
        step(&mut app, 2);
        enter(&mut app, GameState::Playing);
        spawn_row(&mut app, 1);
        step(&mut app, SECOND);
        assert!(basket(&app).items.is_empty());
    }
}
