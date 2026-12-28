//! The room, its shelves, the packing station and the shop counter.
//!
//! Every slot and spot is a root entity whose [`Transform`] is where a box
//! goes: the middle of the box's underside, with its front towards +Z.

mod layout;
mod lettering;
mod packing_box;
mod props;
mod room;
mod shelves;
mod shop_counter;
mod station;

use bevy::prelude::*;

use crate::core::{GameState, OpenFloor, PackingStation};

// For the packing and shelving areas.
#[allow(unused_imports)]
pub use layout::BOX_SIZE;
#[allow(unused_imports)]
pub use packing_box::{
    COMPARTMENT_SIZE, PackingBoxAssets, compartment_position, spawn_packing_box,
};

pub struct WarehousePlugin;

impl Plugin for WarehousePlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<props::PropMaterials>()
            .init_resource::<PackingBoxAssets>()
            .insert_resource(OpenFloor {
                areas: layout::open_areas(),
            })
            .add_systems(
                Startup,
                (
                    room::spawn_room,
                    station::spawn_station,
                    station::spawn_pallet,
                    shop_counter::spawn_shop_counter,
                    shelves::spawn_shelves,
                ),
            )
            .add_systems(
                Update,
                (
                    station::resize_station.run_if(resource_changed::<PackingStation>),
                    station::slide_out.run_if(in_state(GameState::Playing)),
                ),
            );
    }
}

#[cfg(test)]
mod tests {
    use std::{collections::HashSet, time::Duration};

    use avian3d::prelude::*;
    use bevy::{ecs::system::RunSystemOnce, time::TimeUpdateStrategy};

    use super::{
        layout::*,
        station::{SectionModel, SlidingOut, StationSection},
        *,
    };
    use crate::core::{
        BoxSpot, CorePlugin, Department, MAX_OPEN_SLOTS, PalletSpot, PlayerCamera,
        STARTING_OPEN_SLOTS, Shelf, ShopCounter, StationSlot,
    };

