//! Finds what the player looks at, and outlines loose items.

use avian3d::prelude::*;
use bevy::{
    camera::visibility::NoFrustumCulling,
    ecs::system::SystemParam,
    light::{NotShadowCaster, NotShadowReceiver},
    prelude::*,
    render::render_resource::Face,
};

use crate::core::*;

/// How far the player can reach, in metres from the eyes.
const REACH: f32 = 4.0;
/// An item this close to the line of sight counts as looked at, if nothing is
/// hit exactly.
const AIM_ASSIST: f32 = 0.07;

pub struct TargetingPlugin;

impl Plugin for TargetingPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, spawn_outline)
            .add_systems(
                Update,
                update_look_target
                    .in_set(UpdateLookTarget)
                    .run_if(in_state(GameState::Playing)),
            )
            .add_systems(OnExit(GameState::Playing), clear_look_target)
            .add_systems(
                PostUpdate,
                outline_item
                    .before(TransformSystems::Propagate)
                    .before(bevy::camera::visibility::VisibilitySystems::VisibilityPropagate),
            );
    }
}

fn update_look_target(
    camera: Single<(Entity, &GlobalTransform), With<PlayerCamera>>,
    targets: Targets,
    mut look_target: ResMut<LookTarget>,
) {
    let (camera, eye) = *camera;
    look_target.set_if_neq(targets.find(camera, eye));
}

fn clear_look_target(mut look_target: ResMut<LookTarget>) {
    look_target.set_if_neq(LookTarget::Nothing);
}

#[derive(SystemParam)]
struct Targets<'w, 's> {
    spatial: SpatialQuery<'w, 's>,
    parents: Query<'w, 's, &'static ChildOf>,
    items: Query<'w, 's, (Has<Carried>, Option<&'static Packed>), With<Item>>,
    boxes: Query<'w, 's, (), With<PackingBox>>,
    station_slots: Query<'w, 's, &'static StationSlot>,
    pallet_spots: Query<'w, 's, &'static PalletSpot>,
    box_spots: Query<'w, 's, &'static BoxSpot>,
    sensors: Query<'w, 's, (), With<Sensor>>,
    station: Res<'w, PackingStation>,
    carried_box: Res<'w, CarriedBox>,
}

impl Targets<'_, '_> {
    fn find(&self, camera: Entity, eye: &GlobalTransform) -> LookTarget {
        let (origin, direction) = (eye.translation(), eye.forward());
        let carrying_box = self.carried_box.0.is_some();

        // The player's own collider and what is in their arms are not in view.
        let player = self.parents.root_ancestor(camera);
        let around_eye: Vec<Entity> = self
            .spatial
            .point_intersections(origin, &SpatialQueryFilter::DEFAULT)
            .into_iter()
            .filter(|&entity| !self.items.contains(entity))
            .collect();
        let ignored = |collider: Entity| {
            around_eye.contains(&collider)
                || self.lineage(collider).any(|entity| {
                    entity == player
                        || Some(entity) == self.carried_box.0
                        || self.items.get(entity).is_ok_and(|(carried, _)| carried)
                })
        };
        let cast = |max_distance: f32, predicate: &dyn Fn(Entity) -> bool| {
            self.spatial.cast_ray_predicate(
                origin,
                direction,
                max_distance,
                true,
                &SpatialQueryFilter::DEFAULT,
                predicate,
            )
        };

        let solid = cast(REACH, &|collider| {
            !self.sensors.contains(collider)
                && !(carrying_box && self.is_loose_item(collider))
                && !ignored(collider)
        });
        let target = solid.map_or(LookTarget::Nothing, |hit| self.classify(hit.entity));
        // An item that ended up in an empty place can still be picked up.
        if matches!(target, LookTarget::Item(_)) {
            return target;
        }

        let distance = solid.map_or(REACH, |hit| hit.distance);
        let place = cast(distance, &|collider| {
            self.sensors.contains(collider)
                && self.classify(collider) != LookTarget::Nothing
                && !ignored(collider)
        });
        if let Some(hit) = place {
            return self.classify(hit.entity);
        }
        if target != LookTarget::Nothing || carrying_box {
            return target;
        }

        self.spatial
            .cast_shape_predicate(
                &Collider::sphere(AIM_ASSIST),
                origin,
                Quat::IDENTITY,
                direction,
                &ShapeCastConfig::from_max_distance(distance),
                &SpatialQueryFilter::DEFAULT,
                &|collider| self.is_loose_item(collider),
            )
            .map_or(LookTarget::Nothing, |hit| self.classify(hit.entity))
    }

