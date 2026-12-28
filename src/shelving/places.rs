//! Moves boxes between the places they can be: the slots and spots, and the
//! player's arms.

use avian3d::{dynamics::solver::islands::WakeBody, prelude::*};
use bevy::prelude::*;

use super::{
    motion::{InArms, Landing, Wobble},
    rules::ShelfCount,
};
use crate::{
    core::*,
    warehouse::{BOX_SIZE, clear_place},
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(dead_code)] // Loading uses them all.
pub enum BoxPlace {
    /// The player's arms.
    Arms,
    /// A [`StationSlot`], [`PalletSpot`] or [`BoxSpot`].
    At(Entity),
}

/// Puts a box straight into a place, out of the one it was in. There is no
/// animation, no message is sent and the game isn't won by it, so this suits
/// loading a saved game; [`Progress`] does count a box put on a shelf. Loose
/// items in the place are moved out of the way.
///
/// Does nothing but warn if another box is there already.
#[derive(Debug, Clone, Copy)]
#[allow(dead_code)] // For loading.
pub struct PutBox {
    pub packing_box: Entity,
    pub place: BoxPlace,
}

impl Command for PutBox {
    type Out = ();

    fn apply(self, world: &mut World) {
        move_box(world, self.packing_box, self.place);
        count_shelved(world);
    }
}

/// Takes a box into the player's arms.
pub struct LiftBox(pub Entity);

impl Command for LiftBox {
    type Out = ();

    fn apply(self, world: &mut World) {
        let start = world.get::<Transform>(self.0).copied();
        if move_box(world, self.0, BoxPlace::Arms)
            && let Some(start) = start
        {
            world.entity_mut(self.0).insert(InArms::from(start));
        }
    }
}

/// Sends the box from the player's arms to a place, which it takes at once.
pub struct SendBox {
    pub packing_box: Entity,
    pub place: Entity,
    /// Where it starts to slide in, relative to the place.
    pub approach: Vec3,
}

impl Command for SendBox {
    type Out = ();

    fn apply(self, world: &mut World) {
        let start = world.get::<Transform>(self.packing_box).copied();
        let from = world
            .get::<InArms>(self.packing_box)
            .and_then(|in_arms| in_arms.view);
        if !move_box(world, self.packing_box, BoxPlace::At(self.place)) {
            return;
        }
        let place = world.get::<Transform>(self.place).copied();
        let mut entity = world.entity_mut(self.packing_box);
        entity.insert((
            Landing {
                from,
                place: place.unwrap_or_default(),
                approach: self.approach,
                seconds: 0.0,
            },
            ColliderDisabled,
        ));
        if let Some(start) = start {
            entity.insert(start);
        }
    }
}

/// Ends the way of a box that was sent to a place. On a shelf, this is the
/// moment that counts: it can complete a department and win the game.
pub struct LandBox(pub Entity);

impl Command for LandBox {
    type Out = ();

    fn apply(self, world: &mut World) {
        let landing = world
            .get_entity_mut(self.0)
            .ok()
            .and_then(|mut entity| entity.take::<Landing>());
        let Some(landing) = landing else {
            return;
        };
        come_to_rest(world, self.0, landing.place);

        // Shelved boxes stay, so each box gets here only once.
        let shelved = world
            .query::<&BoxSpot>()
            .iter(world)
            .any(|spot| spot.packing_box == Some(self.0));
        let kind = world.get::<PackingBox>(self.0).and_then(|it| it.kind);
        let (true, Some(kind)) = (shelved, kind) else {
            return;
        };
        let count = count_shelved(world);
        world.write_message(BoxShelved {
            packing_box: self.0,
            kind,
        });
        let department = kind.department();
        if count.is_complete(department) {
            world.write_message(DepartmentCompleted { department });
            if count.is_won() {
                world
                    .resource_mut::<NextState<GameState>>()
                    .set(GameState::Won);
            }
        }
    }
}

/// Tells whether it did.
fn move_box(world: &mut World, packing_box: Entity, place: BoxPlace) -> bool {
    if world.get::<PackingBox>(packing_box).is_none() {
        warn!("{packing_box} is not a box");
        return false;
    }
    match occupant(world, place) {
        None => {
            warn!("{place:?} is no place for a box");
            return false;
        }
        Some(Some(other)) if other != packing_box => {
            warn!("{place:?} already has a box");
            return false;
        }
        _ => {}
    }

    seal(world, packing_box);
    leave_place(world, packing_box);
    set_occupant(world, place, packing_box);
    let mut entity = world.entity_mut(packing_box);
    entity.remove::<(InArms, Landing, Wobble)>();
    match place {
        BoxPlace::Arms => {
            let from = entity.get::<Transform>().copied().unwrap_or_default();
            // Nothing bumps into it, or is hidden behind it, in the arms.
            entity.insert((InArms::default(), ColliderDisabled));
            // What stood on the box or leaned on it falls now.
            run_with(world, wake_around, from);
        }
        BoxPlace::At(place) => {
            let at = world.get::<Transform>(place).copied().unwrap_or_default();
            come_to_rest(world, packing_box, at);
        }
    }
    true
}

