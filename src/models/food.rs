//! Recipes for Produce, Bakery, Pantry and Drinks.

use super::{Part, placeholder};
use crate::core::ItemKind;

/// Match on `kind.name()` to give a kind its own model.
pub fn recipe(kind: ItemKind) -> Vec<Part> {
    placeholder(kind)
}
