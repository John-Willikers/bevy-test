//! Packing items into boxes at the station and taping them up.

// Systems ask for everything they need as parameters.
#![allow(clippy::too_many_arguments, clippy::type_complexity)]

mod closing;
#[cfg(debug_assertions)]
mod debug_key;
mod handling;
mod motion;
mod rules;
mod sparkle;
mod supply;

use avian3d::{dynamics::solver::islands::WakeBody, prelude::*};
use bevy::prelude::*;

use crate::{
    core::{BOX_CAPACITY, Item, ItemKind, Packed, PackingBox},
    models::ItemAssets,
    warehouse::{PackingBoxAssets, spawn_packing_box},
};

pub use motion::Wobble;
// For shelving's debug key.
#[cfg(debug_assertions)]
pub use motion::packed_place;
#[cfg(debug_assertions)]
pub use rules::MAX_BOXES;
// Set `BoxSupply::paused` while boxes are being replaced.
#[allow(unused_imports)] // For saving.
pub use supply::BoxSupply;

pub struct PackingPlugin;

impl Plugin for PackingPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins((
            supply::plugin,
            handling::plugin,
            motion::plugin,
            sparkle::plugin,
            closing::plugin,
        ))
        .add_observer(leave_physics)
        .add_observer(become_body);
        #[cfg(debug_assertions)]
        app.add_plugins(debug_key::plugin);
    }
}

/// Creates a box in the state it was saved in, without animations or
/// messages. It gets its lid and tape by itself, and [`Progress`] counts its
/// items. The caller creates the items with `spawn_item`, all of this kind and
/// at most [`BOX_CAPACITY`], and puts the box in its slot or spot, if any.
///
/// [`Progress`]: crate::core::Progress
#[allow(dead_code)] // For saving.
pub fn restore_packing_box(
    commands: &mut Commands,
    assets: &PackingBoxAssets,
    transform: Transform,
    kind: Option<ItemKind>,
    items: &[Entity],
    taped: bool,
) -> Entity {
    debug_assert!(items.len() <= BOX_CAPACITY && (items.is_empty() || kind.is_some()));
    let packing_box = spawn_packing_box(commands, assets, transform);
    commands.entity(packing_box).insert(PackingBox {
        // An empty box has no claim, and only a full one can be taped.
        kind: kind.filter(|_| !items.is_empty()),
        items: items.to_vec(),
        taped: taped && items.len() == BOX_CAPACITY,
    });
    if let Some(kind) = kind {
        for (index, &item) in items.iter().enumerate() {
            commands
                .entity(item)
                // First, so that the item isn't a body when it gets its parent.
                .insert(Packed { packing_box })
                .insert((ChildOf(packing_box), motion::packed_place(kind, index)));
        }
    }
    packing_box
}

/// A packed item is no body at all, not just a disabled one. For bodies that
/// are children, the physics engine keeps calculating the [`Transform`] from
/// its own idea of where the parent is, and they creep out of a moved box.
fn leave_physics(
    packed: On<Add<Packed>>,
    sleeping: Query<(), With<Sleeping>>,
    mut commands: Commands,
) {
    // Whatever leans on a sleeping item has to fall when it is gone.
    if sleeping.contains(packed.entity) {
        commands.queue_silenced(WakeBody(packed.entity));
    }
    commands
        .entity(packed.entity)
        // An item from the basket has them. Adding them again would make
        // physics find its collider.
        .insert_if_new((RigidBodyDisabled, ColliderDisabled))
        // One at a time: a collider without its body is reported as a mistake.
        .remove::<Collider>()
        .remove::<RigidBody>();
}

/// The item is a body again, but still a disabled one, as in the basket.
fn become_body(
    packed: On<Remove<Packed>>,
    items: Query<&Item>,
    assets: Res<ItemAssets>,
    mut commands: Commands,
) {
    if let Ok(item) = items.get(packed.entity) {
        // The item may also be gone altogether.
        commands
            .entity(packed.entity)
            .try_insert((RigidBody::Dynamic, assets.collider(item.kind)));
    }
}

#[cfg(test)]
pub mod test_support {
    use avian3d::{dynamics::solver::solver_body::SolverBodyIndex, prelude::*};
    use bevy::{ecs::system::RunSystemOnce, prelude::*};

    pub use crate::carry::test_support::*;
    use crate::{
        core::*,
        packing::{PackingPlugin, motion::packed_place, supply::BoxSupply},
        warehouse::WarehousePlugin,
    };

    /// Frames in a second.
    pub const SECOND: usize = 64;

