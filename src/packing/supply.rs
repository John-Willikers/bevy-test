//! Puts new boxes on the packing station, which fold themselves open.

use bevy::prelude::*;

use super::rules;
use crate::{
    core::*,
    warehouse::{ClearPlace, PackingBoxAssets, spawn_packing_box},
};

/// Seconds between two new boxes.
const INTERVAL: f32 = 0.2;
/// Seconds a box takes to fold open.
const FOLD_TIME: f32 = 0.7;

pub fn plugin(app: &mut App) {
    app.init_resource::<BoxSupply>()
        .add_systems(
            Update,
            supply_boxes
                .run_if(in_state(GameState::Playing))
                .run_if(|supply: Res<BoxSupply>| !supply.paused),
        )
        .add_systems(
            Update,
            unfold_boxes
                .after(supply_boxes)
                .run_if(any_with_component::<Unfolding>),
        );
}

/// New boxes appear at the station while the player plays.
#[derive(Resource, Debug, Default)]
pub struct BoxSupply {
    /// Set this while boxes are being replaced, for example when loading, so
    /// that no new ones appear in between.
    pub paused: bool,
    /// Seconds until the next box.
    wait: f32,
}

#[cfg(test)]
impl BoxSupply {
    pub fn paused() -> Self {
        Self {
            paused: true,
            ..default()
        }
    }
}

/// The box is still folding open. It can be used already.
#[derive(Component)]
struct Unfolding {
    /// The box's own look, which comes back at the end.
    mesh: Mesh3d,
    /// From 0 to 1.
    open: f32,
}

/// The number of a piece in [`PackingBoxAssets::folding_parts`].
#[derive(Component)]
struct FoldingPiece(usize);

fn supply_boxes(
    mut commands: Commands,
    time: Res<Time>,
    assets: Res<PackingBoxAssets>,
    station: Res<PackingStation>,
    mut supply: ResMut<BoxSupply>,
    mut slots: Query<(Entity, &mut StationSlot, &Transform)>,
    arriving: Query<&ArrivingSection>,
    boxes: Query<(), With<PackingBox>>,
    mut clearer: ClearPlace,
) {
    supply.wait = (supply.wait - time.delta_secs()).max(0.0);
    if supply.wait > 0.0 {
        return;
    }
    let slot = rules::slot_to_supply(
        slots
            .iter()
            .map(|(entity, slot, _)| (entity, slot))
            // A box would float where the table is still sliding in.
            .filter(|(_, slot)| !arriving.iter().any(|section| section.index == slot.index)),
        station.open_slots,
        boxes.iter().len(),
    );
    let Some((_, mut slot, at)) = slot.and_then(|slot| slots.get_mut(slot).ok()) else {
        return;
    };
    supply.wait = INTERVAL;
    clearer.clear(at);
    let packing_box = spawn_packing_box(&mut commands, &assets, *at);
    slot.packing_box = Some(packing_box);
    commands
        .entity(packing_box)
        .queue(|mut packing_box: EntityWorldMut| {
            if let Some(mesh) = packing_box.take::<Mesh3d>() {
                packing_box.insert(Unfolding { mesh, open: 0.0 });
            }
        })
        .with_children(|pieces| {
            for (index, part) in assets.folding_parts().iter().enumerate() {
                pieces.spawn((
                    Name::new("Folding Piece"),
                    FoldingPiece(index),
                    Mesh3d(part.mesh.clone()),
                    MeshMaterial3d(assets.material()),
                    part.pose(0.0),
                ));
            }
        });
}

