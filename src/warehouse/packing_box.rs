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
    folding_parts: Vec<FoldingPart>,
}

impl PackingBoxAssets {
    /// The pieces that together look like the box.
    pub fn folding_parts(&self) -> &[FoldingPart] {
        &self.folding_parts
    }

    pub fn material(&self) -> Handle<StandardMaterial> {
        self.material.clone()
    }
}

impl FromWorld for PackingBoxAssets {
    fn from_world(world: &mut World) -> Self {
        let mesh = world
            .resource_mut::<Assets<Mesh>>()
            .add(build_mesh(&parts()));
        let folding_parts = world.resource_scope(|_, mut meshes| folding_parts(&mut meshes));
        let material = world.get_resource_or_init::<PropMaterials>().matte.clone();
        Self {
            mesh,
            material,
            folding_parts,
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

/// Keeps the label on the front within the box's size.
const LABEL: f32 = 0.002;
/// The middle of the outer face of the front and back, from the box's middle.
const FRONT: f32 = BOX_SIZE.z / 2.0 - LABEL;

fn parts() -> Vec<Part> {
    let mut parts = vec![bottom()];
    parts.extend(SIDES.into_iter().flat_map(side));
    parts.extend(dividers());
    parts
}

fn bottom() -> Part {
    let size = [BOX_SIZE.x, WALL, BOX_SIZE.z - 2.0 * LABEL];
    block(size, [0.0, WALL / 2.0, 0.0], CARDBOARD)
}

/// The directions in which the sides stand.
const SIDES: [Vec3; 4] = [Vec3::X, Vec3::NEG_X, Vec3::Z, Vec3::NEG_Z];

/// The side that stands in one of the [`SIDES`] directions.
fn side(outward: Vec3) -> Vec<Part> {
    let Vec3 { x, y, z } = BOX_SIZE;
    let height = y - WALL;
    let middle = WALL + height / 2.0;
    if outward.x != 0.0 {
        return vec![block(
            [WALL, height, z - 2.0 * WALL],
            [outward.x * (x - WALL) / 2.0, middle, 0.0],
            CARDBOARD,
        )];
    }
    let mut parts = vec![block(
        [x, height, WALL - LABEL],
        [0.0, middle, outward.z * (FRONT - (WALL - LABEL) / 2.0)],
        CARDBOARD,
    )];
    if outward == Vec3::Z {
        parts.push(block(
            [0.24, 0.09, LABEL],
            [0.0, y * 0.45, FRONT + LABEL / 2.0],
            CREAM,
        ));
    }
    parts
}

/// A little lower than the sides.
fn dividers() -> Vec<Part> {
    const INSIDE: Color = Color::srgb(0.90, 0.75, 0.56);

    let Vec3 { x, y, z } = BOX_SIZE;
    let height = y - WALL - 0.025;
    let middle = WALL + height / 2.0;
    let mut parts = Vec::new();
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

#[derive(Debug, Clone, Copy, PartialEq)]
enum Fold {
    Bottom,
    /// Swings up from the bottom, around this axis.
    Side {
        axis: Vec3,
    },
    /// Rise from the bottom when the sides stand.
    Dividers,
}

/// A piece of a box that is still folding open.
pub struct FoldingPart {
    pub mesh: Handle<Mesh>,
    /// The point of the box that is the mesh's origin.
    hinge: Vec3,
    fold: Fold,
}

impl FoldingPart {
    /// Where the piece is, relative to the box, when that is open by a part
    /// from 0 (flat) to 1. The flat box takes no more room than the open one.
    pub fn pose(&self, open: f32) -> Transform {
        let pose = Transform::from_translation(self.hinge);
        match self.fold {
            Fold::Bottom => pose,
            Fold::Side { axis } => {
                let up = EaseFunction::BackOut.sample_clamped(open / 0.75);
                pose.with_rotation(Quat::from_axis_angle(
                    axis,
                    std::f32::consts::FRAC_PI_2 * (1.0 - up),
                ))
            }
            Fold::Dividers => {
                let up = EaseFunction::QuadraticOut.sample_clamped((open - 0.5) / 0.5);
                pose.with_scale(Vec3::new(1.0, up.max(0.01), 1.0))
            }
        }
    }
}

fn folding_parts(meshes: &mut Assets<Mesh>) -> Vec<FoldingPart> {
    let mut part = |parts: &[Part], hinge: Vec3, fold| FoldingPart {
        mesh: meshes.add(build_mesh(parts).translated_by(-hinge)),
        hinge,
        fold,
    };
    let on_bottom = Vec3::Y * WALL;
    let mut folding = vec![
        part(&[bottom()], Vec3::ZERO, Fold::Bottom),
        part(&dividers(), on_bottom, Fold::Dividers),
    ];
    // The inner lower edge of each side.
    let inside = Vec3::new(BOX_SIZE.x / 2.0 - WALL, 0.0, BOX_SIZE.z / 2.0 - WALL);
    for outward in SIDES {
        folding.push(part(
            &side(outward),
            on_bottom + outward * inside,
            Fold::Side {
                axis: outward.cross(Vec3::Y),
            },
        ));
    }
    folding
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

    #[test]
    fn a_box_folds_open_within_its_own_width_and_depth() {
        let mut meshes = Assets::<Mesh>::default();
        let folding = folding_parts(&mut meshes);
        let corners = |open: f32| -> Vec<Vec3> {
            folding
                .iter()
                .flat_map(|part| {
                    let mesh = meshes.get(&part.mesh).unwrap().clone();
                    let mesh = mesh.transformed_by(part.pose(open));
                    let positions = mesh.attribute(Mesh::ATTRIBUTE_POSITION).unwrap();
                    positions.as_float3().unwrap().to_vec()
                })
                .map(Vec3::from)
                .collect()
        };
        for corner in corners(0.0) {
            assert!(corner.x.abs() <= BOX_SIZE.x / 2.0 + 1e-4, "{corner}");
            assert!(corner.z.abs() <= BOX_SIZE.z / 2.0 + 1e-4, "{corner}");
            assert!((-1e-4..0.03).contains(&corner.y), "{corner}");
        }
        // In the end it looks just like the box.
        let mut open = corners(1.0);
        let built = build_mesh(&parts());
        let positions = built.attribute(Mesh::ATTRIBUTE_POSITION).unwrap();
        for corner in positions.as_float3().unwrap() {
            let corner = Vec3::from(*corner);
            let index = open.iter().position(|other| other.distance(corner) < 1e-4);
            open.swap_remove(index.expect("the corner is there"));
        }
        assert!(open.is_empty());
    }
}
