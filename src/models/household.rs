//! Recipes for Kitchen, Bathroom & Cleaning, Toys and Stationery & Garden.
//!
//! In these recipes `y` is the height above the item's underside, and the
//! front faces +Z.

mod bathroom;
mod kitchen;
mod stationery;
mod toys;

use bevy::prelude::*;

use super::{Part, PartShape, placeholder};
use crate::core::{Department, ItemKind};

/// Returns the kind's own model, or the placeholder if it has none.
pub fn recipe(kind: ItemKind) -> Vec<Part> {
    let parts = match kind.department() {
        Department::Kitchen => kitchen::recipe(kind.name()),
        Department::BathroomCleaning => bathroom::recipe(kind.name()),
        Department::Toys => toys::recipe(kind.name()),
        Department::StationeryGarden => stationery::recipe(kind.name()),
        _ => None,
    };
    let Some(mut parts) = parts else {
        return placeholder(kind);
    };
    for part in &mut parts {
        part.offset.y -= kind.def().size.y / 2.0;
    }
    parts
}

const WHITE: Color = Color::srgb(0.99, 0.97, 0.94);
const CREAM: Color = Color::srgb(0.99, 0.90, 0.74);
const STEEL: Color = Color::srgb(0.74, 0.78, 0.85);
const DARK: Color = Color::srgb(0.27, 0.22, 0.30);
const WOOD: Color = Color::srgb(0.88, 0.66, 0.43);
const BROWN: Color = Color::srgb(0.58, 0.38, 0.27);
const RED: Color = Color::srgb(0.95, 0.40, 0.40);
const ORANGE: Color = Color::srgb(0.99, 0.62, 0.30);
const YELLOW: Color = Color::srgb(0.99, 0.84, 0.35);
const GREEN: Color = Color::srgb(0.47, 0.80, 0.47);
const MINT: Color = Color::srgb(0.50, 0.87, 0.76);
const SKY: Color = Color::srgb(0.60, 0.84, 0.98);
const BLUE: Color = Color::srgb(0.38, 0.60, 0.95);
const PURPLE: Color = Color::srgb(0.70, 0.54, 0.93);
const PINK: Color = Color::srgb(0.98, 0.60, 0.74);

fn cuboid(width: f32, height: f32, depth: f32, color: Color) -> Part {
    Part::new(PartShape::Cuboid, Vec3::new(width, height, depth), color)
}

fn rounded(width: f32, height: f32, depth: f32, radius: f32, color: Color) -> Part {
    let shape = PartShape::RoundedCuboid { radius };
    Part::new(shape, Vec3::new(width, height, depth), color)
}

fn ellipsoid(width: f32, height: f32, depth: f32, color: Color) -> Part {
    Part::new(PartShape::Sphere, Vec3::new(width, height, depth), color)
}

fn ball(width: f32, color: Color) -> Part {
    ellipsoid(width, width, width, color)
}

fn cylinder(width: f32, height: f32, color: Color) -> Part {
    let size = Vec3::new(width, height, width);
    Part::new(PartShape::Cylinder, size, color)
}

/// A round part whose width changes from `bottom` to `top`.
fn tapered(bottom: f32, top: f32, height: f32, color: Color) -> Part {
    let shape = PartShape::Frustum { top: top / bottom };
    Part::new(shape, Vec3::new(bottom, height, bottom), color)
}

fn cone(width: f32, height: f32, color: Color) -> Part {
    Part::new(PartShape::Cone, Vec3::new(width, height, width), color)
}

fn capsule(width: f32, height: f32, color: Color) -> Part {
    Part::new(PartShape::Capsule, Vec3::new(width, height, width), color)
}

/// Lies flat, like a donut on a plate.
fn ring(width: f32, thickness: f32, color: Color) -> Part {
    let size = Vec3::new(width, thickness, width);
    Part::new(PartShape::Torus, size, color)
}

fn rot_x(degrees: f32) -> Quat {
    Quat::from_rotation_x(degrees.to_radians())
}

fn rot_y(degrees: f32) -> Quat {
    Quat::from_rotation_y(degrees.to_radians())
}

fn rot_z(degrees: f32) -> Quat {
    Quat::from_rotation_z(degrees.to_radians())
}

impl Part {
    /// Changes the depth, which squashes round parts.
    fn deep(mut self, depth: f32) -> Self {
        self.size.z = depth;
        self
    }
}

/// Where a face goes on an item.
struct Face {
    /// The middle of the face, on the item's surface.
    at: Vec3,
    /// The distance between the eyes.
    width: f32,
    /// The radius of the round surface it is on, or infinity for a flat one.
    curve: f32,
    /// How far the face looks down, in degrees.
    pitch: f32,
}

