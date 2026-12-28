//! Builds the warehouse's fixed objects from coloured parts, like the items.

use avian3d::prelude::*;
use bevy::{ecs::system::SystemParam, prelude::*};

use crate::models::{Part, PartShape, build_mesh};

pub const CREAM: Color = Color::srgb(0.98, 0.94, 0.86);
pub const WOOD: Color = Color::srgb(0.87, 0.70, 0.52);
pub const DARK_WOOD: Color = Color::srgb(0.70, 0.51, 0.37);
pub const CARDBOARD: Color = Color::srgb(0.82, 0.64, 0.44);
pub const CORAL: Color = Color::srgb(0.94, 0.58, 0.50);
pub const MINT: Color = Color::srgb(0.66, 0.85, 0.78);
pub const BUTTER: Color = Color::srgb(0.98, 0.83, 0.48);
pub const INK: Color = Color::srgb(0.27, 0.20, 0.24);

/// The materials all props share. The colours are in the meshes.
#[derive(Resource)]
pub struct PropMaterials {
    pub matte: Handle<StandardMaterial>,
    /// Shows its colour regardless of the light, for lamps and windows.
    pub glow: Handle<StandardMaterial>,
}

impl FromWorld for PropMaterials {
    fn from_world(world: &mut World) -> Self {
        let mut materials = world.resource_mut::<Assets<StandardMaterial>>();
        Self {
            matte: materials.add(StandardMaterial {
                perceptual_roughness: 0.9,
                reflectance: 0.2,
                ..default()
            }),
            glow: materials.add(StandardMaterial {
                // Above white, so tone mapping doesn't turn it grey.
                base_color: Color::linear_rgb(2.5, 2.5, 2.5),
                unlit: true,
                ..default()
            }),
        }
    }
}

/// What a system needs to spawn props.
#[derive(SystemParam)]
pub struct Props<'w, 's> {
    pub commands: Commands<'w, 's>,
    meshes: ResMut<'w, Assets<Mesh>>,
    materials: Res<'w, PropMaterials>,
}

impl Props<'_, '_> {
    /// Spawns something that is only there to be seen.
    pub fn spawn(
        &mut self,
        name: &'static str,
        parts: &[Part],
        at: Transform,
    ) -> EntityCommands<'_> {
        self.commands.spawn((
            Name::new(name),
            Mesh3d(self.meshes.add(build_mesh(parts))),
            MeshMaterial3d(self.materials.matte.clone()),
            at,
        ))
    }

    pub fn spawn_glowing(&mut self, name: &'static str, parts: &[Part], at: Transform) {
        let glow = self.materials.glow.clone();
        self.spawn(name, parts, at)
            .insert((MeshMaterial3d(glow), bevy::light::NotShadowCaster));
    }

    /// Spawns something solid. Each part blocks as the cuboid it fits in.
    pub fn spawn_solid(
        &mut self,
        name: &'static str,
        parts: &[Part],
        at: Transform,
    ) -> EntityCommands<'_> {
        let mut entity = self.spawn(name, parts, at);
        entity.insert((RigidBody::Static, solid(parts)));
        entity
    }
}

/// A collider with a cuboid for each part.
pub fn solid(parts: &[Part]) -> Collider {
    Collider::compound(
        parts
            .iter()
            .map(|part| {
                let Vec3 { x, y, z } = part.size;
                (part.offset, part.rotation, Collider::cuboid(x, y, z))
            })
            .collect(),
    )
}

/// A cuboid part from its size and centre.
pub fn block(size: [f32; 3], [x, y, z]: [f32; 3], color: Color) -> Part {
    Part::new(PartShape::Cuboid, size.into(), color).at(x, y, z)
}

/// Like [`block`], with soft edges.
pub fn soft_block(size: [f32; 3], [x, y, z]: [f32; 3], color: Color) -> Part {
    let size = Vec3::from(size);
    let radius = (size.min_element() * 0.3).min(0.03);
    Part::new(PartShape::RoundedCuboid { radius }, size, color).at(x, y, z)
}