fn unfold_boxes(
    mut commands: Commands,
    time: Res<Time>,
    assets: Res<PackingBoxAssets>,
    mut boxes: Query<(Entity, &mut Unfolding)>,
    mut pieces: Query<(Entity, &FoldingPiece, &ChildOf, &mut Transform)>,
) {
    for (entity, mut unfolding) in &mut boxes {
        unfolding.open += time.delta_secs() / FOLD_TIME;
        if unfolding.open >= 1.0 {
            let mesh = unfolding.mesh.clone();
            commands.entity(entity).insert(mesh).remove::<Unfolding>();
        }
    }
    for (entity, piece, parent, mut transform) in &mut pieces {
        match boxes.get(parent.parent()) {
            Ok((_, unfolding)) if unfolding.open < 1.0 => {
                *transform = assets.folding_parts()[piece.0].pose(unfolding.open);
            }
            _ => commands.entity(entity).despawn(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::packing::test_support::*;

    fn slots(app: &mut App) -> Vec<StationSlot> {
        let mut slots = app.world_mut().query::<&StationSlot>();
        let mut slots: Vec<_> = slots.iter(app.world()).copied().collect();
        slots.sort_by_key(|slot| slot.index);
        slots
    }

    fn box_count(app: &mut App) -> usize {
        let mut boxes = app.world_mut().query::<&PackingBox>();
        boxes.iter(app.world()).count()
    }

    #[test]
    fn boxes_fold_open_in_the_open_slots() {
        let mut app = packing_app();
        step(&mut app, 2 * SECOND);
        let boxes: Vec<Entity> = slots(&mut app)
            .iter()
            .filter_map(|slot| slot.packing_box)
            .collect();
        assert_eq!(boxes.len(), 3);
        assert!(slots(&mut app)[2].packing_box.is_some());
        for packing_box in boxes {
            let packing_box = app.world().entity(packing_box);
            assert!(packing_box.contains::<Mesh3d>());
            assert!(packing_box.get::<Children>().is_none_or(|c| c.is_empty()));
        }

        // An upgrade adds one.
        app.world_mut().resource_mut::<PackingStation>().open_slots = 4;
        step(&mut app, SECOND);
        assert!(slots(&mut app)[3].packing_box.is_some());
        assert_eq!(box_count(&mut app), 4);
    }

    #[test]
    fn a_box_that_leaves_is_replaced_until_96_exist() {
        let mut app = packing_app();
        step(&mut app, SECOND);
        for _ in 0..200 {
            let mut slots = app.world_mut().query::<&mut StationSlot>();
            for mut slot in slots.iter_mut(app.world_mut()) {
                slot.packing_box = None;
            }
            step(&mut app, 14);
        }
        assert_eq!(box_count(&mut app), 96);
    }

    #[test]
    fn a_paused_supply_leaves_the_slots_empty() {
        let mut app = packing_app_without_boxes();
        step(&mut app, SECOND);
        assert_eq!(box_count(&mut app), 0);
        app.world_mut().resource_mut::<BoxSupply>().paused = false;
        step(&mut app, SECOND);
        assert_eq!(box_count(&mut app), 3);
    }

    #[test]
    fn a_box_waits_until_its_section_of_the_table_is_there() {
        let mut app = packing_app();
        step(&mut app, SECOND);
        app.world_mut().resource_mut::<PackingStation>().open_slots = 5;
        let section = app.world_mut().spawn(ArrivingSection { index: 3 }).id();
        step(&mut app, SECOND);
        assert!(slots(&mut app)[3].packing_box.is_none());
        // Others don't wait for it.
        assert!(slots(&mut app)[4].packing_box.is_some());
        app.world_mut()
            .entity_mut(section)
            .remove::<ArrivingSection>();
        step(&mut app, SECOND);
        assert!(slots(&mut app)[3].packing_box.is_some());
    }

    #[test]
    fn loose_items_make_way_for_a_new_box() {
        let mut app = packing_app_without_boxes();
        let mut slots = app.world_mut().query::<(&StationSlot, &Transform)>();
        let place = *slots
            .iter(app.world())
            .find(|(slot, _)| slot.index == 1)
            .unwrap()
            .1;
        let items = [-0.3, 0.0, 0.3].map(|x| {
            let at = place.transform_point(Vec3::new(x, 0.15, 0.0));
            spawn_test_item(&mut app, 12, Transform::from_translation(at))
        });
        step(&mut app, 2 * SECOND);
        let height = |app: &App, item| app.world().get::<Transform>(item).unwrap().translation.y;
        for item in items {
            assert!(height(&app, item) > 0.75);
        }
        app.world_mut().resource_mut::<BoxSupply>().paused = false;
        step(&mut app, 2 * SECOND);
        assert_eq!(box_count(&mut app), 3);
        for item in items {
            assert!(height(&app, item) < 0.5);
        }
    }
}