    /// The entity and its ancestors, nearest first.
    fn lineage(&self, entity: Entity) -> impl Iterator<Item = Entity> {
        std::iter::once(entity).chain(self.parents.iter_ancestors(entity))
    }

    fn is_loose_item(&self, collider: Entity) -> bool {
        matches!(self.classify(collider), LookTarget::Item(_))
    }

    fn classify(&self, collider: Entity) -> LookTarget {
        let place = |occupant: Option<Entity>, empty: LookTarget| match occupant {
            // Nothing is left to see here when the box is in the player's arms.
            Some(packing_box) if Some(packing_box) != self.carried_box.0 => {
                LookTarget::Box(packing_box)
            }
            _ => empty,
        };
        for entity in self.lineage(collider) {
            if let Ok((carried, packed)) = self.items.get(entity) {
                return match packed {
                    Some(packed) => LookTarget::Box(packed.packing_box),
                    None if carried => LookTarget::Nothing,
                    None => LookTarget::Item(entity),
                };
            }
            if self.boxes.contains(entity) {
                return LookTarget::Box(entity);
            }
            if let Ok(slot) = self.station_slots.get(entity) {
                if slot.index >= self.station.open_slots {
                    return LookTarget::Nothing;
                }
                return place(slot.packing_box, LookTarget::StationSlot(entity));
            }
            if let Ok(spot) = self.pallet_spots.get(entity) {
                return place(spot.packing_box, LookTarget::PalletSpot(entity));
            }
            if let Ok(spot) = self.box_spots.get(entity) {
                return place(spot.packing_box, LookTarget::BoxSpot(entity));
            }
        }
        LookTarget::Nothing
    }
}

/// A slightly larger copy of the item, of which only the inside is drawn, so
/// it shows as a rim around it. One is enough: it moves to the item in view.
#[derive(Component)]
struct ItemOutline;

fn spawn_outline(mut commands: Commands, mut materials: ResMut<Assets<StandardMaterial>>) {
    commands.spawn((
        Name::new("Item Outline"),
        ItemOutline,
        Mesh3d::default(),
        // The glow, unlike the base colour, isn't tinted by vertex colours.
        MeshMaterial3d(materials.add(StandardMaterial {
            base_color: Color::BLACK,
            emissive: LinearRgba::rgb(1.6, 1.3, 0.55),
            reflectance: 0.0,
            cull_mode: Some(Face::Front),
            ..default()
        })),
        Transform::default(),
        Visibility::Hidden,
        NotShadowCaster,
        NotShadowReceiver,
        NoFrustumCulling,
    ));
}

fn outline_item(
    look_target: Res<LookTarget>,
    camera: Single<&GlobalTransform, With<PlayerCamera>>,
    items: Query<(&Item, &GlobalTransform, &Mesh3d), Without<ItemOutline>>,
    outline: Single<(&mut Mesh3d, &mut Transform, &mut Visibility), With<ItemOutline>>,
) {
    let (mut mesh, mut transform, mut visibility) = outline.into_inner();
    let LookTarget::Item(entity) = *look_target else {
        visibility.set_if_neq(Visibility::Hidden);
        return;
    };
    let Ok((item, item_transform, item_mesh)) = items.get(entity) else {
        visibility.set_if_neq(Visibility::Hidden);
        return;
    };

    let item_transform = item_transform.compute_transform();
    let distance = camera.translation().distance(item_transform.translation);
    // About equally thick on screen at any distance.
    let rim = (0.004 * distance).clamp(0.004, 0.014);
    mesh.set_if_neq(item_mesh.clone());
    *transform = item_transform.with_scale(Vec3::ONE + 2.0 * rim / item.kind.def().size);
    visibility.set_if_neq(Visibility::Inherited);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::carry::test_support::*;

    fn look(app: &mut App) -> LookTarget {
        app.update();
        app.update();
        *app.world().resource::<LookTarget>()
    }

    /// Straight ahead of the camera of [`test_app`], at eye height.
    fn ahead(distance: f32) -> Transform {
        Transform::from_xyz(0.0, EYE_HEIGHT, -distance)
    }

    fn place(distance: f32) -> impl Bundle {
        (Collider::cuboid(1.1, 0.4, 0.4), Sensor, ahead(distance))
    }

    #[test]
    fn finds_an_item_within_reach_only() {
        let mut app = test_app();
        assert_eq!(look(&mut app), LookTarget::Nothing);

        let item = spawn_still_item(&mut app, 0, ahead(5.0));
        assert_eq!(look(&mut app), LookTarget::Nothing);
        app.world_mut().despawn(item);
        let item = spawn_still_item(&mut app, 0, ahead(3.0));
        assert_eq!(look(&mut app), LookTarget::Item(item));
    }

    #[test]
    fn helps_to_aim_at_an_item_just_beside_the_line_of_sight() {
        let mut app = test_app();
        // The apple is 0.13 m wide.
        let mut transform = ahead(2.0);
        transform.translation.x = 0.12;
        let item = spawn_still_item(&mut app, 0, transform);
        assert_eq!(look(&mut app), LookTarget::Item(item));

        app.world_mut().despawn(item);
        transform.translation.x = 0.2;
        spawn_still_item(&mut app, 0, transform);
        assert_eq!(look(&mut app), LookTarget::Nothing);
    }

    #[test]
    fn walls_block_the_view() {
        let mut app = test_app();
        spawn_still_item(&mut app, 0, ahead(3.0));
        app.world_mut().spawn((
            RigidBody::Static,
            Collider::cuboid(2.0, 2.0, 0.1),
            ahead(2.0),
        ));
        assert_eq!(look(&mut app), LookTarget::Nothing);
    }

    #[test]
    fn looks_past_the_players_own_collider() {
        let mut app = test_app();
        let mut cameras = app
            .world_mut()
            .query_filtered::<Entity, With<PlayerCamera>>();
        let camera = cameras.single(app.world()).unwrap();
        app.world_mut()
            .spawn((
                RigidBody::Kinematic,
                Collider::capsule(0.3, 1.2),
                Transform::default(),
                Visibility::default(),
            ))
            .add_child(camera);
        let item = spawn_still_item(&mut app, 0, ahead(2.0));
        assert_eq!(look(&mut app), LookTarget::Item(item));
    }

    #[test]
    fn finds_places_and_the_boxes_in_them() {
        let mut app = test_app();
        let slot = |index, packing_box| StationSlot { index, packing_box };
        let entity = app.world_mut().spawn((slot(0, None), place(2.0))).id();
        assert_eq!(look(&mut app), LookTarget::StationSlot(entity));

        let packing_box = app.world_mut().spawn(PackingBox::default()).id();
        app.world_mut()
            .entity_mut(entity)
            .insert(slot(0, Some(packing_box)));
        assert_eq!(look(&mut app), LookTarget::Box(packing_box));

        // Not bought yet.
        app.world_mut().entity_mut(entity).insert(slot(3, None));
        assert_eq!(look(&mut app), LookTarget::Nothing);
        app.world_mut().despawn(entity);

        let spot = PalletSpot {
            index: 0,
            packing_box: None,
        };
        let entity = app.world_mut().spawn((spot, place(2.0))).id();
        assert_eq!(look(&mut app), LookTarget::PalletSpot(entity));
        app.world_mut().despawn(entity);

        let spot = BoxSpot {
            shelf: Entity::PLACEHOLDER,
            level: 0,
            packing_box: None,
        };
        let entity = app.world_mut().spawn((spot, place(2.0))).id();
        assert_eq!(look(&mut app), LookTarget::BoxSpot(entity));
    }

    #[test]
    fn a_loose_item_in_an_empty_place_can_be_reached_until_a_box_is_carried() {
        let mut app = test_app();
        let spot = PalletSpot {
            index: 0,
            packing_box: None,
        };
        let spot = app.world_mut().spawn((spot, place(2.0))).id();
        let item = spawn_still_item(&mut app, 0, ahead(2.0));
        assert_eq!(look(&mut app), LookTarget::Item(item));

        let carried = app
            .world_mut()
            .spawn((
                PackingBox::default(),
                Collider::cuboid(1.1, 0.4, 0.2),
                ahead(0.6),
            ))
            .id();
        app.world_mut().resource_mut::<CarriedBox>().0 = Some(carried);
        assert_eq!(look(&mut app), LookTarget::PalletSpot(spot));
    }
}
