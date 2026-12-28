//! The open cardboard box that items are packed in.

use avian3d::prelude::*;
use bevy::prelude::*;

use super::{
    layout::BOX_SIZE,
    props::{CARDBOARD, CREAM, PropMaterials, block},
};
use crate::{
    core::{BOX_CAPACITY, PackingBox},
    models::{Part, build_mesh},
};

const COLUMNS: usize = 6;
const ROWS: usize = 2;
const WALL: f32 = 0.012;
const DIVIDER: f32 = 0.006;

/// Inside width, height and depth of a compartment.
pub const COMPARTMENT_SIZE: Vec3 = Vec3::new(
    (BOX_SIZE.x - 2.0 * WALL - (COLUMNS - 1) as f32 * DIVIDER) / COLUMNS as f32,
    BOX_SIZE.y - WALL,
    (BOX_SIZE.z - 2.0 * WALL - (ROWS - 1) as f32 * DIVIDER) / ROWS as f32,
);

/// The mesh and collider all packing boxes share.
#[derive(Resource)]
pub struct PackingBoxAssets {
    mesh: Handle<Mesh>,
    material: Handle<StandardMaterial>,
    collider: Collider,
}

impl FromWorld for PackingBoxAssets {
    fn from_world(world: &mut World) -> Self {
        let mesh = world
            .resource_mut::<Assets<Mesh>>()
            .add(build_mesh(&parts()));
        let material = world.get_resource_or_init::<PropMaterials>().matte.clone();
        Self {
            mesh,
            material,
            collider: box_collider(),
        }
    }
}

/// A box standing on the entity's origin.
fn box_collider() -> Collider {
    Collider::compound(vec![(
        Vec3::Y * BOX_SIZE.y / 2.0,
        Quat::IDENTITY,
        Collider::cuboid(BOX_SIZE.x, BOX_SIZE.y, BOX_SIZE.z),
    )])
}

/// Lets the player look at a place for a box while it is empty, without
/// anything bumping into it.
pub fn place_target() -> impl Bundle {
    (Sensor, box_collider())
}

/// Creates an empty, open box. `transform` is the middle of its underside,
/// like that of every slot and spot. Its collider is one solid cuboid, so a
/// ray that enters an open compartment hits the box too.
#[allow(dead_code)] // For the packing area.
pub fn spawn_packing_box(
    commands: &mut Commands,
    assets: &PackingBoxAssets,
    transform: Transform,
) -> Entity {
    commands
        .spawn((
            Name::new("Packing Box"),
            PackingBox::default(),
            Mesh3d(assets.mesh.clone()),
            MeshMaterial3d(assets.material.clone()),
            transform,
            RigidBody::Static,
            assets.collider.clone(),
        ))
        .id()
}

/// The middle of a compartment, relative to the box. The back row comes
/// first, from left to right, so that packed items don't hide empty places.
pub fn compartment_position(index: usize) -> Vec3 {
    assert!(
        index < BOX_CAPACITY,
        "a box has {BOX_CAPACITY} compartments"
    );
    let from_middle = |i: usize, count: usize| i as f32 - (count as f32 - 1.0) / 2.0;
    Vec3::new(
        from_middle(index % COLUMNS, COLUMNS) * (COMPARTMENT_SIZE.x + DIVIDER),
        WALL + COMPARTMENT_SIZE.y / 2.0,
        from_middle(index / COLUMNS, ROWS) * (COMPARTMENT_SIZE.z + DIVIDER),
    )
}

fn parts() -> Vec<Part> {
    const INSIDE: Color = Color::srgb(0.90, 0.75, 0.56);
    /// Keeps the label on the front within the box's size.
    const LABEL: f32 = 0.002;

    let Vec3 { x, y, z } = BOX_SIZE;
    let front = z / 2.0 - LABEL;
    let mut parts = vec![
        block(
            [x, WALL, z - 2.0 * LABEL],
            [0.0, WALL / 2.0, 0.0],
            CARDBOARD,
        ),
        block(
            [0.24, 0.09, LABEL],
            [0.0, y * 0.45, front + LABEL / 2.0],
            CREAM,
        ),
    ];
    let side_height = y - WALL;
    let middle = WALL + side_height / 2.0;
    for side in [-1.0, 1.0] {
        parts.push(block(
            [x, side_height, WALL - LABEL],
            [0.0, middle, side * (front - (WALL - LABEL) / 2.0)],
            CARDBOARD,
        ));
        parts.push(block(
            [WALL, side_height, z - 2.0 * WALL],
            [side * (x - WALL) / 2.0, middle, 0.0],
            CARDBOARD,
        ));
    }
    // The dividers are a little lower than the sides.
    let height = side_height - 0.025;
    let middle = WALL + height / 2.0;
    for i in 1..COLUMNS {
        let left = compartment_position(i).x - (COMPARTMENT_SIZE.x + DIVIDER) / 2.0;
        parts.push(block(
            [DIVIDER, height, z - 2.0 * WALL],
            [left, middle, 0.0],
            INSIDE,
        ));
    }
    parts.push(block(
        [x - 2.0 * WALL, height - 0.001, DIVIDER],
        [0.0, middle, 0.0],
        INSIDE,
    ));
    parts
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_model_stays_within_the_box_size() {
        for part in parts() {
            let low = part.offset - part.size / 2.0;
            let high = part.offset + part.size / 2.0;
            assert!(low.y >= -1e-5 && high.y <= BOX_SIZE.y + 1e-5);
            for edge in [low.abs(), high.abs()] {
                assert!(edge.x <= BOX_SIZE.x / 2.0 + 1e-5);
                assert!(edge.z <= BOX_SIZE.z / 2.0 + 1e-5);
            }
        }
    }

    #[test]
    fn compartments_are_apart_and_inside_the_box() {
        assert!((0.16..0.19).contains(&COMPARTMENT_SIZE.x));
        assert!((0.16..0.19).contains(&COMPARTMENT_SIZE.z));
        let centers: Vec<Vec3> = (0..BOX_CAPACITY).map(compartment_position).collect();
        for (i, center) in centers.iter().enumerate() {
            let edge = center.abs() + COMPARTMENT_SIZE / 2.0;
            assert!(edge.x < BOX_SIZE.x / 2.0 && edge.z < BOX_SIZE.z / 2.0);
            for other in &centers[..i] {
                let gap = (center - other).abs();
                assert!(gap.x >= COMPARTMENT_SIZE.x || gap.z >= COMPARTMENT_SIZE.z);
            }
        }
    }
}
