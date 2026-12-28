//! A temporary scene that shows one item of each kind, until the spawning area
//! replaces it.

use bevy::prelude::*;

use crate::{
    core::{ItemKind, KINDS_PER_DEPARTMENT},
    models::{ItemAssets, spawn_item},
};

pub struct TestScenePlugin;

impl Plugin for TestScenePlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, spawn_items);
    }
}

/// A row for each department, dropped with a tilt so the items tumble.
fn spawn_items(mut commands: Commands, assets: Res<ItemAssets>) {
    const SPACING: f32 = 0.45;
    // Between the packing station and the player's start.
    const MIDDLE_Z: f32 = 2.6;

    for kind in ItemKind::all() {
        let index = kind.0 as usize;
        let column = (index % KINDS_PER_DEPARTMENT) as f32 - 5.5;
        let row = kind.department().index() as f32 - 3.5;
        let transform = Transform::from_xyz(
            column * SPACING,
            0.6 + 0.02 * index as f32,
            MIDDLE_Z + row * SPACING,
        )
        .with_rotation(Quat::from_euler(EulerRot::XYZ, 0.3, index as f32, 0.2));
        spawn_item(&mut commands, &assets, kind, transform);
    }
}
