//! A temporary scene that shows one item of each kind. The player
//! and spawning areas each replace their part of it.

use bevy::prelude::*;

use crate::{
    core::{ItemKind, KINDS_PER_DEPARTMENT, PlayerCamera},
    models::{ItemAssets, spawn_item},
};

pub struct TestScenePlugin;

impl Plugin for TestScenePlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, (spawn_camera, spawn_items));
    }
}

fn spawn_camera(mut commands: Commands) {
    commands.spawn((
        Name::new("Player Camera"),
        PlayerCamera,
        Camera3d::default(),
        Transform::from_xyz(0.0, 1.6, 10.5).looking_at(Vec3::new(0.0, 1.2, 0.0), Vec3::Y),
    ));
}

/// A row for each department, dropped with a tilt so the items tumble.
fn spawn_items(mut commands: Commands, assets: Res<ItemAssets>) {
    const SPACING: f32 = 0.45;
    // South of the packing station.
    const MIDDLE_Z: f32 = 6.0;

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
