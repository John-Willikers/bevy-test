//! Turns recipes, lists of coloured primitive parts, into one mesh per item
//! kind, and spawns items. The colours are vertex colours, so all items share
//! one material and draw in few calls.

mod food;
mod household;

use avian3d::prelude::*;
use bevy::{
    asset::RenderAssetUsages,
    mesh::{ConeMeshBuilder, Indices, PrimitiveTopology, VertexAttributeValues},
    prelude::*,
};

use crate::{
    catalogue::ColliderShape,
    core::{Department, Item, ItemKind},
};

pub struct ModelsPlugin;

impl Plugin for ModelsPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<ItemAssets>();
    }
}

/// The primitives a recipe can use. Round ones have their axis along Y.
#[allow(dead_code)] // The item models will use them all.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum PartShape {
    Cuboid,
    /// A cuboid with edges rounded by `radius` metres.
    RoundedCuboid {
        radius: f32,
    },
    Sphere,
    Cylinder,
    /// Points up.
    Cone,
    /// A cone with its tip cut off; `top` is the top's width relative to the
    /// bottom's, and may be more than 1.
    Frustum {
        top: f32,
    },
    /// Needs a height of at least the width.
    Capsule,
    /// Lies flat; its height is the thickness of the ring.
    Torus,
    /// The upper half of a sphere, with a flat underside.
    Dome,
    /// A slice of a round cake, up to 180 degrees, standing on its tip or
    /// straight edge with the crust up. Its depth is the cake's height.
    Slice {
        degrees: f32,
    },
}

/// One primitive of a recipe, relative to the item's centre.
#[derive(Debug, Clone, Copy)]
pub struct Part {
    pub shape: PartShape,
    /// Full width, height and depth in metres, before rotation.
    pub size: Vec3,
    pub offset: Vec3,
    pub rotation: Quat,
    pub color: Color,
}

impl Part {
    pub fn new(shape: PartShape, size: Vec3, color: Color) -> Self {
        Self {
            shape,
            size,
            offset: Vec3::ZERO,
            rotation: Quat::IDENTITY,
            color,
        }
    }

    #[allow(dead_code)] // For the item models.
    pub fn at(mut self, x: f32, y: f32, z: f32) -> Self {
        self.offset = Vec3::new(x, y, z);
        self
    }

    #[allow(dead_code)] // For the item models.
    pub fn rotated(mut self, rotation: Quat) -> Self {
        self.rotation = rotation;
        self
    }

    /// Segments round the shape. Small parts get fewer, as nobody can tell.
    fn segments(&self) -> u32 {
        let Vec3 { x, y, z } = self.size;
        let width = match self.shape {
            // The middle one of the three, so long and flat ones count as small.
            PartShape::Sphere => x.min(y).max(x.max(y).min(z)),
            _ => x.max(z),
        };
        match width {
            ..0.03 => 8,
            ..0.07 => 12,
            ..0.12 => 16,
            _ => 20,
        }
    }

    fn mesh(&self) -> Mesh {
        let Vec3 { x, y, z } = self.size;
        let segments = self.segments();
        let radius = x / 2.0;
        // Round shapes are built with a circular base, then squashed to depth.
        let squash = Vec3::new(1.0, 1.0, z / x);
        let (mesh, scale) = match self.shape {
            PartShape::Cuboid => (Cuboid::new(x, y, z).into(), Vec3::ONE),
            PartShape::RoundedCuboid { radius } => (rounded_cuboid(self.size, radius), Vec3::ONE),
            PartShape::Sphere => {
                let stacks = if segments == 12 { 6 } else { segments / 2 + 2 };
                (Sphere::new(0.5).mesh().uv(segments, stacks), self.size)
            }
            PartShape::Cylinder => (
                Cylinder::new(radius, y).mesh().resolution(segments).build(),
                squash,
            ),
            PartShape::Cone => (ConeMeshBuilder::new(radius, y, segments).build(), squash),
            PartShape::Frustum { top } => (
                ConicalFrustum {
                    radius_top: radius * top,
                    radius_bottom: radius,
                    height: y,
                }
                .mesh()
                .resolution(segments)
                .build(),
                squash,
            ),
            PartShape::Capsule => (
                Capsule3d::new(radius, y - x)
                    .mesh()
                    .longitudes(segments.min(16))
                    .latitudes(segments.min(16) / 2)
                    .build(),
                squash,
            ),
            PartShape::Torus => (
                Torus {
                    minor_radius: y / 2.0,
                    major_radius: radius - y / 2.0,
                }
                .mesh()
                .minor_resolution(if y < 0.03 { 6 } else { 10 })
                .major_resolution(segments as usize)
                .build(),
                squash,
            ),
            PartShape::Dome => (dome(segments), Vec3::new(x, y, z)),
            PartShape::Slice { degrees } => {
                let sector = CircularSector::from_degrees(1.0, degrees);
                let width = 2.0 * sector.half_angle().sin();
                let mesh = Extrusion::new(sector, 1.0)
                    .mesh()
                    .with_inner(|sector| sector.resolution(segments))
                    .build()
                    .translated_by(Vec3::NEG_Y / 2.0);
                (mesh, Vec3::new(x / width, y, z))
            }
        };

        let mut mesh = mesh.transformed_by(
            Transform::from_translation(self.offset)
                .with_rotation(self.rotation)
                .with_scale(scale),
        );
        mesh.remove_attribute(Mesh::ATTRIBUTE_UV_0);
        let color = self.color.to_linear().to_f32_array();
        let colors = vec![color; mesh.count_vertices()];
        mesh.insert_attribute(Mesh::ATTRIBUTE_COLOR, colors);
        mesh
    }
}

