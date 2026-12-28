//! A temporary scene that shows one item of each kind. The warehouse, player
//! and spawning areas each replace their part of it.

use avian3d::prelude::*;
use bevy::prelude::*;

use crate::{
    core::{ItemKind, KINDS_PER_DEPARTMENT, PlayerCamera},
    models::{ItemAssets, spawn_item},
};

pub struct TestScenePlugin;

impl Plugin for TestScenePlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, (spawn_floor_and_light, spawn_camera, spawn_items));
    }
}

fn spawn_floor_and_light(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let size = Vec3::new(20.0, 0.5, 20.0);
    commands.spawn((
        Name::new("Floor"),
        Mesh3d(meshes.add(Cuboid::from_size(size))),
        MeshMaterial3d(materials.add(Color::srgb(0.80, 0.77, 0.72))),
        Transform::from_xyz(0.0, -size.y / 2.0, 0.0),
        RigidBody::Static,
        Collider::cuboid(size.x, size.y, size.z),
    ));
    commands.spawn((
        Name::new("Light"),
        DirectionalLight {
            illuminance: light_consts::lux::OVERCAST_DAY * 4.0,
            shadow_maps_enabled: true,
            ..default()
        },
        Transform::from_xyz(3.0, 8.0, 4.0).looking_at(Vec3::ZERO, Vec3::Y),
    ));
}

fn spawn_camera(mut commands: Commands) {
    commands.spawn((
        Name::new("Player Camera"),
        PlayerCamera,
        Camera3d::default(),
        Transform::from_xyz(0.0, 3.2, 4.2).looking_at(Vec3::new(0.0, 0.0, 0.3), Vec3::Y),
    ));
}

/// A row for each department, dropped with a tilt so the items tumble.
fn spawn_items(mut commands: Commands, assets: Res<ItemAssets>) {
    const SPACING: f32 = 0.45;

    for kind in ItemKind::all() {
        let index = kind.0 as usize;
        let column = (index % KINDS_PER_DEPARTMENT) as f32 - 5.5;
        let row = kind.department().index() as f32 - 3.5;
        let transform =
            Transform::from_xyz(column * SPACING, 0.6 + 0.02 * index as f32, row * SPACING)
                .with_rotation(Quat::from_euler(EulerRot::XYZ, 0.3, index as f32, 0.2));
        spawn_item(&mut commands, &assets, kind, transform);
    }
}
