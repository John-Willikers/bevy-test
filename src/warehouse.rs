//! The room, its shelves, the packing station and the shop counter.
//!
//! Every slot and spot is a root entity whose [`Transform`] is where a box
//! goes: the middle of the box's underside, with its front towards +Z.

mod clear_place;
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

pub use clear_place::{ClearPlace, clear_place};
#[cfg(test)]
pub use layout::station_slot;
pub use layout::{BOX_SIZE, PALLET_SPOTS, ROOM, SHELF_LEVELS, SHELVES_PER_AREA};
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
    use bevy::{camera::CameraProjection, ecs::system::RunSystemOnce, time::TimeUpdateStrategy};

    use super::{
        layout::*,
        station::{SectionModel, SlidingOut, StationSection},
        *,
    };
    use crate::core::{
        ArrivingSection, BoxSpot, CorePlugin, Department, MAX_OPEN_SLOTS, PalletSpot, PlayerCamera,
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

    /// Puts the camera at `eye`, looking `degrees` to the left of a slot.
    fn look_beside(app: &mut App, eye: Vec3, slot: u8, degrees: f32) {
        let target = station_slot(slot).translation.with_y(eye.y);
        let mut at = Transform::from_translation(eye).looking_at(target, Vec3::Y);
        at.rotate_y(degrees.to_radians());
        let at = GlobalTransform::from(at);
        let lens = PerspectiveProjection {
            fov: 65_f32.to_radians(),
            aspect_ratio: 16.0 / 9.0,
            ..default()
        };
        let frustum = lens.compute_frustum(&at);
        let mut cameras = app
            .world_mut()
            .query_filtered::<Entity, With<PlayerCamera>>();
        let camera = cameras.iter(app.world()).next();
        let camera = camera.unwrap_or_else(|| app.world_mut().spawn(PlayerCamera).id());
        app.world_mut().entity_mut(camera).insert((at, frustum));
    }

    /// The player looks away from the station, far from it, and has just
    /// bought sections until there are `open_slots`.
    fn bought(open_slots: u8) -> App {
        let mut app = warehouse();
        app.insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(
            50,
        )));
        look_beside(&mut app, Vec3::new(0.0, 1.6, 8.0), 0, 180.0);
        enter(&mut app, GameState::Shopping);
        set_open_slots(&mut app, open_slots);
        enter(&mut app, GameState::Playing);
        app.update();
        app
    }

    fn arriving(app: &mut App) -> Vec<u8> {
        let mut sections = app.world_mut().query::<&ArrivingSection>();
        let mut indices: Vec<u8> = sections.iter(app.world()).map(|s| s.index).collect();
        indices.sort();
        indices
    }

    /// How many of the new sections are on their way and can be seen.
    fn seen(app: &mut App) -> usize {
        sliding(app).iter().filter(|(_, seen)| *seen).count()
    }

    fn finish_sliding(app: &mut App) {
        let mut updates = 0;
        while !sliding(app).is_empty() {
            assert!(sliding(app).iter().all(|(offset, _)| offset.y <= 0.0));
            app.update();
            updates += 1;
            assert!(updates < 100, "the sections don't come to rest");
        }
    }

    #[test]
    fn bought_sections_wait_and_then_come_to_rest() {
        let mut app = bought(5);
        assert_eq!(sliding(&mut app), [(Vec3::ZERO, false); 2]);
        assert_eq!(arriving(&mut app), [3, 4]);

        look_beside(&mut app, Vec3::new(0.0, 1.6, 8.0), 3, 0.0);
        app.update();
        assert_eq!(seen(&mut app), 1);
        assert_eq!(arriving(&mut app), [3, 4]);
        // The first comes to rest before the second.
        while arriving(&mut app).len() == 2 {
            app.update();
        }
        assert_eq!(arriving(&mut app), [4]);
        finish_sliding(&mut app);
        assert!(arriving(&mut app).is_empty());

        let mut models = app
            .world_mut()
            .query_filtered::<(&Transform, Option<&Visibility>), With<SectionModel>>();
        assert_eq!(models.iter(app.world()).count(), 5);
        for (at, visibility) in models.iter(app.world()) {
            assert!(at.translation.length() < 1e-5);
            assert_ne!(visibility, Some(&Visibility::Hidden));
        }
    }

    #[test]
    fn sections_from_a_save_are_in_place() {
        let mut app = warehouse();
        for state in [GameState::Menu, GameState::Playing] {
            enter(&mut app, state);
            for open_slots in [8, 3] {
                set_open_slots(&mut app, open_slots);
                assert!(sliding(&mut app).is_empty());
                assert!(arriving(&mut app).is_empty());
            }
        }
    }

    #[test]
    fn a_removed_section_no_longer_arrives() {
        let mut app = bought(5);
        set_open_slots(&mut app, 4);
        assert_eq!(arriving(&mut app), [3]);
    }

    #[test]
    fn a_section_near_the_screen_edge_starts() {
        // The screen reaches about 49 degrees to the side.
        let eye = Vec3::new(2.0, 1.6, 6.0);
        for (degrees, starts) in [(47.0, 1), (-47.0, 1), (75.0, 0), (-75.0, 0)] {
            let mut app = bought(4);
            look_beside(&mut app, eye, 3, degrees);
            app.update();
            assert_eq!(seen(&mut app), starts, "at {degrees} degrees");
        }
    }

    #[test]
    fn a_section_near_the_player_starts_unseen() {
        let slot = station_slot(3).translation.with_y(1.6);
        for (distance, starts) in [(2.9, 1), (3.1, 0)] {
            let mut app = bought(4);
            look_beside(&mut app, slot + Vec3::Z * distance, 3, 180.0);
            app.update();
            assert_eq!(seen(&mut app), starts, "at {distance} metres");
        }
    }

    #[test]
    fn seeing_only_the_higher_section_starts_both_for_good() {
        let mut app = bought(5);
        // From the north, with slot 4 near the left edge and slot 3 beyond it.
        let eye = Vec3::new(station_slot(4).translation.x, 1.6, -6.0);
        look_beside(&mut app, eye, 4, -40.0);
        app.update();
        assert_eq!(seen(&mut app), 1);

        look_beside(&mut app, eye, 4, 180.0);
        finish_sliding(&mut app);
        assert!(arriving(&mut app).is_empty());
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
    fn no_item_fits_where_it_is_out_of_reach() {
        let mut app = warehouse();
        app.world_mut()
            .run_system_once(|space: SpatialQuery| {
                let filled = |at: Vec3| {
                    !space
                        .point_intersections(at, &SpatialQueryFilter::default())
                        .is_empty()
                };
                for x in [-0.8, -0.3, 0.3, 0.8] {
                    assert!(filled(Vec3::new(PALLET.x + x, 0.05, PALLET.y)));
                }
                for department in Department::ALL {
                    let area = department_area(department);
                    for x in [-0.9, -0.6, 0.01, 0.6, 0.9] {
                        let behind = Vec3::new(x, 0.1, SHELF_FROM_WALL / 2.0);
                        assert!(filled(area.transform_point(behind)), "behind {x}");
                    }
                    let between = shelf_in_area(0).translation.with_x(0.01) + Vec3::Y * 0.1;
                    assert!(filled(area.transform_point(between)), "between");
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