/// A half sphere in a unit cube: a sphere whose lower half is pressed flat.
fn dome(segments: u32) -> Mesh {
    let mut mesh = Sphere::new(0.5).mesh().uv(segments, segments / 2 + 2);
    let mut flat = Vec::new();
    if let Some(VertexAttributeValues::Float32x3(positions)) =
        mesh.attribute_mut(Mesh::ATTRIBUTE_POSITION)
    {
        for position in positions {
            flat.push(position[1] < -1e-4);
            position[1] = position[1].max(0.0) * 2.0 - 0.5;
        }
    }
    if let Some(VertexAttributeValues::Float32x3(normals)) =
        mesh.attribute_mut(Mesh::ATTRIBUTE_NORMAL)
    {
        for (normal, flat) in normals.iter_mut().zip(flat) {
            *normal = if flat {
                [0.0, -1.0, 0.0]
            } else {
                Vec3::new(normal[0], normal[1] / 2.0, normal[2])
                    .normalize()
                    .to_array()
            };
        }
    }
    mesh
}

/// Each face is a grid on an inner cuboid, pushed out by `radius`. Two steps
/// round each edge and one spans the flat middle, so it stays at 300 triangles.
fn rounded_cuboid(size: Vec3, radius: f32) -> Mesh {
    const STEPS: usize = 2;
    const ROW: usize = 2 * (STEPS + 1);

    let half = size / 2.0;
    let radius = radius.clamp(0.0, half.min_element());
    let inner = half - radius;

    // Along one face axis: which end of the inner cuboid, and how far the
    // normal leans that way, as the tangent of the angle to the face.
    let line: [(f32, f32); ROW] = std::array::from_fn(|i| {
        let lean = |step: usize| (std::f32::consts::FRAC_PI_4 * step as f32 / STEPS as f32).tan();
        if i <= STEPS {
            (-1.0, -lean(STEPS - i))
        } else {
            (1.0, lean(i - STEPS - 1))
        }
    });

    let mut positions = Vec::new();
    let mut normals = Vec::new();
    let mut indices = Vec::new();
    for face in [
        Vec3::X,
        Vec3::NEG_X,
        Vec3::Y,
        Vec3::NEG_Y,
        Vec3::Z,
        Vec3::NEG_Z,
    ] {
        let u = face.yzx();
        let v = face.cross(u);
        let start = positions.len() as u32;
        for (v_end, v_lean) in line {
            for (u_end, u_lean) in line {
                let corner = (face + u * u_end + v * v_end) * inner;
                let normal = (face + u * u_lean + v * v_lean).normalize();
                positions.push(corner + normal * radius);
                normals.push(normal);
            }
        }
        let row = ROW as u32;
        for j in 0..row - 1 {
            for i in 0..row - 1 {
                let a = start + j * row + i;
                indices.extend([a, a + 1, a + row + 1, a, a + row + 1, a + row]);
            }
        }
    }

    Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::default(),
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, positions)
    .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, normals)
    .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, vec![[0.0f32; 2]; 6 * ROW * ROW])
    .with_inserted_indices(Indices::U32(indices))
}

/// Merges a recipe's parts into one mesh with vertex colours.
pub fn build_mesh(recipe: &[Part]) -> Mesh {
    let mut parts = recipe.iter().map(Part::mesh);
    let mut mesh = parts.next().expect("a recipe needs at least one part");
    for part in parts {
        mesh.merge(&part).expect("all parts have the same layout");
    }
    mesh
}

pub fn recipe(kind: ItemKind) -> Vec<Part> {
    match kind.department() {
        Department::Produce | Department::Bakery | Department::Pantry | Department::Drinks => {
            food::recipe(kind)
        }
        Department::Kitchen
        | Department::BathroomCleaning
        | Department::Toys
        | Department::StationeryGarden => household::recipe(kind),
    }
}

