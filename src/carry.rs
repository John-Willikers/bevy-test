//! Picking up items and carrying them in the basket.

mod basket_view;
mod targeting;

use avian3d::{dynamics::solver::islands::WakeBody, prelude::*};
use bevy::{
    input::mouse::{AccumulatedMouseScroll, MouseScrollUnit},
    prelude::*,
};

use crate::core::*;

/// Seconds between two items while the button is held.
const COLLECT_INTERVAL: f32 = 0.12;

/// How far a touchpad scrolls to select the next item.
const PIXELS_PER_STEP: f32 = 100.0;

pub struct CarryPlugin;

impl Plugin for CarryPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins((targeting::TargetingPlugin, basket_view::BasketViewPlugin))
            .add_systems(
                Update,
                (select_item, collect_items)
                    .chain()
                    .after(UpdateLookTarget)
                    .run_if(in_state(GameState::Playing)),
            )
            .add_observer(leave_physics);
    }
}

/// How the current press of the collect button is going.
#[derive(Default)]
struct Collecting {
    /// The press began while playing, not on a menu button.
    active: bool,
    /// Seconds until the next item.
    wait: f32,
}

fn collect_items(
    mut commands: Commands,
    time: Res<Time>,
    buttons: Res<ButtonInput<MouseButton>>,
    look_target: Res<LookTarget>,
    items: Query<&Item>,
    mut basket: ResMut<Basket>,
    mut picked_up: MessageWriter<ItemPickedUp>,
    mut collecting: Local<Collecting>,
) {
    if buttons.just_pressed(MouseButton::Left) {
        *collecting = Collecting {
            active: true,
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
    if !basket.is_full() && basket.add(entity) {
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
        .insert((
            RigidBodyDisabled,
            ColliderDisabled,
            LinearVelocity::ZERO,
            AngularVelocity::ZERO,
        ))
        .remove::<ChildOf>();
}

#[cfg(test)]
mod test_support {
    use std::time::Duration;

    use avian3d::prelude::*;
    use bevy::{input::mouse::AccumulatedMouseScroll, prelude::*, time::TimeUpdateStrategy};

    use super::CarryPlugin;
    use crate::{
        core::{CorePlugin, ItemKind, PlayerCamera},
        models::{ItemAssets, ModelsPlugin, spawn_item},
    };

    pub const EYE_HEIGHT: f32 = 1.6;

    /// The basket and physics without rendering: a floor, and a camera that
    /// looks along -Z. Tests set the input resources themselves.
    pub fn test_app() -> App {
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
        app.finish();
        app.cleanup();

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
        app.world_mut()
            .resource_mut::<NextState<GameState>>()
            .set(GameState::Menu);
        step(&mut app, 2);
        press(&mut app, MouseButton::Left);
        app.world_mut()
            .resource_mut::<NextState<GameState>>()
            .set(GameState::Playing);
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
}
