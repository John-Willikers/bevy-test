//! The department areas: two shelves each, below a hanging sign.

use bevy::prelude::*;

use super::{layout::*, lettering::sign, packing_box::place_target, props::*};
use crate::{
    core::{BoxSpot, Department, Shelf},
    models::Part,
};

const BOARD: f32 = 0.03;
const SIDE: f32 = 0.03;
const BACK: f32 = 0.02;

pub fn spawn_shelves(mut props: Props) {
    for department in Department::ALL {
        let area = department_area(department);
        let parts = shelf_parts(department.color());
        let closed = [parts.clone(), gaps()].concat();
        for index in 0..SHELVES_PER_AREA {
            let at = area * shelf_in_area(index);
            let shelf = props
                .spawn_solid("Shelf", &parts, at)
                .insert((Shelf { department, index }, solid(&closed)))
                .id();
            for level in 0..SHELF_LEVELS {
                props.commands.spawn((
                    Name::new("Box Spot"),
                    BoxSpot {
                        shelf,
                        level,
                        packing_box: None,
                    },
                    at * box_spot_in_shelf(level),
                    place_target(),
                ));
            }
        }
        spawn_floor_mat(&mut props, area, department.color());
        spawn_sign(&mut props, area, department);
    }
}

fn shelf_parts(color: Color) -> Vec<Part> {
    let Vec3 { x, y, z } = SHELF_SIZE;
    // Halfway to white, so the boxes stand out against it.
    let pale = color.mix(&Color::WHITE, 0.5);
    let inside = x - 2.0 * SIDE;
    let mut parts = vec![
        block([SIDE, y, z], [(SIDE - x) / 2.0, y / 2.0, 0.0], color),
        block([SIDE, y, z], [(x - SIDE) / 2.0, y / 2.0, 0.0], color),
        block([inside, y, BACK], [0.0, y / 2.0, (BACK - z) / 2.0], pale),
        block(
            [inside, BOARD, z - BACK],
            [0.0, y - BOARD / 2.0, BACK / 2.0],
            color,
        ),
        // The plinth below the lowest board.
        block(
            [inside, level_height(0) - BOARD, z - BACK - 0.04],
            [0.0, (level_height(0) - BOARD) / 2.0, (BACK - 0.04) / 2.0],
            color,
        ),
    ];
    for level in 0..SHELF_LEVELS {
        parts.push(block(
            [inside, BOARD, z - BACK],
            [0.0, level_height(level) - BOARD / 2.0, BACK / 2.0],
            WOOD,
        ));
    }
    parts
}

/// The narrow gaps behind and beside a shelf. They are solid, so no item gets
/// stuck in them.
fn gaps() -> Vec<Part> {
    let Vec3 { x, y, z } = SHELF_SIZE;
    let (side, back) = (SHELF_GAP / 2.0, SHELF_FROM_WALL);
    vec![
        block(
            [x + SHELF_GAP, y, back],
            [0.0, y / 2.0, -(z + back) / 2.0],
            WOOD,
        ),
        block([side, y, z], [-(x + side) / 2.0, y / 2.0, 0.0], WOOD),
        block([side, y, z], [(x + side) / 2.0, y / 2.0, 0.0], WOOD),
    ]
}

fn spawn_floor_mat(props: &mut Props, area: Transform, color: Color) {
    let (width, depth) = (AREA_SIZE.x, AREA_SIZE.y);
    let mat = [
        block([width, 0.004, depth], [0.0, 0.002, depth / 2.0], CREAM),
        block(
            [width - 0.2, 0.004, depth - 0.1],
            [0.0, 0.004, depth / 2.0 - 0.05],
            color,
        ),
    ];
    props.spawn("Department Mat", &mat, area);
}

/// Hangs above the front of the shelves, turned to face the station.
fn spawn_sign(props: &mut Props, area: Transform, department: Department) {
    const SIZE: Vec2 = Vec2::new(3.4, 1.15);
    const HEIGHT: f32 = 3.45;

    // Long names go on two lines of about the same length.
    let name = department.name().to_uppercase();
    let text = match name.split_once(" & ") {
        Some((first, second)) if first.len() > second.len() => format!("{first}\n& {second}"),
        Some((first, second)) => format!("{first} &\n{second}"),
        None => name,
    };
    let mut parts = sign(&text, SIZE, department.color());
    let rod = ROOM.y - HEIGHT - SIZE.y / 2.0;
    for side in [-1.0, 1.0] {
        parts.push(block(
            [0.03, rod, 0.03],
            [side * SIZE.x * 0.38, (SIZE.y + rod) / 2.0, 0.0],
            INK,
        ));
    }

    let mut at = area * Transform::from_xyz(0.0, HEIGHT, 1.3);
    let to_station = Vec3::new(STATION.x, HEIGHT, STATION.y) - at.translation;
    // The front of a transform is -Z, but the text is on +Z.
    at.look_to(-to_station, Vec3::Y);
    props.spawn_solid("Department Sign", &parts, at);
}
