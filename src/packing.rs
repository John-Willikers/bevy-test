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
    core::{BOX_CAPACITY, ItemKind, Packed, PackingBox},
    warehouse::{PackingBoxAssets, spawn_packing_box},
};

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
        .add_observer(leave_physics);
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
            commands.entity(item).insert((
                Packed { packing_box },
                ChildOf(packing_box),
                motion::packed_place(kind, index),
            ));
        }
    }
    packing_box
}

/// Items can also get in a box straight from the floor.
fn leave_physics(
    packed: On<Add<Packed>>,
    sleeping: Query<(), With<Sleeping>>,
    mut commands: Commands,
) {
    // Whatever leans on a sleeping item has to fall when it is gone.
    if sleeping.contains(packed.entity) {
        commands.queue_silenced(WakeBody(packed.entity));
    }
    commands.entity(packed.entity).insert((
        RigidBodyDisabled,
        ColliderDisabled,
        LinearVelocity::ZERO,
        AngularVelocity::ZERO,
    ));
}

#[cfg(test)]
mod test_support {
    use bevy::prelude::*;

    pub use crate::carry::test_support::*;
    use crate::{
        core::*,
        packing::{PackingPlugin, supply::BoxSupply},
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
