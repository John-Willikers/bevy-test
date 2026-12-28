//! The 96 kinds of items: 12 for each department, in department order.

use avian3d::prelude::Collider;
use bevy::prelude::*;

use crate::core::{Department, ItemKind, KINDS_PER_DEPARTMENT, PackingBox};
use ColliderShape::*;
use Department::*;

pub const KIND_COUNT: usize = Department::COUNT * KINDS_PER_DEPARTMENT;

/// The collider's shape. It fills the kind's size; round shapes stand
/// upright, along the Y axis, and need an equal width and depth.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ColliderShape {
    Cuboid,
    Sphere,
    Cylinder,
    Cone,
    /// Narrower at the bottom: 0.4 times the width at the top.
    Taper,
    /// Needs a height of at least the width.
    Capsule,
}

#[derive(Debug, Clone, Copy)]
pub struct ItemDef {
    pub name: &'static str,
    pub department: Department,
    pub shape: ColliderShape,
    /// Full width, height and depth in metres, centred on the item's origin.
    pub size: Vec3,
}

impl ItemDef {
    pub fn collider(&self) -> Collider {
        let Vec3 { x, y, z } = self.size;
        let radius = x / 2.0;
        match self.shape {
            ColliderShape::Cuboid => Collider::cuboid(x, y, z),
            ColliderShape::Sphere => Collider::sphere(radius),
            ColliderShape::Cylinder => faceted(radius, radius, y),
            ColliderShape::Cone => faceted(radius, 0.0, y),
            ColliderShape::Taper => faceted(radius * 0.4, radius, y),
            ColliderShape::Capsule => Collider::capsule(radius, y - x),
        }
    }
}

/// A cylinder or cone with flat sides. A truly round one never comes to rest
/// on its side: the physics engine keeps it creeping across the floor.
fn faceted(bottom_radius: f32, top_radius: f32, height: f32) -> Collider {
    const SIDES: usize = 12;

    let points: Vec<Vec3> = (0..SIDES)
        .flat_map(|side| {
            let (sin, cos) = (std::f32::consts::TAU * side as f32 / SIDES as f32).sin_cos();
            [(bottom_radius, -0.5), (top_radius, 0.5)]
                .map(|(radius, y)| Vec3::new(radius * cos, height * y, radius * sin))
        })
        .collect();
    Collider::convex_hull(&points).expect("the points span a solid")
}

impl ItemKind {
    /// Every kind, in catalogue order.
    pub fn all() -> impl Iterator<Item = Self> {
        (0..KIND_COUNT as u8).map(Self)
    }

    pub fn def(self) -> &'static ItemDef {
        &CATALOGUE[self.0 as usize]
    }

    pub fn name(self) -> &'static str {
        self.def().name
    }

    pub fn department(self) -> Department {
        self.def().department
    }
}

impl PackingBox {
    /// The department the box belongs to, once a kind has claimed it.
    #[allow(dead_code)] // For packing, shelving and the UI.
    pub fn department(&self) -> Option<Department> {
        self.kind.map(ItemKind::department)
    }
}

const fn item(
    name: &'static str,
    department: Department,
    shape: ColliderShape,
    size: [f32; 3],
) -> ItemDef {
    ItemDef {
        name,
        department,
        shape,
        size: Vec3::from_array(size),
    }
}