impl Face {
    fn new(y: f32, z: f32, width: f32) -> Self {
        Self {
            at: Vec3::new(0.0, y, z),
            width,
            curve: f32::INFINITY,
            pitch: 0.0,
        }
    }

    fn x(mut self, x: f32) -> Self {
        self.at.x = x;
        self
    }

    fn curve(mut self, radius: f32) -> Self {
        self.curve = radius;
        self
    }

    fn pitch(mut self, degrees: f32) -> Self {
        self.pitch = degrees;
        self
    }

    /// Puts a part on the surface, at `x` and `y` from the middle.
    fn place(&self, part: Part, x: f32, y: f32) -> Part {
        let angle = x / self.curve;
        let local = if self.curve.is_finite() {
            let (sin, cos) = angle.sin_cos();
            Vec3::new(self.curve * sin, y, self.curve * (cos - 1.0))
        } else {
            Vec3::new(x, y, 0.0)
        };
        // Sunk in, so that it stays within the item's size.
        let local = local - Vec3::Z * 0.0022;
        let pitch = rot_x(self.pitch);
        let offset = self.at + pitch * local;
        part.at(offset.x, offset.y, offset.z)
            .rotated(pitch * Quat::from_rotation_y(angle) * part.rotation)
    }

    /// Two eyes and a smile: 5 parts.
    fn smile(&self) -> Vec<Part> {
        let w = self.width;
        let eye = cylinder(w * 0.24, 0.006, DARK)
            .deep(w * 0.32)
            .rotated(rot_x(90.0));
        let lip = cuboid(w * 0.24, w * 0.09, 0.006, DARK);
        vec![
            self.place(eye, -w / 2.0, w * 0.15),
            self.place(eye, w / 2.0, w * 0.15),
            self.place(lip, 0.0, -w * 0.2),
            self.place(lip.rotated(rot_z(-45.0)), -w * 0.18, -w * 0.13),
            self.place(lip.rotated(rot_z(45.0)), w * 0.18, -w * 0.13),
        ]
    }

    /// Adds rosy cheeks: 7 parts.
    fn blushing_smile(&self) -> Vec<Part> {
        let w = self.width;
        let cheek = cylinder(w * 0.3, 0.0054, PINK)
            .deep(w * 0.2)
            .rotated(rot_x(90.0));
        let mut parts = self.smile();
        parts.push(self.place(cheek, -w * 0.72, -w * 0.15));
        parts.push(self.place(cheek, w * 0.72, -w * 0.15));
        parts
    }
}

/// Joins the parts of an item's body with its face.
fn with(mut body: Vec<Part>, extra: Vec<Part>) -> Vec<Part> {
    body.extend(extra);
    body
}

#[cfg(test)]
mod tests {
    use bevy::mesh::VertexAttributeValues;

    use super::*;
    use crate::models::build_mesh;

    const MAX_TRIANGLES: usize = 1500;

    fn modelled_kinds() -> impl Iterator<Item = ItemKind> {
        ItemKind::all().filter(|kind| {
            matches!(
                kind.department(),
                Department::Kitchen
                    | Department::BathroomCleaning
                    | Department::Toys
                    | Department::StationeryGarden
            )
        })
    }

    #[test]
    fn every_kind_has_its_own_model() {
        for kind in modelled_kinds() {
            // The placeholder has a single part.
            let parts = recipe(kind).len();
            assert!(
                (4..=12).contains(&parts),
                "{} has {parts} parts",
                kind.name()
            );
        }
    }

    #[test]
    fn models_stay_within_the_triangle_budget() {
        for kind in modelled_kinds() {
            let triangles = build_mesh(&recipe(kind)).indices().unwrap().len() / 3;
            assert!(
                triangles < MAX_TRIANGLES,
                "{} has {triangles} triangles",
                kind.name()
            );
        }
    }

    /// Otherwise items would float above the floor or sink into it.
    #[test]
    fn models_reach_every_side_of_their_collider() {
        const GAP: f32 = 0.007;

        let mut loose = Vec::new();
        for kind in modelled_kinds() {
            let mesh = build_mesh(&recipe(kind));
            let Some(VertexAttributeValues::Float32x3(positions)) =
                mesh.attribute(Mesh::ATTRIBUTE_POSITION)
            else {
                panic!("no positions");
            };
            let positions = positions.iter().copied().map(Vec3::from);
            let min = positions.clone().reduce(Vec3::min).unwrap();
            let max = positions.reduce(Vec3::max).unwrap();
            let half = kind.def().size / 2.0;
            // How far the model stays short of the collider on each side.
            let (low, high) = (min + half, half - max);
            if low.max(high).max_element() > GAP || low.min(high).min_element() < -0.001 {
                loose.push(format!("{}: {low} below, {high} above", kind.name()));
            }
        }
        assert!(loose.is_empty(), "too small:\n{}", loose.join("\n"));
    }
}