/// Takes the items of a taped box out of physics for good. Even for a disabled
/// body, physics copies its rounded position back to the item every step, so
/// the items would drift out of their compartments while the box moves.
fn seal(world: &mut World, packing_box: Entity) {
    let items = match world.get::<PackingBox>(packing_box) {
        Some(packing_box) if packing_box.taped => packing_box.items.clone(),
        _ => return,
    };
    for item in items {
        if let Ok(mut item) = world.get_entity_mut(item) {
            item.remove::<(RigidBody, Collider)>();
        }
    }
}

/// The box stands in its place and is solid.
fn come_to_rest(world: &mut World, packing_box: Entity, at: Transform) {
    run_with(world, clear_place, at);
    world
        .entity_mut(packing_box)
        .insert((
            at,
            GlobalTransform::from(at),
            Position(at.translation),
            Rotation(at.rotation),
            Visibility::Inherited,
        ))
        .remove::<ColliderDisabled>();
}

/// Counts the boxes that stand on the shelves, without those still on their
/// way, and updates the progress.
fn count_shelved(world: &mut World) -> ShelfCount {
    let mut spots = world.query::<&BoxSpot>();
    let count = ShelfCount::new(spots.iter(world).filter_map(|spot| {
        let department = world.get::<Shelf>(spot.shelf)?.department;
        let shelved = spot.packing_box.is_some_and(|packing_box| {
            world
                .get_entity(packing_box)
                .is_ok_and(|it| it.contains::<PackingBox>() && !it.contains::<Landing>())
        });
        Some((department, shelved))
    }));
    let mut progress = world.resource_mut::<Progress>();
    for department in Department::ALL {
        let shelved = count.shelved(department);
        if progress.department(department).boxes_shelved != shelved {
            progress.department_mut(department).boxes_shelved = shelved;
        }
    }
    count
}

/// Runs a system that takes the transform of a place.
fn run_with<M: 'static>(
    world: &mut World,
    system: impl IntoSystem<In<Transform>, (), M> + 'static,
    place: Transform,
) {
    if let Err(error) = world.run_system_cached_with(system, place) {
        warn!("couldn't move what is around a box: {error}");
    }
}

fn wake_around(
    In(place): In<Transform>,
    mut commands: Commands,
    space: SpatialQuery,
    sleeping: Query<(), With<Sleeping>>,
) {
    let size = BOX_SIZE + 0.08;
    let touching = space.shape_intersections(
        &Collider::cuboid(size.x, size.y, size.z),
        place.transform_point(Vec3::Y * BOX_SIZE.y / 2.0),
        place.rotation,
        &SpatialQueryFilter::DEFAULT,
    );
    for entity in touching {
        if sleeping.contains(entity) {
            commands.queue_silenced(WakeBody(entity));
        }
    }
}

/// The box in a place, or `None` if there is no such place.
fn occupant(world: &World, place: BoxPlace) -> Option<Option<Entity>> {
    match place {
        BoxPlace::Arms => Some(world.resource::<CarriedBox>().0),
        BoxPlace::At(place) => {
            let place = world.get_entity(place).ok()?;
            (place.get::<StationSlot>().map(|slot| slot.packing_box))
                .or_else(|| place.get::<PalletSpot>().map(|spot| spot.packing_box))
                .or_else(|| place.get::<BoxSpot>().map(|spot| spot.packing_box))
        }
    }
}

fn set_occupant(world: &mut World, place: BoxPlace, packing_box: Entity) {
    let packing_box = Some(packing_box);
    match place {
        BoxPlace::Arms => world.resource_mut::<CarriedBox>().0 = packing_box,
        BoxPlace::At(place) => {
            if let Some(mut slot) = world.get_mut::<StationSlot>(place) {
                slot.packing_box = packing_box;
            } else if let Some(mut spot) = world.get_mut::<PalletSpot>(place) {
                spot.packing_box = packing_box;
            } else if let Some(mut spot) = world.get_mut::<BoxSpot>(place) {
                spot.packing_box = packing_box;
            }
        }
    }
}

/// Frees whatever place the box is in.
fn leave_place(world: &mut World, packing_box: Entity) {
    let packing_box = Some(packing_box);
    if world.resource::<CarriedBox>().0 == packing_box {
        world.resource_mut::<CarriedBox>().0 = None;
    }
    for mut slot in world.query::<&mut StationSlot>().iter_mut(world) {
        if slot.packing_box == packing_box {
            slot.packing_box = None;
        }
    }
    for mut spot in world.query::<&mut PalletSpot>().iter_mut(world) {
        if spot.packing_box == packing_box {
            spot.packing_box = None;
        }
    }
    for mut spot in world.query::<&mut BoxSpot>().iter_mut(world) {
        if spot.packing_box == packing_box {
            spot.packing_box = None;
        }
    }
}
