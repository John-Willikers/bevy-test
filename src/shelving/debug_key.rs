//! F6 brings a full, taped box, to test shelving without packing. Only in
//! debug builds.
//!
//! - F6 puts the next box in the player's arms: one that isn't shelved yet,
//!   for the closest shelves that miss one. So F6 and a right click, over and
//!   over, fill the shelves.
//! - Shift and F6 shelves all boxes but that one, so shelving it wins.
//!
//! There is one box of each kind, with 12 items: it uses the box and the items
//! that are there, wherever they are, and only makes what is missing.

use bevy::prelude::*;

use super::places::{BoxPlace, PutBox};
use crate::{
    core::*,
    models::{ItemAssets, spawn_item},
    packing::{MAX_BOXES, packed_place},
    warehouse::{PackingBoxAssets, spawn_packing_box},
};

pub fn plugin(app: &mut App) {
    app.add_systems(
        Update,
        bring_box
            .after(UpdateLookTarget)
            .run_if(in_state(GameState::Playing).and_then(f6_is_pressed)),
    );
}

fn f6_is_pressed(keys: Res<ButtonInput<KeyCode>>) -> bool {
    keys.just_pressed(KeyCode::F6)
}

fn bring_box(world: &mut World) {
    let all = world
        .resource::<ButtonInput<KeyCode>>()
        .any_pressed([KeyCode::ShiftLeft, KeyCode::ShiftRight]);

    let missing = kinds_to_shelve(world);
    let carried = world.resource::<CarriedBox>().0;
    let carried_kind = carried
        .and_then(|carried| world.get::<PackingBox>(carried))
        .and_then(|carried| carried.kind);
    let Some(next) = carried_kind.or(missing.first().copied()) else {
        info!("All boxes are shelved");
        return;
    };
    if carried.is_none() {
        put_full_box(world, next, BoxPlace::Arms);
    }
    if all {
        for kind in missing.into_iter().filter(|&kind| kind != next) {
            if let Some(spot) = empty_spot(world, kind.department()) {
                put_full_box(world, kind, BoxPlace::At(spot));
            }
        }
    }
}

/// The kinds whose box isn't on a shelf, those of the closest shelves first.
fn kinds_to_shelve(world: &mut World) -> Vec<ItemKind> {
    let shelved: Vec<ItemKind> = world
        .query::<&BoxSpot>()
        .iter(world)
        .filter_map(|spot| world.get::<PackingBox>(spot.packing_box?)?.kind)
        .collect();
    let eye = world
        .query_filtered::<&GlobalTransform, With<PlayerCamera>>()
        .iter(world)
        .next()
        .map_or(Vec3::ZERO, GlobalTransform::translation);
    let mut distances = [f32::MAX; Department::COUNT];
    for (shelf, at) in world.query::<(&Shelf, &GlobalTransform)>().iter(world) {
        let distance = &mut distances[shelf.department.index()];
        *distance = distance.min(at.translation().distance(eye));
    }
    let mut kinds: Vec<ItemKind> = ItemKind::all()
        .filter(|kind| !shelved.contains(kind))
        .collect();
    kinds.sort_by(|a, b| {
        let distance = |kind: &ItemKind| distances[kind.department().index()];
        distance(a).total_cmp(&distance(b))
    });
    kinds
}

fn empty_spot(world: &mut World, department: Department) -> Option<Entity> {
    world
        .query::<(Entity, &BoxSpot)>()
        .iter(world)
        .find(|(_, spot)| {
            spot.packing_box.is_none()
                && world
                    .get::<Shelf>(spot.shelf)
                    .is_some_and(|shelf| shelf.department == department)
        })
        .map(|(entity, _)| entity)
}

fn put_full_box(world: &mut World, kind: ItemKind, place: BoxPlace) {
    let boxes: Vec<(Entity, Option<ItemKind>)> = world
        .query::<(Entity, &PackingBox)>()
        .iter(world)
        .map(|(entity, packing_box)| (entity, packing_box.kind))
        .collect();
    let box_of = |kind| boxes.iter().find(|(_, claim)| *claim == kind);
    let packing_box = box_of(Some(kind))
        // Never more than one box for each kind, so an empty one has to do.
        .or_else(|| box_of(None).filter(|_| boxes.len() >= MAX_BOXES))
        .map(|(entity, _)| *entity)
        .unwrap_or_else(|| {
            world.resource_scope(|world, assets: Mut<PackingBoxAssets>| {
                let mut commands = world.commands();
                spawn_packing_box(&mut commands, &assets, Transform::default())
            })
        });
    world.flush();
    fill(world, packing_box, kind);
    PutBox { packing_box, place }.apply(world);
}

/// Adds what is missing in the box, and tapes it.
fn fill(world: &mut World, packing_box: Entity, kind: ItemKind) {
    let loose: Vec<Entity> = world
        .query_filtered::<(Entity, &Item), Without<Packed>>()
        .iter(world)
        .filter(|(_, item)| item.kind == kind)
        .map(|(entity, _)| entity)
        .collect();
    let mut loose = loose.into_iter();
    let packed = world
        .get::<PackingBox>(packing_box)
        .map_or(0, |packing_box| packing_box.items.len());

    let added: Vec<Entity> = (packed..BOX_CAPACITY)
        .map(|index| {
            let item = loose.next().unwrap_or_else(|| {
                world.resource_scope(|world, assets: Mut<ItemAssets>| {
                    spawn_item(&mut world.commands(), &assets, kind, Transform::default())
                })
            });
            world.flush();
            world.resource_mut::<Basket>().remove(item);
            world
                .entity_mut(item)
                .remove::<Carried>()
                // First, so that the item isn't a body when it gets its parent.
                .insert(Packed { packing_box });
            world.flush();
            world
                .entity_mut(item)
                .insert((ChildOf(packing_box), packed_place(kind, index)));
            item
        })
        .collect();

    if let Some(mut packing_box) = world.get_mut::<PackingBox>(packing_box) {
        packing_box.kind = Some(kind);
        packing_box.items.extend(added);
        packing_box.taped = true;
    }
}