    const EYE_HEIGHT: f32 = 1.6;
    const REACH: f32 = 4.0;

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
        .add_plugins((PhysicsPlugins::default(), CorePlugin, WarehousePlugin));
        app.finish();
        app.cleanup();
        app.update();
        app
    }

    fn set_open_slots(app: &mut App, open_slots: u8) {
        app.world_mut().resource_mut::<PackingStation>().open_slots = open_slots;
        app.update();
    }

    /// Where boxes go: the station's slots, the pallet's and the shelves'.
    fn places(app: &mut App) -> Vec<(Entity, Transform)> {
        type IsPlace = Or<(With<StationSlot>, With<PalletSpot>, With<BoxSpot>)>;
        let mut places = app
            .world_mut()
            .query_filtered::<(Entity, &Transform), IsPlace>();
        places
            .iter(app.world())
            .map(|(entity, at)| (entity, *at))
            .collect()
    }

    /// Whether a player standing somewhere in front of `at` can look at the
    /// box, or the empty place, that is there.
    fn can_reach(
        space: &SpatialQuery,
        at: &Transform,
        target: Entity,
        filter: &SpatialQueryFilter,
    ) -> bool {
        let player = Collider::capsule(0.3, 1.0);
        // Just below the upper edge of its front.
        let aim = at.transform_point(Vec3::new(0.0, BOX_SIZE.y - 0.01, BOX_SIZE.z / 2.0));
        (5..30).any(|step| {
            let feet = at.transform_point(Vec3::Z * step as f32 * 0.1).with_y(0.0);
            let body = feet + Vec3::Y * 0.85;
            let eye = feet + Vec3::Y * EYE_HEIGHT;
            let direction = Dir3::new(aim - eye).unwrap();
            space
                .shape_intersections(&player, body, Quat::IDENTITY, filter)
                .is_empty()
                && space
                    .cast_ray(eye, direction, REACH, true, filter)
                    .is_some_and(|hit| hit.entity == target)
        })
    }

    #[test]
    fn everything_is_there() {
        let mut app = warehouse();
        let world = app.world_mut();

        let slots: HashSet<u8> = world
            .query::<&StationSlot>()
            .iter(world)
            .map(|slot| slot.index)
            .collect();
        assert_eq!(slots, (0..8).collect());
        assert_eq!(world.query::<&StationSlot>().iter(world).count(), 8);
        let spots: HashSet<u8> = world
            .query::<&PalletSpot>()
            .iter(world)
            .map(|spot| spot.index)
            .collect();
        assert_eq!(spots, (0..6).collect());
        assert_eq!(world.query::<&PalletSpot>().iter(world).count(), 6);
        assert_eq!(world.query::<&ShopCounter>().iter(world).count(), 1);
        assert_eq!(world.query::<&Shelf>().iter(world).count(), 16);
        assert_eq!(world.query::<&BoxSpot>().iter(world).count(), 96);

        let mut shelves = world.query::<&Shelf>();
        for department in Department::ALL {
            let places: HashSet<(u8, u8)> = world
                .query::<&BoxSpot>()
                .iter(world)
                .map(|spot| (shelves.get(world, spot.shelf).unwrap(), spot.level))
                .filter(|(shelf, _)| shelf.department == department)
                .map(|(shelf, level)| (shelf.index, level))
                .collect();
            assert_eq!(places.len(), 12, "{}", department.name());
        }
    }

    #[test]
    fn the_table_has_a_section_below_each_open_slot() {
        let mut app = warehouse();
        let sections = |app: &mut App| {
            let mut query = app.world_mut().query::<(&StationSection, &Transform)>();
            let mut sections: Vec<u8> = query
                .iter(app.world())
                .map(|(section, at)| {
                    let slot = station_slot(section.index).translation;
                    assert_eq!(at.translation, slot.with_y(0.0));
                    section.index
                })
                .collect();
            sections.sort();
            sections
        };

        assert_eq!(
            sections(&mut app),
            (0..STARTING_OPEN_SLOTS).collect::<Vec<_>>()
        );
        for open_slots in [4, 8, 3, 7, 5, 6, 8] {
            set_open_slots(&mut app, open_slots);
            assert_eq!(sections(&mut app), (0..open_slots).collect::<Vec<_>>());
        }
    }

    fn enter(app: &mut App, state: GameState) {
        app.world_mut()
            .resource_mut::<NextState<GameState>>()
            .set(state);
        app.update();
    }

    /// The offset of each new section's model and whether it can be seen.
    fn sliding(app: &mut App) -> Vec<(Vec3, bool)> {
        let mut models = app
            .world_mut()
            .query_filtered::<(&Transform, &Visibility), (With<SectionModel>, With<SlidingOut>)>();
        models
            .iter(app.world())
            .map(|(at, visibility)| (at.translation, *visibility != Visibility::Hidden))
            .collect()
    }

    #[test]
    fn bought_sections_slide_out_once_the_player_looks() {
        let mut app = warehouse();
        app.insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(
            50,
        )));
        // As when a save is loaded: nothing moves.
        set_open_slots(&mut app, 4);
        assert!(sliding(&mut app).is_empty());

        let from = Transform::from_xyz(0.0, 1.6, 5.0);
        let away = GlobalTransform::from(from.looking_to(Vec3::Z, Vec3::Y));
        let camera = app.world_mut().spawn((PlayerCamera, away)).id();
        enter(&mut app, GameState::Shopping);
        set_open_slots(&mut app, 6);
        enter(&mut app, GameState::Playing);
        app.update();
        assert_eq!(sliding(&mut app), [(Vec3::ZERO, false); 2]);

        let towards = GlobalTransform::from(from.looking_at(Vec3::Y, Vec3::Y));
        app.world_mut().entity_mut(camera).insert(towards);
        app.update();
        let seen = |app: &mut App| sliding(app).iter().filter(|(_, seen)| *seen).count();
        assert_eq!((sliding(&mut app).len(), seen(&mut app)), (2, 1));
        let mut updates = 0;
        while !sliding(&mut app).is_empty() {
            assert!(sliding(&mut app).iter().all(|(offset, _)| offset.y <= 0.0));
            app.update();
            updates += 1;
            assert!(updates < 100, "the sections don't come to rest");
        }
        let mut models = app
            .world_mut()
            .query_filtered::<(&Transform, Option<&Visibility>), With<SectionModel>>();
        assert_eq!(models.iter(app.world()).count(), 6);
        for (at, visibility) in models.iter(app.world()) {
            assert!(at.translation.length() < 1e-5);
            assert_ne!(visibility, Some(&Visibility::Hidden));
        }
    }

    /// Fills every place with a box, then looks at each from the floor.
    #[test]
    fn boxes_fit_everywhere_and_can_be_seen_and_reached() {
        let mut app = warehouse();
        set_open_slots(&mut app, MAX_OPEN_SLOTS);
        let places = places(&mut app);
        assert_eq!(places.len(), 8 + 6 + 96);
        // Empty places are only there to be looked at.
        let solid = SpatialQueryFilter::from_excluded_entities(places.iter().map(|place| place.0));

        let (checked, filter) = (places.clone(), solid.clone());
        app.world_mut()
            .run_system_once(move |space: SpatialQuery| {
                // Taller than the box, for its lid and to lift it a little.
                let size = BOX_SIZE + Vec3::Y * 0.05;
                let shape = Collider::cuboid(size.x, size.y, size.z);
                for (place, at) in &checked {
                    let center = at.translation + Vec3::Y * (size.y / 2.0 + 0.005);
                    let hits = space.shape_intersections(&shape, center, at.rotation, &filter);
                    assert!(hits.is_empty(), "no room for a box at {}", at.translation);
                    // It doesn't float either.
                    let below = space.cast_ray(center, Dir3::NEG_Y, 1.0, true, &filter);
                    let distance = below.expect("nothing below the box").distance;
                    assert!((distance - size.y / 2.0 - 0.005).abs() < 0.001);

                    assert!(
                        can_reach(&space, at, *place, &SpatialQueryFilter::default()),
                        "the empty place at {} is out of reach",
                        at.translation
                    );
                }
            })
            .unwrap();

        let boxes: Vec<(Entity, Transform)> = app
            .world_mut()
            .run_system_once(
                move |mut commands: Commands, assets: Res<PackingBoxAssets>| {
                    let mut spawn =
                        |at: Transform| (spawn_packing_box(&mut commands, &assets, at), at);
                    places
                        .iter()
                        .map(|place| spawn(place.1))
                        .collect::<Vec<_>>()
                },
            )
            .unwrap();
        app.update();

        app.world_mut()
            .run_system_once(move |space: SpatialQuery| {
                for (packing_box, at) in &boxes {
                    assert!(
                        can_reach(&space, at, *packing_box, &solid),
                        "the box at {} is out of reach",
                        at.translation
                    );
                }
            })
            .unwrap();
    }

    #[test]
    fn there_is_space_to_walk_between_everything() {
        let rects = destinations();
        for (i, a) in rects.iter().enumerate() {
            for b in &rects[..i] {
                let gap = (a.center() - b.center()).abs() - a.half_size() - b.half_size();
                assert!(gap.max(Vec2::ZERO).length() >= 3.0, "{a:?} and {b:?}");
            }
        }
    }

    #[test]
    fn items_on_the_open_floor_touch_nothing() {
        let mut app = warehouse();
        set_open_slots(&mut app, MAX_OPEN_SLOTS);
        let areas = app.world().resource::<OpenFloor>().areas.clone();

        let total: f32 = areas.iter().map(|area| area.size().element_product()).sum();
        assert!(total > 800.0, "only {total} square metres are open");
        for (i, a) in areas.iter().enumerate() {
            for b in &areas[..i] {
                assert!(a.intersect(*b).is_empty(), "{a:?} overlaps {b:?}");
            }
        }

        app.world_mut()
            .run_system_once(move |space: SpatialQuery| {
                // Each area as one block, with half an item around it.
                for area in &areas {
                    let size = area.size() + 0.3;
                    let shape = Collider::cuboid(size.x, 1.0, size.y);
                    let center = area.center();
                    let hits = space.shape_intersections(
                        &shape,
                        Vec3::new(center.x, 0.51, center.y),
                        Quat::IDENTITY,
                        &SpatialQueryFilter::default(),
                    );
                    assert!(hits.is_empty(), "something stands in {area:?}");
                }
            })
            .unwrap();
    }
}
