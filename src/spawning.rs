//! The mess: every item, scattered across the floor.

// Used once the items are spawned.
#[allow(dead_code)]
mod layout;
mod random;

use bevy::prelude::*;

pub struct SpawningPlugin;

impl Plugin for SpawningPlugin {
    fn build(&self, _app: &mut App) {}
}
