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

/// Why a box doesn't accept an item.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Refusal {
    Taped,
    Full,
    /// Another kind has claimed the box.
    ClaimedByOther,
    /// The item's kind has claimed another box.
    HasOtherBox,
}

/// Whether an item of this kind may go into the box. `has_other_box` tells
/// whether its kind has claimed another box, wherever that is.
pub fn accepts(
    packing_box: &PackingBox,
    kind: ItemKind,
    has_other_box: bool,
) -> Result<(), Refusal> {
    match packing_box.kind {
        _ if packing_box.taped => Err(Refusal::Taped),
        Some(claim) if claim != kind => Err(Refusal::ClaimedByOther),
        _ if packing_box.is_full() => Err(Refusal::Full),
        _ if has_other_box => Err(Refusal::HasOtherBox),
        _ => Ok(()),
    }
}

/// Which item of the basket the player offers to a box: one of the kind that
/// claimed it, or else the selected one.
pub fn choose_item(
    claim: Option<ItemKind>,
    basket: &[(Entity, ItemKind)],
    selected: Option<Entity>,
) -> Option<(Entity, ItemKind)> {
    let find = |matches: &dyn Fn(Entity, ItemKind) -> bool| {
        basket
            .iter()
            .copied()
            .find(|&(item, kind)| matches(item, kind))
    };
    claim
        .and_then(|claim| find(&|_, kind| kind == claim))
        .or_else(|| find(&|item, _| Some(item) == selected))
}

/// Puts an accepted item in the next compartment, and returns how many items
/// there are now. The first one claims the box.
pub fn pack(packing_box: &mut PackingBox, item: Entity, kind: ItemKind) -> usize {
    packing_box.kind = Some(kind);
    packing_box.items.push(item);
    packing_box.items.len()
}

/// Takes the last item out, unless the box is taped. The claim goes with the
/// last one.
pub fn take_back(packing_box: &mut PackingBox) -> Option<Entity> {
    if packing_box.taped {
        return None;
    }
    let item = packing_box.items.pop();
    if packing_box.items.is_empty() {
        packing_box.kind = None;
    }
    item
}

pub fn can_tape(packing_box: &PackingBox) -> bool {
    packing_box.is_full() && !packing_box.taped
}

/// The kind of loose items that the box still needs.
pub fn wanted_kind(packing_box: &PackingBox) -> Option<ItemKind> {
    packing_box
        .kind
        .filter(|_| !packing_box.taped && !packing_box.is_full())
}

/// The number of packed items of each department.
pub fn count_packed<'a>(
    boxes: impl IntoIterator<Item = &'a PackingBox>,
) -> [usize; Department::COUNT] {
    let mut counts = [0; Department::COUNT];
    for packing_box in boxes {
        if let Some(department) = packing_box.department() {
            counts[department.index()] += packing_box.items.len();
        }
    }
    counts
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

    const APPLE: ItemKind = ItemKind(0);
    const BANANA: ItemKind = ItemKind(1);

    fn box_of(kind: ItemKind, count: u32) -> PackingBox {
        let mut packing_box = PackingBox::default();
        for item in entities(count) {
            pack(&mut packing_box, item, kind);
        }
        packing_box
    }

    #[test]
    fn any_item_can_start_an_empty_box_and_claims_it() {
        for kind in ItemKind::all() {
            let mut packing_box = PackingBox::default();
            assert_eq!(accepts(&packing_box, kind, false), Ok(()));
            assert_eq!(pack(&mut packing_box, entities(1)[0], kind), 1);
            assert_eq!(packing_box.kind, Some(kind));
        }
    }

    #[test]
    fn a_claimed_box_accepts_only_its_own_kind_until_it_is_full() {
        for count in 1..12 {
            let packing_box = box_of(APPLE, count);
            assert_eq!(accepts(&packing_box, APPLE, false), Ok(()));
            assert_eq!(
                accepts(&packing_box, BANANA, false),
                Err(Refusal::ClaimedByOther)
            );
        }
        let mut full = box_of(APPLE, 12);
        assert_eq!(accepts(&full, APPLE, false), Err(Refusal::Full));
        full.taped = true;
        assert_eq!(accepts(&full, APPLE, false), Err(Refusal::Taped));
    }

    #[test]
    fn a_kind_can_have_only_one_box() {
        let empty = PackingBox::default();
        assert_eq!(accepts(&empty, APPLE, true), Err(Refusal::HasOtherBox));
    }

    #[test]
    fn a_claimed_box_gets_matching_items_and_an_empty_one_the_selected() {
        let items = entities(3);
        let basket = [
            (items[0], BANANA),
            (items[1], APPLE),
            (items[2], ItemKind(2)),
        ];
        let choose = |claim, selected| choose_item(claim, &basket, selected);
        assert_eq!(choose(None, Some(items[2])), Some(basket[2]));
        assert_eq!(choose(Some(APPLE), Some(items[2])), Some(basket[1]));
        // Nothing matches, so the selected one is refused.
        assert_eq!(choose(Some(ItemKind(9)), Some(items[0])), Some(basket[0]));
        assert_eq!(choose_item(None, &[], None), None);
    }

    #[test]
    fn an_emptied_box_loses_its_claim() {
        let mut packing_box = box_of(APPLE, 12);
        for left in (1..12).rev() {
            let last = packing_box.items.last().copied();
            assert_eq!(take_back(&mut packing_box), last);
            assert_eq!(packing_box.items.len(), left);
            assert_eq!(packing_box.kind, Some(APPLE));
        }
        assert!(take_back(&mut packing_box).is_some());
        assert_eq!(packing_box.kind, None);
        assert_eq!(accepts(&packing_box, BANANA, false), Ok(()));
        assert_eq!(take_back(&mut packing_box), None);
    }

    #[test]
    fn only_a_full_box_can_be_taped_and_only_once() {
        assert!(!can_tape(&PackingBox::default()));
        assert!(!can_tape(&box_of(APPLE, 11)));
        let mut full = box_of(APPLE, 12);
        assert!(can_tape(&full));
        full.taped = true;
        assert!(!can_tape(&full));
        assert_eq!(take_back(&mut full), None);
        assert_eq!(full.items.len(), 12);
    }

    #[test]
    fn a_claimed_box_wants_its_kind_until_it_is_full() {
        assert_eq!(wanted_kind(&PackingBox::default()), None);
        assert_eq!(wanted_kind(&box_of(BANANA, 1)), Some(BANANA));
        assert_eq!(wanted_kind(&box_of(BANANA, 11)), Some(BANANA));
        assert_eq!(wanted_kind(&box_of(BANANA, 12)), None);
    }

    #[test]
    fn packed_items_count_for_their_department() {
        let boxes = [
            box_of(APPLE, 12),
            box_of(BANANA, 3),
            box_of(ItemKind(95), 5),
            PackingBox::default(),
        ];
        assert_eq!(count_packed(&boxes), [15, 0, 0, 0, 0, 0, 0, 5]);
    }
}
