//! Saving the game and continuing it later.

#[allow(dead_code)]
mod format;

use bevy::prelude::*;

pub struct SavePlugin;

impl Plugin for SavePlugin {
    fn build(&self, _app: &mut App) {}
}
