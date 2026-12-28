//! Where everything stands. The floor is at y = 0 and its centre is the
//! origin; -Z is north. The loading door is in the south wall.

use std::f32::consts::{FRAC_PI_2, PI};

use bevy::prelude::*;

use crate::core::Department;

/// Inside width, height and depth of the room.
pub const ROOM: Vec3 = Vec3::new(40.0, 6.0, 30.0);

/// Width and height of the loading door, in the middle of the south wall.
pub const DOOR: Vec2 = Vec2::new(4.4, 3.4);
/// The width of the door with its frame, and the depth of the striped floor
/// in front of it.
const DOORWAY: Vec2 = Vec2::new(DOOR.x + 0.8, 1.6);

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

/// Width and depth of the floor in front of, and below, a department's
/// shelves. The areas stand against the walls.
pub const AREA_SIZE: Vec2 = Vec2::new(3.4, 1.7);
pub const SHELVES_PER_AREA: u8 = 2;
pub const SHELF_SIZE: Vec3 = Vec3::new(1.2, 2.4, 0.46);
pub const SHELF_LEVELS: u8 = 6;
/// Leaves room for the rail along the wall.
pub const SHELF_FROM_WALL: f32 = 0.07;
/// Between the two shelves of an area.
pub const SHELF_GAP: f32 = 0.06;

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

/// The middle of a department's area, at the wall, with +Z into the room.
/// Clockwise from the left of the loading door, in catalogue order.
pub fn department_area(department: Department) -> Transform {
    let (x, z) = (ROOM.x / 2.0, ROOM.z / 2.0);
    let (at, yaw) = match department {
        Department::Produce => (Vec2::new(-12.0, z), PI),
        Department::Bakery => (Vec2::new(-x, 0.0), FRAC_PI_2),
        Department::Pantry => (Vec2::new(-13.5, -z), 0.0),
        Department::Drinks => (Vec2::new(-4.5, -z), 0.0),
        Department::Kitchen => (Vec2::new(4.5, -z), 0.0),
        Department::BathroomCleaning => (Vec2::new(13.5, -z), 0.0),
        Department::Toys => (Vec2::new(x, 0.0), -FRAC_PI_2),
        Department::StationeryGarden => (Vec2::new(12.0, z), PI),
    };
    on_floor(at).with_rotation(Quat::from_rotation_y(yaw))
}

/// Relative to [`department_area`]. Shelf 0 is on the left.
pub fn shelf_in_area(index: u8) -> Transform {
    let x = (index as f32 - 0.5) * (SHELF_SIZE.x + SHELF_GAP);
    Transform::from_xyz(x, 0.0, SHELF_FROM_WALL + SHELF_SIZE.z / 2.0)
}

/// How high the top of a shelf's board is.
pub fn level_height(level: u8) -> f32 {
    0.1 + 0.4 * level as f32
}

/// Where a box stands, relative to the shelf. A little in front of the
/// middle, as the shelf has a back.
pub fn box_spot_in_shelf(level: u8) -> Transform {
    Transform::from_xyz(0.0, level_height(level), 0.02)
}

/// The floor below a turned object of this width and depth.
fn footprint(at: Transform, size: Vec2) -> Rect {
    let [x, z] = [Vec3::X * size.x, Vec3::Z * size.y].map(|side| (at.rotation * side).xz().abs());
    Rect::from_center_size(at.translation.xz(), x + z)
}

/// Everything the player walks up to. The station has its full size.
pub fn destinations() -> Vec<Rect> {
    let mut rects = vec![
        Rect::from_center_size(STATION, STATION_SIZE),
        Rect::from_center_size(PALLET, PALLET_SIZE),
        footprint(
            on_floor(COUNTER).with_rotation(Quat::from_rotation_y(COUNTER_YAW)),
            COUNTER_SIZE,
        ),
    ];
    rects.extend(Department::ALL.map(|department| {
        let area = department_area(department);
        footprint(
            area * Transform::from_xyz(0.0, 0.0, AREA_SIZE.y / 2.0),
            AREA_SIZE,
        )
    }));
    rects
}

/// The rectangles of floor that are left between everything.
pub fn open_areas() -> Vec<Rect> {
    /// More than half the diagonal of the largest item.
    const ITEM: f32 = 0.3;
    /// Keeps a path free around the places the player walks up to.
    const PATH: f32 = 0.8;

    let decorations = PLANTS
        .map(|at| Rect::from_center_size(at, Vec2::splat(PLANT_SIZE)))
        .into_iter()
        .chain([
            Rect::from_center_size(CRATES, CRATES_SIZE),
            Rect::from_center_size(Vec2::new(0.0, (ROOM.z - DOORWAY.y) / 2.0), DOORWAY),
        ]);
    let holes = destinations()
        .into_iter()
        .map(|rect| rect.inflate(PATH))
        .chain(decorations.map(|rect| rect.inflate(ITEM)));

    let room = Rect::from_center_size(Vec2::ZERO, ROOM.xz()).inflate(-ITEM);
    holes.fold(vec![room], |areas, hole| {
        areas
            .into_iter()
            .flat_map(|area| without(area, hole))
            .collect()
    })
}

/// Cuts a hole out of an area, which leaves up to four rectangles.
fn without(area: Rect, hole: Rect) -> Vec<Rect> {
    let hole = area.intersect(hole);
    if hole.is_empty() {
        return vec![area];
    }
    let rect = Rect::new;
    [
        rect(area.min.x, area.min.y, hole.min.x, area.max.y),
        rect(hole.max.x, area.min.y, area.max.x, area.max.y),
        rect(hole.min.x, area.min.y, hole.max.x, hole.min.y),
        rect(hole.min.x, hole.max.y, hole.max.x, area.max.y),
    ]
    .into_iter()
    .filter(|rest| !rest.is_empty())
    .collect()
}