#[rustfmt::skip]
pub static CATALOGUE: [ItemDef; KIND_COUNT] = [
    item("Apple", Produce, Sphere, [0.13, 0.13, 0.13]),
    item("Banana Bunch", Produce, Cuboid, [0.22, 0.10, 0.16]),
    item("Carrot", Produce, Taper, [0.09, 0.26, 0.09]),
    item("Broccoli", Produce, Cylinder, [0.16, 0.18, 0.16]),
    item("Tomato", Produce, Cylinder, [0.13, 0.10, 0.13]),
    item("Eggplant", Produce, Capsule, [0.11, 0.25, 0.11]),
    item("Corn Cob", Produce, Capsule, [0.09, 0.27, 0.09]),
    item("Pumpkin", Produce, Cylinder, [0.24, 0.20, 0.24]),
    item("Strawberry", Produce, Taper, [0.11, 0.13, 0.11]),
    item("Pineapple", Produce, Cylinder, [0.14, 0.29, 0.14]),
    item("Watermelon Slice", Produce, Cuboid, [0.26, 0.15, 0.08]),
    item("Mushroom", Produce, Cylinder, [0.14, 0.13, 0.14]),

    item("Bread Loaf", Bakery, Cuboid, [0.26, 0.15, 0.14]),
    item("Baguette", Bakery, Capsule, [0.08, 0.30, 0.08]),
    item("Croissant", Bakery, Cuboid, [0.20, 0.09, 0.13]),
    item("Donut", Bakery, Cylinder, [0.16, 0.07, 0.16]),
    item("Cupcake", Bakery, Cylinder, [0.12, 0.15, 0.12]),
    item("Pretzel", Bakery, Cuboid, [0.20, 0.06, 0.16]),
    item("Birthday Cake", Bakery, Cylinder, [0.24, 0.22, 0.24]),
    item("Cherry Pie", Bakery, Cylinder, [0.24, 0.08, 0.24]),
    item("Cookie", Bakery, Cylinder, [0.14, 0.06, 0.14]),
    item("Cinnamon Roll", Bakery, Cylinder, [0.15, 0.09, 0.15]),
    item("Cake Slice", Bakery, Cuboid, [0.12, 0.14, 0.18]),
    item("Gingerbread Person", Bakery, Cuboid, [0.17, 0.22, 0.06]),

    item("Soup Can", Pantry, Cylinder, [0.12, 0.17, 0.12]),
    item("Cereal Box", Pantry, Cuboid, [0.20, 0.28, 0.08]),
    item("Jam Jar", Pantry, Cylinder, [0.12, 0.14, 0.12]),
    item("Honey Bear", Pantry, Cylinder, [0.12, 0.22, 0.12]),
    item("Flour Sack", Pantry, Cuboid, [0.18, 0.24, 0.12]),
    item("Pasta Box", Pantry, Cuboid, [0.11, 0.28, 0.07]),
    item("Ketchup Bottle", Pantry, Cylinder, [0.10, 0.25, 0.10]),
    item("Tuna Tin", Pantry, Cylinder, [0.15, 0.06, 0.15]),
    item("Egg Carton", Pantry, Cuboid, [0.28, 0.09, 0.12]),
    item("Pickle Jar", Pantry, Cylinder, [0.15, 0.21, 0.15]),
    item("Chocolate Bar", Pantry, Cuboid, [0.11, 0.06, 0.22]),
    item("Popcorn Bucket", Pantry, Cylinder, [0.18, 0.23, 0.18]),

    item("Milk Carton", Drinks, Cuboid, [0.12, 0.26, 0.12]),
    item("Soda Can", Drinks, Cylinder, [0.09, 0.16, 0.09]),
    item("Water Bottle", Drinks, Cylinder, [0.09, 0.27, 0.09]),
    item("Juice Box", Drinks, Cuboid, [0.10, 0.17, 0.07]),
    item("Milk Jug", Drinks, Cuboid, [0.17, 0.27, 0.15]),
    item("Coffee Cup", Drinks, Cylinder, [0.11, 0.19, 0.11]),
    item("Bubble Tea", Drinks, Cylinder, [0.12, 0.25, 0.12]),
    item("Tea Box", Drinks, Cuboid, [0.17, 0.11, 0.11]),
    item("Lemonade Pitcher", Drinks, Cuboid, [0.22, 0.25, 0.15]),
    item("Coconut Drink", Drinks, Cylinder, [0.17, 0.20, 0.17]),
    item("Six-Pack", Drinks, Cuboid, [0.27, 0.17, 0.18]),
    item("Soda Bottle", Drinks, Cylinder, [0.12, 0.30, 0.12]),

    item("Frying Pan", Kitchen, Cuboid, [0.18, 0.07, 0.30]),
    item("Cooking Pot", Kitchen, Cuboid, [0.27, 0.18, 0.20]),
    item("Mug", Kitchen, Cuboid, [0.16, 0.13, 0.12]),
    item("Teapot", Kitchen, Cuboid, [0.26, 0.18, 0.17]),
    item("Rolling Pin", Kitchen, Cylinder, [0.08, 0.30, 0.08]),
    item("Whisk", Kitchen, Capsule, [0.10, 0.28, 0.10]),
    item("Spatula", Kitchen, Cuboid, [0.10, 0.30, 0.06]),
    item("Mixing Bowl", Kitchen, Cylinder, [0.25, 0.13, 0.25]),
    item("Toaster", Kitchen, Cuboid, [0.25, 0.18, 0.15]),
    item("Oven Mitt", Kitchen, Cuboid, [0.18, 0.25, 0.08]),
    item("Cutting Board", Kitchen, Cuboid, [0.20, 0.30, 0.06]),
    item("Salt Shaker", Kitchen, Cylinder, [0.09, 0.15, 0.09]),

    item("Rubber Duck", BathroomCleaning, Cuboid, [0.14, 0.15, 0.17]),
    item("Toilet Paper", BathroomCleaning, Cylinder, [0.15, 0.14, 0.15]),
    item("Shampoo Bottle", BathroomCleaning, Cylinder, [0.10, 0.24, 0.10]),
    item("Soap Bar", BathroomCleaning, Cuboid, [0.15, 0.07, 0.10]),
    item("Toothbrush", BathroomCleaning, Cuboid, [0.06, 0.27, 0.06]),
    item("Toothpaste", BathroomCleaning, Cuboid, [0.09, 0.24, 0.07]),
    item("Spray Bottle", BathroomCleaning, Cuboid, [0.16, 0.28, 0.10]),
    item("Sponge", BathroomCleaning, Cuboid, [0.17, 0.08, 0.12]),
    item("Bucket", BathroomCleaning, Cylinder, [0.24, 0.23, 0.24]),
    item("Scrub Brush", BathroomCleaning, Cuboid, [0.22, 0.11, 0.09]),
    item("Plunger", BathroomCleaning, Cylinder, [0.16, 0.30, 0.16]),
    item("Folded Towel", BathroomCleaning, Cuboid, [0.24, 0.10, 0.18]),

    item("Teddy Bear", Toys, Cuboid, [0.20, 0.27, 0.16]),
    item("Toy Car", Toys, Cuboid, [0.13, 0.11, 0.23]),
    item("Beach Ball", Toys, Sphere, [0.24, 0.24, 0.24]),
    item("Alphabet Block", Toys, Cuboid, [0.13, 0.13, 0.13]),
    item("Stacking Rings", Toys, Cylinder, [0.18, 0.22, 0.18]),
    item("Toy Rocket", Toys, Cylinder, [0.15, 0.29, 0.15]),
    item("Robot", Toys, Cuboid, [0.18, 0.25, 0.13]),
    item("Spinning Top", Toys, Cylinder, [0.16, 0.17, 0.16]),
    item("Toy Train", Toys, Cuboid, [0.12, 0.17, 0.25]),
    item("Toy Dinosaur", Toys, Cuboid, [0.13, 0.22, 0.27]),
    item("Toy Drum", Toys, Cylinder, [0.20, 0.15, 0.20]),
    item("Toy Boat", Toys, Cuboid, [0.13, 0.24, 0.24]),

    item("Pencil", StationeryGarden, Cylinder, [0.06, 0.28, 0.06]),
    item("Notebook", StationeryGarden, Cuboid, [0.19, 0.06, 0.25]),
    item("Scissors", StationeryGarden, Cuboid, [0.14, 0.24, 0.06]),
    item("Tape Dispenser", StationeryGarden, Cuboid, [0.09, 0.12, 0.20]),
    item("Glue Bottle", StationeryGarden, Cylinder, [0.09, 0.21, 0.09]),
    item("Stapler", StationeryGarden, Cuboid, [0.08, 0.10, 0.21]),
    item("Crayon Box", StationeryGarden, Cuboid, [0.14, 0.18, 0.07]),
    item("Watering Can", StationeryGarden, Cuboid, [0.28, 0.20, 0.15]),
    item("Flower Pot", StationeryGarden, Cylinder, [0.18, 0.26, 0.18]),
    item("Garden Trowel", StationeryGarden, Cuboid, [0.10, 0.29, 0.07]),
    item("Cactus", StationeryGarden, Cylinder, [0.16, 0.24, 0.16]),
    item("Birdhouse", StationeryGarden, Cuboid, [0.20, 0.27, 0.18]),
];

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use avian3d::prelude::SimpleCollider;

    use super::*;

    const MAX_SIDE: f32 = 0.3;

    #[test]
    fn every_department_has_twelve_kinds_in_order() {
        for department in Department::ALL {
            let count = CATALOGUE
                .iter()
                .filter(|def| def.department == department)
                .count();
            assert_eq!(count, 12, "{}", department.name());
        }
        assert!(CATALOGUE.is_sorted_by_key(|def| def.department.index()));
    }

    #[test]
    fn names_are_unique() {
        let mut names = HashSet::new();
        for def in &CATALOGUE {
            assert!(names.insert(def.name), "{} is there twice", def.name);
        }
    }

    #[test]
    fn sizes_are_within_the_limit() {
        for def in &CATALOGUE {
            assert!(def.size.min_element() > 0.0, "{}", def.name);
            assert!(def.size.max_element() <= MAX_SIDE, "{}", def.name);
        }
    }

    #[test]
    fn colliders_fill_their_size() {
        for def in &CATALOGUE {
            let size = def.collider().aabb(Vec3::ZERO, Quat::IDENTITY, 0.0).size();
            assert!(
                (size - def.size).abs().max_element() < 0.001,
                "{} is {}, but its collider is {size}",
                def.name,
                def.size
            );
        }
    }
}
