//! Where everything stands. The floor is at y = 0 and its centre is the
//! origin; -Z is north. The loading door is in the south wall.

use bevy::prelude::*;

/// Inside width, height and depth of the room.
pub const ROOM: Vec3 = Vec3::new(40.0, 6.0, 30.0);

/// Outside width, height and depth of a packing box.
pub const BOX_SIZE: Vec3 = Vec3::new(1.1, 0.2, 0.36);

/// The middle of the fully upgraded packing station. The player works from
/// its south side, or from the north once the back tier is there.
pub const STATION: Vec2 = Vec2::ZERO;
/// Width and depth of the fully upgraded table.
pub const STATION_SIZE: Vec2 = Vec2::new(
    STATION_SUPPLIES_WIDTH + SLOTS_PER_TIER as f32 * STATION_SECTION.x,
    2.0 * STATION_SECTION.y,
);
/// The end of the table that holds the tape and cardboard.
pub const STATION_SUPPLIES_WIDTH: f32 = 1.0;
/// Width and depth of the piece of table for one slot.
pub const STATION_SECTION: Vec2 = Vec2::new(1.24, 0.48);
pub const SLOTS_PER_TIER: u8 = 4;
/// Heights of the two tiers of the table.
pub const FRONT_TIER: f32 = 0.75;
pub const BACK_TIER: f32 = 1.0;

/// The middle of the pallet for finished boxes.
pub const PALLET: Vec2 = Vec2::new(7.3, 0.0);
pub const PALLET_SIZE: Vec2 = Vec2::new(2.4, 1.3);
pub const PALLET_SPOTS: u8 = 6;

/// The shop counter. Its front is turned towards the station.
pub const COUNTER: Vec2 = Vec2::new(-7.6, -3.5);
pub const COUNTER_SIZE: Vec2 = Vec2::new(2.2, 0.7);
pub const COUNTER_YAW: f32 = 0.96;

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

/// Where a box stands on the packing station. The first four slots are the
/// front tier, from the supplies outwards; the others are behind them.
pub fn station_slot(index: u8) -> Transform {
    let (tier, column) = (index / SLOTS_PER_TIER, index % SLOTS_PER_TIER);
    let left = STATION.x - STATION_SIZE.x / 2.0 + STATION_SUPPLIES_WIDTH;
    let (height, side) = if tier == 0 {
        (FRONT_TIER, 0.5)
    } else {
        (BACK_TIER, -0.5)
    };
    Transform::from_xyz(
        left + (column as f32 + 0.5) * STATION_SECTION.x,
        height,
        STATION.y + side * STATION_SECTION.y,
    )
}
