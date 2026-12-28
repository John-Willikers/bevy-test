//! F5 fills a box: the one the player looks at, or else the first one at the
//! station that has room. Only in debug builds.
//!
//! It takes loose items first, then those in the basket. It creates new ones
//! only while there are fewer than twelve of the kind in the game, as in the
//! test scene.

use bevy::prelude::*;

use super::handling::{HandleBoxes, Packer};
use crate::{
    core::*,
    models::{ItemAssets, spawn_item},
};

pub fn plugin(app: &mut App) {
    app.add_systems(
        Update,
        fill_box
            .before(HandleBoxes)
            .after(UpdateLookTarget)
            .run_if(in_state(GameState::Playing))
            .run_if(|keys: Res<ButtonInput<KeyCode>>| keys.just_pressed(KeyCode::F5)),
    );
}

fn fill_box(
    look_target: Res<LookTarget>,
    assets: Res<ItemAssets>,
    slots: Query<&StationSlot>,
    items: Query<(Entity, &Item, Has<Carried>, Has<Packed>)>,
    mut packer: Packer,
) {
    let has_room = |packer: &Packer, packing_box: Entity| {
        packer
            .get(packing_box)
            .is_some_and(|it| !it.taped && !it.is_full())
    };
    let looked_at = match *look_target {
        LookTarget::Box(entity) if has_room(&packer, entity) => Some(entity),
        _ => None,
    };
    let at_station = slots
        .iter()
        .filter_map(|slot| Some((slot.index, slot.packing_box?)))
        .filter(|&(_, entity)| has_room(&packer, entity))
        .min();
    let Some(packing_box) = looked_at.or(at_station.map(|(_, entity)| entity)) else {
        return;
    };
    let Some(contents) = packer.get(packing_box) else {
        return;
    };
    let room = BOX_CAPACITY - contents.items.len();
    let kind = contents
        .kind
        .or_else(|| ItemKind::all().find(|&kind| !packer.has_other_box(kind, packing_box)));
    let Some(kind) = kind else {
        return;
    };

    let of_kind = || items.iter().filter(|(_, item, ..)| item.kind == kind);
    let missing = ITEMS_PER_KIND.saturating_sub(of_kind().count());
    let mut available: Vec<(bool, Entity)> = of_kind()
        .filter(|(.., is_packed)| !is_packed)
        .map(|(entity, _, is_carried, _)| (is_carried, entity))
        .collect();
    available.sort();
    for (is_carried, item) in available.iter().copied().take(room) {
        if !is_carried || packer.basket.remove(item) {
            packer.put(packing_box, item, kind);
        }
    }
    for _ in 0..missing.min(room.saturating_sub(available.len())) {
        let item = spawn_item(&mut packer.commands, &assets, kind, Transform::default());
        packer.put(packing_box, item, kind);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::packing::test_support::*;

    fn count_of(app: &mut App, kind: u8) -> usize {
        let mut items = app.world_mut().query::<&Item>();
        items
            .iter(app.world())
            .filter(|item| item.kind.0 == kind)
            .count()
    }

    #[test]
    fn f5_fills_boxes_and_creates_only_what_is_missing() {
        let mut app = packing_app();
        let boxes = station_boxes(&mut app);
        for x in 0..4 {
            let at = Transform::from_xyz(x as f32, 0.5, 6.0);
            spawn_still_item(&mut app, 0, at);
            spawn_still_item(&mut app, 7, at.with_translation(at.translation + Vec3::Z));
        }
        fill_basket(&mut app, &[7, 7, 7]);
        look_at_box(&mut app, boxes[1]);
        click(&mut app, MouseButton::Right);

        // The box in view goes first.
        for (index, kind) in [(1, 7), (0, 0), (2, 1)] {
            let mut filled = app.world().resource::<Messages<BoxFilled>>().get_cursor();
            click(&mut app, KeyCode::F5);
            let messages = app.world().resource::<Messages<BoxFilled>>();
            assert_eq!(filled.read(messages).count(), 1);
            assert!(contents(&app, boxes[index]).is_full());
            assert_eq!(contents(&app, boxes[index]).kind, Some(ItemKind(kind)));
            assert_eq!(count_of(&mut app, kind), 12);
            step(&mut app, SECOND);
        }
        // Physics leaves them alone, also those that were created just now.
        step(&mut app, 2 * SECOND);
        for packing_box in boxes {
            assert_in_place(&app, packing_box);
        }
        assert!(basket(&app).items.is_empty());
        assert_eq!(packed_count(&app), 36);
        click(&mut app, KeyCode::F5);
        assert_eq!(packed_count(&app), 36);
    }
}
