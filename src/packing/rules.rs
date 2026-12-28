//! The rules for boxes and what goes in them.

use bevy::prelude::*;

use crate::{catalogue::KIND_COUNT, core::*};

/// There is one box for each kind.
pub const MAX_BOXES: usize = KIND_COUNT;

/// The place at the station for the next new box, when `boxes` exist already.
pub fn slot_to_supply<'a>(
    slots: impl IntoIterator<Item = (Entity, &'a StationSlot)>,
    open_slots: u8,
    boxes: usize,
) -> Option<Entity> {
    if boxes >= MAX_BOXES {
        return None;
    }
    slots
        .into_iter()
        .filter(|(_, slot)| slot.index < open_slots && slot.packing_box.is_none())
        .min_by_key(|(_, slot)| slot.index)
        .map(|(entity, _)| entity)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn entities(count: u32) -> Vec<Entity> {
        (1..=count).filter_map(Entity::from_raw_u32).collect()
    }

    #[test]
    fn new_boxes_go_to_the_first_empty_open_slot_until_96_exist() {
        let entities = entities(8);
        let mut slots: Vec<StationSlot> = (0..8)
            .map(|index| StationSlot {
                index,
                packing_box: None,
            })
            .collect();
        let supply = |slots: &[StationSlot], open_slots, boxes| {
            // The slots may come in any order.
            let slots = entities.iter().copied().zip(slots).rev();
            slot_to_supply(slots, open_slots, boxes)
        };
        assert_eq!(supply(&slots, 3, 0), Some(entities[0]));
        slots[0].packing_box = Some(entities[7]);
        slots[2].packing_box = Some(entities[7]);
        assert_eq!(supply(&slots, 3, 2), Some(entities[1]));
        slots[1].packing_box = Some(entities[7]);
        assert_eq!(supply(&slots, 3, 3), None);
        assert_eq!(supply(&slots, 4, 95), Some(entities[3]));
        assert_eq!(supply(&slots, 4, 96), None);
    }
}
