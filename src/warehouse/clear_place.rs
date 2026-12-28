//! Moves loose items out of the way of a box.
//!
//! The player can drop items on the table, the pallet and the shelf boards. A
//! box put there would hide them for good, and one lost item makes the game
//! impossible to finish.

use avian3d::{dynamics::solver::islands::WakeBody, prelude::*};
use bevy::{ecs::system::SystemParam, prelude::*};

use super::layout::BOX_SIZE;
use crate::core::{Carried, Item, OpenFloor, Packed};

/// Room above the box, for its lid.
const LID: f32 = 0.05;
/// How far in front of the place to look for floor to put the items on.
const IN_FRONT: f32 = 1.0;
/// Half the size of the space each item gets. No item reaches further from
/// its centre.
const ITEM_RADIUS: f32 = 0.18;
/// Between the middles of those spaces.
const SPACING: f32 = 2.0 * ITEM_RADIUS + 0.02;

type IsLooseItem = (With<Item>, Without<Carried>, Without<Packed>);

/// Makes room for a box. Ask for it as a system parameter and call
/// [`ClearPlace::clear`], or run [`clear_place`] as a one-shot system.
#[derive(SystemParam)]
pub struct ClearPlace<'w, 's> {
    commands: Commands<'w, 's>,
    space: SpatialQuery<'w, 's>,
    open_floor: Res<'w, OpenFloor>,
    loose_items: Query<'w, 's, Has<Sleeping>, IsLooseItem>,
    sensors: Query<'w, 's, (), With<Sensor>>,
}

/// [`ClearPlace::clear`] as a system of its own.
#[allow(dead_code)] // Used by whichever area works on the `World` directly.
pub fn clear_place(In(place): In<Transform>, mut clearer: ClearPlace) {
    clearer.clear(&place);
}

impl ClearPlace<'_, '_> {
    /// Moves the loose items that a box at `place` would touch to the open
    /// floor in front of it, a little above the ground so they fall. `place`
    /// is the transform of a slot or spot: where the box's underside goes.
    pub fn clear(&mut self, place: &Transform) {
        let size = BOX_SIZE + Vec3::Y * LID;
        let mut in_the_way = self.space.shape_intersections(
            &Collider::cuboid(size.x, size.y, size.z),
            place.transform_point(Vec3::Y * size.y / 2.0),
            place.rotation,
            &SpatialQueryFilter::DEFAULT,
        );
        in_the_way.retain(|&entity| self.loose_items.contains(entity));

        let mut taken = Vec::new();
        for item in in_the_way {
            let goal = self.free_spot(place, &taken);
            taken.push(goal);
            // Whatever leans on a sleeping item has to fall when it is gone.
            if self.loose_items.get(item) == Ok(true) {
                self.commands.queue_silenced(WakeBody(item));
            }
            let transform = Transform::from_translation(goal);
            self.commands.entity(item).insert((
                transform,
                GlobalTransform::from(transform),
                Position(goal),
                Rotation::default(),
                LinearVelocity::ZERO,
                AngularVelocity::ZERO,
            ));
        }
    }

    /// A point above the open floor with room for an item around it.
    fn free_spot(&self, place: &Transform, taken: &[Vec3]) -> Vec3 {
        const COLUMNS: [f32; 3] = [0.0, -1.0, 1.0];
        const ROWS: usize = 3;
        const LAYERS: usize = 6;

        let start = self.onto_open_floor(place.transform_point(Vec3::Z * IN_FRONT));
        let spot = |layer: usize, row: usize, column: f32| {
            let offset = place.rotation * Vec3::new(column, 0.0, row as f32) * SPACING;
            let height = ITEM_RADIUS + 0.1 + layer as f32 * SPACING;
            self.onto_open_floor(start + offset).with_y(height)
        };
        (0..LAYERS)
            .flat_map(|layer| (0..ROWS).map(move |row| (layer, row)))
            .flat_map(|(layer, row)| COLUMNS.map(|column| (layer, row, column)))
            .map(|(layer, row, column)| spot(layer, row, column))
            .find(|&spot| {
                taken
                    .iter()
                    .all(|other| other.distance(spot) >= SPACING - 0.01)
                    && self.is_empty(spot)
            })
            // Better in a heap than lost.
            .unwrap_or_else(|| spot(LAYERS, 0, 0.0) + Vec3::Y * SPACING * taken.len() as f32 / 4.0)
    }