    /// The basket, the warehouse and packing, without rendering.
    pub fn packing_app() -> App {
        test_app_with(|app| {
            app.add_plugins((WarehousePlugin, PackingPlugin));
        })
    }

    pub fn packing_app_without_boxes() -> App {
        test_app_with(|app| {
            app.add_plugins((WarehousePlugin, PackingPlugin))
                .insert_resource(BoxSupply::paused());
        })
    }

    /// Waits for the first boxes, and returns them in the order of the slots.
    pub fn station_boxes(app: &mut App) -> Vec<Entity> {
        step(app, 2 * SECOND);
        let mut slots = app.world_mut().query::<&StationSlot>();
        let mut slots: Vec<_> = slots.iter(app.world()).copied().collect();
        slots.sort_by_key(|slot| slot.index);
        slots.iter().filter_map(|slot| slot.packing_box).collect()
    }

    pub fn basket(app: &App) -> &Basket {
        app.world().resource::<Basket>()
    }

    pub fn contents(app: &App, packing_box: Entity) -> &PackingBox {
        app.world().get::<PackingBox>(packing_box).unwrap()
    }

    /// Checks that all items of the box stand in their compartments, and that
    /// physics has nothing to do with them.
    pub fn assert_in_place(app: &App, packing_box: Entity) {
        let contents = contents(app, packing_box);
        for (index, &item) in contents.items.iter().enumerate() {
            let entity = app.world().entity(item);
            let place = entity.get::<Transform>().unwrap();
            let goal = packed_place(contents.kind.unwrap(), index);
            let offset = place.translation.distance(goal.translation);
            assert!(offset < 1e-4, "item {index} is {offset} m off");
            assert!((place.scale - goal.scale).length() < 1e-4);
            assert_eq!(entity.get::<ChildOf>().unwrap().parent(), packing_box);
            assert_eq!(entity.get::<Packed>().unwrap().packing_box, packing_box);
            assert!(!entity.contains::<Carried>());
            assert!(!entity.contains::<RigidBody>());
            assert!(!entity.contains::<SolverBodyIndex>());
            assert!(!entity.contains::<Collider>());
            assert!(!entity.contains::<ColliderOf>());
        }
    }

    /// Whether spatial queries find the collider.
    pub fn is_found_by_physics(app: &mut App, collider: Entity) -> bool {
        app.world_mut()
            .run_system_once(move |space: SpatialQuery| {
                space
                    .shape_intersections(
                        &Collider::cuboid(100.0, 100.0, 100.0),
                        Vec3::ZERO,
                        Quat::IDENTITY,
                        &SpatialQueryFilter::DEFAULT,
                    )
                    .contains(&collider)
            })
            .unwrap()
    }

    pub fn packed_count(app: &App) -> usize {
        app.world().resource::<Progress>().overall().items_packed
    }

    /// The refusals in the last two frames.
    pub fn rejections(app: &App) -> usize {
        app.world().resource::<Messages<ItemRejected>>().len()
    }

    /// Puts new items of these kinds in the basket.
    pub fn fill_basket(app: &mut App, kinds: &[u8]) -> Vec<Entity> {
        let items = kinds
            .iter()
            .map(|&kind| {
                let item = spawn_test_item(app, kind, Transform::from_xyz(0.0, 0.5, 5.0));
                assert!(app.world_mut().resource_mut::<Basket>().add(item));
                app.world_mut().entity_mut(item).insert(Carried);
                item
            })
            .collect();
        step(app, 2);
        items
    }

    /// Moves the player in front of the box.
    pub fn look_at_box(app: &mut App, packing_box: Entity) {
        let place = app
            .world()
            .get::<Transform>(packing_box)
            .unwrap()
            .translation;
        let mut cameras = app
            .world_mut()
            .query_filtered::<&mut Transform, With<PlayerCamera>>();
        *cameras.single_mut(app.world_mut()).unwrap() =
            Transform::from_translation(place + Vec3::new(0.0, 0.8, 1.0))
                .looking_at(place + Vec3::Y * 0.1, Vec3::Y);
        step(app, 2);
        assert_eq!(
            *app.world().resource::<LookTarget>(),
            LookTarget::Box(packing_box)
        );
    }

    pub fn click<T: Copy + Eq + std::hash::Hash + Send + Sync + 'static>(app: &mut App, button: T) {
        press(app, button);
        release(app, button);
    }

    pub fn enter(app: &mut App, state: GameState) {
        app.world_mut()
            .resource_mut::<NextState<GameState>>()
            .set(state);
    }
}
