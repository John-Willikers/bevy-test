//! Where everything stands. The floor is at y = 0 and its centre is the
//! origin; -Z is north. The loading door is in the south wall.

use bevy::prelude::*;

/// Inside width, height and depth of the room.
pub const ROOM: Vec3 = Vec3::new(40.0, 6.0, 30.0);

/// The corners that hold a potted plant.
pub const PLANTS: [Vec2; 4] = [
    Vec2::new(-19.3, -14.3),
    Vec2::new(19.3, -14.3),
    Vec2::new(-19.3, 14.3),
    Vec2::new(19.3, 14.3),
];
pub const PLANT_SIZE: f32 = 0.8;

/// The stack of crates beside the loading door.
pub const CRATES: Vec2 = Vec2::new(4.4, 14.2);
pub const CRATES_SIZE: Vec2 = Vec2::new(2.2, 1.2);

/// A point on the floor, as a position in the room.
pub fn on_floor(point: Vec2) -> Transform {
    Transform::from_xyz(point.x, 0.0, point.y)
}
