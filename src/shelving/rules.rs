//! What the player can do with a box, apart from how it looks.

use crate::core::{Department, PackingBox};

/// Only taped boxes, and a shelved box stays where it is.
pub fn can_lift(packing_box: &PackingBox, shelved: bool) -> bool {
    packing_box.taped && !shelved
}

/// Clicking on an untaped box takes an item out, so only an empty one shows
/// that it can't be lifted.
pub fn refuses_to_be_lifted(packing_box: &PackingBox) -> bool {
    !packing_box.taped && packing_box.items.is_empty()
}

/// A box only goes on the shelves of its own department.
pub fn belongs_in(packing_box: &PackingBox, department: Department) -> bool {
    packing_box.taped && packing_box.department() == Some(department)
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

    #[test]
    fn a_box_belongs_in_the_department_of_its_items_only() {
        for kind in ItemKind::all() {
            let packing_box = PackingBox {
                kind: Some(kind),
                taped: true,
                ..Default::default()
            };
            for department in Department::ALL {
                assert_eq!(
                    belongs_in(&packing_box, department),
                    department == kind.department()
                );
            }
        }
        for department in Department::ALL {
            assert!(!belongs_in(&PackingBox::default(), department));
        }
    }
}
