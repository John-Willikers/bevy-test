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

/// How many boxes the shelves hold, and how many fit.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct ShelfCount {
    /// Both indexed by [`Department::index`].
    shelved: [usize; Department::COUNT],
    spots: [usize; Department::COUNT],
}

impl ShelfCount {
    /// From the department of each spot, and whether a box stands there.
    pub fn new(spots: impl Iterator<Item = (Department, bool)>) -> Self {
        let mut count = Self::default();
        for (department, shelved) in spots {
            count.spots[department.index()] += 1;
            count.shelved[department.index()] += usize::from(shelved);
        }
        count
    }

    pub fn shelved(&self, department: Department) -> usize {
        self.shelved[department.index()]
    }

    /// Every department has exactly as many spots as boxes.
    pub fn is_complete(&self, department: Department) -> bool {
        let spots = self.spots[department.index()];
        spots > 0 && self.shelved(department) == spots
    }

    pub fn is_won(&self) -> bool {
        Department::ALL
            .into_iter()
            .all(|department| self.is_complete(department))
    }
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

    #[test]
    fn full_shelves_complete_a_department_and_all_of_them_win() {
        let count = |shelved: usize| {
            let spots = (0..96).map(|spot| (Department::ALL[spot / 12], spot < shelved));
            ShelfCount::new(spots)
        };
        let complete = |count: &ShelfCount| {
            Department::ALL
                .into_iter()
                .filter(|&department| count.is_complete(department))
                .count()
        };
        for shelved in 0..=96 {
            let count = count(shelved);
            assert_eq!(complete(&count), shelved / 12);
            assert_eq!(count.is_won(), shelved == 96);
        }
        assert_eq!(count(17).shelved(Department::Bakery), 5);
        // No shelves at all is no victory.
        assert!(!ShelfCount::default().is_won());
    }
}
