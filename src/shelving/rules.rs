//! What the player can do with a box, apart from how it looks.

use crate::core::PackingBox;

/// Only taped boxes, and a shelved box stays where it is.
pub fn can_lift(packing_box: &PackingBox, shelved: bool) -> bool {
    packing_box.taped && !shelved
}

/// Clicking on an untaped box takes an item out, so only an empty one shows
/// that it can't be lifted.
pub fn refuses_to_be_lifted(packing_box: &PackingBox) -> bool {
    !packing_box.taped && packing_box.items.is_empty()
}

#[cfg(test)]
mod tests {
    use bevy::prelude::Entity;

    use super::*;
    use crate::core::ItemKind;

    #[test]
    fn only_a_taped_box_that_is_not_shelved_can_be_lifted() {
        let mut packing_box = PackingBox::default();
        assert!(!can_lift(&packing_box, false));
        assert!(refuses_to_be_lifted(&packing_box));

        packing_box.kind = Some(ItemKind(0));
        packing_box.items = vec![Entity::PLACEHOLDER; 12];
        assert!(!can_lift(&packing_box, false));
        assert!(!refuses_to_be_lifted(&packing_box));

        packing_box.taped = true;
        assert!(can_lift(&packing_box, false));
        assert!(!can_lift(&packing_box, true));
        assert!(!refuses_to_be_lifted(&packing_box));
    }
}