/// The collider's shape in the department's colour.
fn placeholder(kind: ItemKind) -> Vec<Part> {
    let def = kind.def();
    let shape = match def.shape {
        ColliderShape::Cuboid => PartShape::Cuboid,
        ColliderShape::Sphere => PartShape::Sphere,
        ColliderShape::Cylinder | ColliderShape::Taper => PartShape::Cylinder,
        ColliderShape::Capsule => PartShape::Capsule,
    };
    vec![Part::new(shape, def.size, def.department.color())]
}

/// The mesh and collider of every kind, and the material they share.
#[derive(Resource)]
pub struct ItemAssets {
    /// Both indexed by [`ItemKind`].
    meshes: Vec<Handle<Mesh>>,
    colliders: Vec<Collider>,
    material: Handle<StandardMaterial>,
}

impl ItemAssets {
    pub fn mesh(&self, kind: ItemKind) -> Handle<Mesh> {
        self.meshes[kind.0 as usize].clone()
    }

    pub fn collider(&self, kind: ItemKind) -> Collider {
        self.colliders[kind.0 as usize].clone()
    }

    pub fn material(&self) -> Handle<StandardMaterial> {
        self.material.clone()
    }
}

impl FromWorld for ItemAssets {
    fn from_world(world: &mut World) -> Self {
        let mut meshes = world.resource_mut::<Assets<Mesh>>();
        let meshes = ItemKind::all()
            .map(|kind| meshes.add(build_mesh(&recipe(kind))))
            .collect();
        let material = world
            .resource_mut::<Assets<StandardMaterial>>()
            .add(StandardMaterial {
                perceptual_roughness: 0.8,
                ..default()
            });
        Self {
            meshes,
            colliders: ItemKind::all().map(|kind| kind.def().collider()).collect(),
            material,
        }
    }
}