    fn is_empty(&self, spot: Vec3) -> bool {
        self.space
            .shape_intersections(
                &Collider::sphere(ITEM_RADIUS),
                spot,
                Quat::IDENTITY,
                &SpatialQueryFilter::DEFAULT,
            )
            .into_iter()
            .all(|entity| self.sensors.contains(entity))
    }

    /// The closest point of the open floor.
    fn onto_open_floor(&self, point: Vec3) -> Vec3 {
        let point = point.xz();
        self.open_floor
            .areas
            .iter()
            .map(|area| point.clamp(area.min, area.max))
            .min_by(|a, b| {
                a.distance_squared(point)
                    .total_cmp(&b.distance_squared(point))
            })
            .unwrap_or(point)
            .extend(0.0)
            .xzy()
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use bevy::time::TimeUpdateStrategy;

    use super::*;
    use crate::{
        core::{BoxSpot, CorePlugin, ItemKind, PalletSpot, StationSlot},
        models::{ItemAssets, ModelsPlugin, spawn_item},
        warehouse::{PackingBoxAssets, WarehousePlugin, layout::BACK_TIER, spawn_packing_box},
    };

    fn warehouse() -> App {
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
        .add_plugins((
            PhysicsPlugins::default(),
            CorePlugin,
            ModelsPlugin,
            WarehousePlugin,
        ))
        .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_secs_f64(
            1.0 / 64.0,
        )));
        app.finish();
        app.cleanup();
        run(&mut app, 2);
        app
    }

    fn run(app: &mut App, frames: usize) {
        for _ in 0..frames {
            app.update();
        }
    }

    fn spawn_above(app: &mut App, place: &Transform, offsets: &[Vec3]) -> Vec<Entity> {
        let at: Vec<Vec3> = offsets.iter().map(|&o| place.transform_point(o)).collect();
        app.world_mut()
            .run_system_cached_with(
                |In(at): In<Vec<Vec3>>, mut commands: Commands, assets: Res<ItemAssets>| {
                    at.into_iter()
                        .enumerate()
                        .map(|(index, at)| {
                            let kind = ItemKind((index * 17 % 96) as u8);
                            let at = Transform::from_translation(at);
                            spawn_item(&mut commands, &assets, kind, at)
                        })
                        .collect::<Vec<_>>()
                },
                at,
            )
            .unwrap()
    }

    /// One place on the table, the pallet, and the lowest and highest board
    /// of every shelf.
    fn places(app: &mut App) -> Vec<Transform> {
        type Places<'a> = (
            &'a Transform,
            Option<&'a StationSlot>,
            Option<&'a PalletSpot>,
            Option<&'a BoxSpot>,
        );
        let mut query = app.world_mut().query::<Places>();
        query
            .iter(app.world())
            .filter(|(_, slot, pallet, spot)| {
                slot.is_some_and(|slot| slot.index == 1)
                    || pallet.is_some_and(|spot| spot.index == 2)
                    || spot.is_some_and(|spot| [0, 5].contains(&spot.level))
            })
            .map(|(at, ..)| *at)
            .collect()
    }

    #[test]
    fn loose_items_end_up_on_the_open_floor_and_nothing_else_moves() {
        let mut app = warehouse();
        let areas = app.world().resource::<OpenFloor>().areas.clone();
        let places = places(&mut app);
        assert_eq!(places.len(), 2 + 32);

        let offsets = [-0.4, -0.2, 0.0, 0.2, 0.4].map(|x| Vec3::new(x, 0.16, 0.0));
        let items: Vec<Vec<Entity>> = places
            .iter()
            .map(|place| spawn_above(&mut app, place, &offsets))
            .collect();
        // Most have come to rest.
        run(&mut app, 256);
        let position = |app: &App, item| app.world().get::<Transform>(item).unwrap().translation;

        // Still in the way, but not loose.
        let untouched = items[0][0];
        let packing_box = app.world_mut().spawn_empty().id();
        app.world_mut()
            .entity_mut(untouched)
            .insert((Packed { packing_box }, RigidBodyDisabled));
        let before = position(&app, untouched);

        for place in &places {
            app.world_mut()
                .run_system_cached_with(clear_place, *place)
                .unwrap();
            app.world_mut()
                .run_system_cached_with(
                    |In(at): In<Transform>,
                     mut commands: Commands,
                     assets: Res<PackingBoxAssets>| {
                        spawn_packing_box(&mut commands, &assets, at);
                    },
                    *place,
                )
                .unwrap();
        }
        let mut fastest = 0.0f32;
        for _ in 0..320 {
            app.update();
            for &item in items.iter().flatten() {
                let velocity = app.world().get::<LinearVelocity>(item).unwrap();
                fastest = fastest.max(velocity.length());
            }
        }
        assert!(fastest < 4.0, "an item shot off at {fastest} m/s");
        assert_eq!(position(&app, untouched), before);

        for (place, items) in places.iter().zip(&items) {
            for &item in items.iter().filter(|&&item| item != untouched) {
                let at = position(&app, item);
                // Those that had rolled off by themselves are on the floor too.
                assert!(
                    (0.02..0.35).contains(&at.y),
                    "{at} for {}",
                    place.translation
                );
                let in_place = place.to_matrix().inverse().transform_point3(at);
                let in_box = in_place.abs().cmplt(Vec3::new(0.55, 0.25, 0.18)).all();
                assert!(!in_box, "hidden in the box at {}", place.translation);
                // Loose items may roll a little.
                let on_open_floor = |area: &Rect| area.inflate(0.6).contains(at.xz());
                let beside = at.distance(place.translation.with_y(at.y)) < 1.5;
                assert!(beside || areas.iter().any(on_open_floor), "{at}");
            }
        }
    }

    #[test]
    fn what_leans_on_a_cleared_item_falls() {
        let mut app = warehouse();
        let place = Transform::from_xyz(5.0, 0.0, 8.0);
        // Two bread loaves; the upper one is above the box's place.
        let loaf = |app: &mut App, height| {
            app.world_mut()
                .run_system_cached_with(
                    |In(at): In<Transform>, mut commands: Commands, assets: Res<ItemAssets>| {
                        spawn_item(&mut commands, &assets, ItemKind(12), at)
                    },
                    Transform::from_xyz(5.0, height, 8.0),
                )
                .unwrap()
        };
        let lower = loaf(&mut app, 0.08);
        let uppers = [0.235, 0.39].map(|height| loaf(&mut app, height));
        run(&mut app, 320);
        assert!(app.world().entity(lower).contains::<Sleeping>());

        app.world_mut()
            .run_system_cached_with(clear_place, place)
            .unwrap();
        assert!(!app.world().entity(lower).contains::<Sleeping>());
        run(&mut app, 128);
        for item in uppers.into_iter().chain([lower]) {
            let height = app.world().get::<Transform>(item).unwrap().translation.y;
            assert!(height < 0.2, "still {height} m up");
        }
    }

    #[test]
    fn many_items_get_a_spot_each() {
        let mut app = warehouse();
        let mut spots = app.world_mut().query::<(&StationSlot, &Transform)>();
        let place = *spots
            .iter(app.world())
            .find(|(slot, _)| slot.index == 5)
            .unwrap()
            .1;
        assert_eq!(place.translation.y, BACK_TIER);
        // Before they can push each other apart.
        let offsets: Vec<Vec3> = (0..40)
            .map(|index| {
                let (x, y) = ((index % 10) as f32, (index / 10) as f32);
                Vec3::new(x * 0.1 - 0.45, y * 0.05 + 0.05, 0.0)
            })
            .collect();
        let items = spawn_above(&mut app, &place, &offsets);
        app.world_mut().resource_mut::<Time<Physics>>().pause();
        run(&mut app, 2);
        app.world_mut()
            .run_system_cached_with(clear_place, place)
            .unwrap();
        let positions: Vec<Vec3> = items
            .iter()
            .map(|&item| app.world().get::<Transform>(item).unwrap().translation)
            .collect();
        for (index, at) in positions.iter().enumerate() {
            assert!(at.xz().distance(place.translation.xz()) > 0.9, "{at}");
            for other in &positions[..index] {
                assert!(at.distance(*other) >= SPACING - 0.01, "{at} and {other}");
            }
        }
    }
}