/// Creates a loose item. All items are made here, so they all get the same
/// look and physics.
pub fn spawn_item(
    commands: &mut Commands,
    assets: &ItemAssets,
    kind: ItemKind,
    transform: Transform,
) -> Entity {
    commands
        .spawn((
            Name::new(kind.name()),
            Item { kind },
            Mesh3d(assets.mesh(kind)),
            MeshMaterial3d(assets.material()),
            transform,
            RigidBody::Dynamic,
            assets.collider(kind),
            // Slows rolling items down, so they come to rest soon.
            AngularDamping(1.0),
            // Items are small, so the ones in a heap keep rocking a little
            // faster than the default allows. They would never sleep.
            SleepThreshold {
                angular: 1.0,
                ..default()
            },
        ))
        .id()
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use bevy::time::TimeUpdateStrategy;

    use super::*;

    fn positions(mesh: &Mesh) -> Vec<Vec3> {
        match mesh.attribute(Mesh::ATTRIBUTE_POSITION) {
            Some(VertexAttributeValues::Float32x3(p)) => {
                p.iter().copied().map(Vec3::from).collect()
            }
            _ => panic!("no positions"),
        }
    }

    fn normals(mesh: &Mesh) -> Vec<Vec3> {
        match mesh.attribute(Mesh::ATTRIBUTE_NORMAL) {
            Some(VertexAttributeValues::Float32x3(n)) => {
                n.iter().copied().map(Vec3::from).collect()
            }
            _ => panic!("no normals"),
        }
    }

    fn extent(mesh: &Mesh) -> Vec3 {
        let positions = positions(mesh);
        let max = positions.iter().copied().reduce(Vec3::max).unwrap();
        let min = positions.iter().copied().reduce(Vec3::min).unwrap();
        max - min
    }

    const SHAPES: [PartShape; 11] = [
        PartShape::Cuboid,
        PartShape::RoundedCuboid { radius: 0.03 },
        PartShape::Sphere,
        PartShape::Cylinder,
        PartShape::Cone,
        PartShape::Frustum { top: 0.5 },
        PartShape::Capsule,
        PartShape::Torus,
        PartShape::Dome,
        PartShape::Slice { degrees: 60.0 },
        PartShape::Slice { degrees: 180.0 },
    ];

    #[test]
    fn every_shape_fills_its_size() {
        for shape in SHAPES {
            let size = match shape {
                PartShape::Torus => Vec3::new(0.2, 0.05, 0.1),
                _ => Vec3::new(0.2, 0.3, 0.1),
            };
            let extent = extent(&build_mesh(&[Part::new(shape, size, Color::WHITE)]));
            assert!(
                (extent - size).abs().max_element() < 0.006,
                "{shape:?} is {extent}, not {size}"
            );
        }
    }

    #[test]
    fn triangles_face_the_way_their_normals_point() {
        for shape in SHAPES {
            let size = Vec3::new(0.2, 0.2, 0.2);
            let size = if shape == PartShape::Torus {
                size.with_y(0.05)
            } else {
                size
            };
            let mesh = build_mesh(&[Part::new(shape, size, Color::WHITE)]);
            let (positions, normals) = (positions(&mesh), normals(&mesh));
            let indices: Vec<usize> = mesh.indices().unwrap().iter().collect();
            for [a, b, c] in indices.as_chunks::<3>().0.iter().copied() {
                let face = (positions[b] - positions[a]).cross(positions[c] - positions[a]);
                let normal = normals[a] + normals[b] + normals[c];
                assert!(
                    face.dot(normal) >= -1e-6,
                    "{shape:?} has a flipped triangle"
                );
            }
        }
    }

    #[test]
    fn parts_merge_into_one_coloured_mesh() {
        let part = Part::new(PartShape::Cuboid, Vec3::splat(0.1), Color::WHITE);
        let one = build_mesh(&[part]).count_vertices();
        let red = Color::linear_rgb(1.0, 0.0, 0.0);
        let mesh = build_mesh(&[part, Part { color: red, ..part }.at(0.2, 0.0, 0.0)]);

        assert_eq!(mesh.count_vertices(), one * 2);
        assert!((extent(&mesh) - Vec3::new(0.3, 0.1, 0.1)).length() < 1e-5);
        let Some(VertexAttributeValues::Float32x4(colors)) = mesh.attribute(Mesh::ATTRIBUTE_COLOR)
        else {
            panic!("no vertex colours");
        };
        assert_eq!(colors[0], [1.0; 4]);
        assert_eq!(colors[one], [1.0, 0.0, 0.0, 1.0]);
        assert_eq!(mesh.indices().unwrap().iter().max(), Some(one * 2 - 1));
    }

    #[test]
    fn every_model_stays_within_its_catalogue_size() {
        for kind in ItemKind::all() {
            let half = kind.def().size / 2.0 + 0.001;
            for position in positions(&build_mesh(&recipe(kind))) {
                assert!(
                    position.abs().cmple(half).all(),
                    "{} sticks out at {position}",
                    kind.name()
                );
            }
        }
    }

    #[test]
    fn spawned_items_have_a_mesh_and_a_dynamic_body() {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, AssetPlugin::default()))
            .init_asset::<Mesh>()
            .init_asset::<StandardMaterial>()
            .add_plugins(ModelsPlugin)
            .add_systems(
                Startup,
                |mut commands: Commands, assets: Res<ItemAssets>| {
                    spawn_item(&mut commands, &assets, ItemKind(5), Transform::default());
                },
            );
        app.update();

        let mut items = app
            .world_mut()
            .query::<(&Item, &RigidBody, &Mesh3d, &Collider)>();
        let (item, body, ..) = items.single(app.world()).unwrap();
        assert_eq!(item.kind, ItemKind(5));
        assert_eq!(*body, RigidBody::Dynamic);
    }

    /// Drops one of each kind, tilted, on a flat floor.
    #[test]
    fn dropped_items_come_to_rest_on_the_floor() {
        const SECONDS: u32 = 15;

        let mut app = App::new();
        app.add_plugins((
            MinimalPlugins,
            TransformPlugin,
            AssetPlugin::default(),
            bevy::world_serialization::WorldSerializationPlugin,
        ))
        .init_asset::<Mesh>()
        .init_asset::<StandardMaterial>()
        .add_plugins((PhysicsPlugins::default(), ModelsPlugin))
        .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_secs_f64(
            1.0 / 64.0,
        )))
        .add_systems(
            Startup,
            |mut commands: Commands, assets: Res<ItemAssets>| {
                commands.spawn((
                    RigidBody::Static,
                    Collider::cuboid(100.0, 1.0, 100.0),
                    Transform::from_xyz(0.0, -0.5, 0.0),
                ));
                for kind in ItemKind::all() {
                    let index = kind.0 as f32;
                    let transform = Transform::from_xyz(
                        (index % 10.0) * 2.0,
                        1.0,
                        (index / 10.0).floor() * 2.0,
                    )
                    .with_rotation(Quat::from_euler(
                        EulerRot::XYZ,
                        0.3,
                        index,
                        0.2,
                    ));
                    spawn_item(&mut commands, &assets, kind, transform);
                }
            },
        );
        app.finish();
        app.cleanup();
        for _ in 0..SECONDS * 64 {
            app.update();
        }

        let mut items = app
            .world_mut()
            .query::<(&Item, &Transform, &LinearVelocity, Has<Sleeping>)>();
        let mut restless = Vec::new();
        for (item, transform, velocity, asleep) in items.iter(app.world()) {
            let height = transform.translation.y;
            if !asleep || !(0.02..0.2).contains(&height) {
                restless.push((item.kind.name(), height, velocity.length()));
            }
        }
        assert!(restless.is_empty(), "still moving: {restless:?}");
    }
}
