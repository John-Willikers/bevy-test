//! Recipes for Produce, Bakery, Pantry and Drinks. Fronts face +Z.

use std::f32::consts::{PI, TAU};

use bevy::prelude::*;

use super::{Part, PartShape, PartShape::*, placeholder};
use crate::core::ItemKind;

const WHITE: u32 = 0xfffaf0;
const CREAM: u32 = 0xffedc4;
const SILVER: u32 = 0xc9d3dc;
const RED: u32 = 0xf4524d;
const DARK_RED: u32 = 0xc92f3c;
const PINK: u32 = 0xff9cbb;
const ORANGE: u32 = 0xff9a3c;
const DARK_ORANGE: u32 = 0xe5742a;
const YELLOW: u32 = 0xffd84d;
const GREEN: u32 = 0x6cc561;
const DARK_GREEN: u32 = 0x3d8f4b;
const LIME: u32 = 0xbfe38a;
const BLUE: u32 = 0x58a6ee;

const PURPLE: u32 = 0x8a5cc2;
const CRUST: u32 = 0xe3a254;
const DARK_CRUST: u32 = 0xbf7636;
const BROWN: u32 = 0x8a5535;
const CHOCOLATE: u32 = 0x5c3626;
const INK: u32 = 0x33262b;

/// Match on `kind.name()` to give a kind its own model.
pub fn recipe(kind: ItemKind) -> Vec<Part> {
    match kind.name() {
        "Apple" => apple(),
        "Banana Bunch" => banana_bunch(),
        "Carrot" => carrot(),
        "Broccoli" => broccoli(),
        "Tomato" => tomato(),
        "Eggplant" => eggplant(),
        "Corn Cob" => corn_cob(),
        "Pumpkin" => pumpkin(),
        "Strawberry" => strawberry(),
        "Pineapple" => pineapple(),
        "Watermelon Slice" => watermelon_slice(),
        "Mushroom" => mushroom(),
        "Bread Loaf" => bread_loaf(),
        "Baguette" => baguette(),
        "Croissant" => croissant(),
        "Donut" => donut(),
        "Cupcake" => cupcake(),
        "Pretzel" => pretzel(),
        "Birthday Cake" => birthday_cake(),
        "Cherry Pie" => cherry_pie(),
        "Cookie" => cookie(),
        "Cinnamon Roll" => cinnamon_roll(),
        "Cake Slice" => cake_slice(),
        "Gingerbread Person" => gingerbread_person(),
        _ => placeholder(kind),
    }
}

/// A part `[width, height, depth]` in size, in an `0xRRGGBB` colour.
fn part(shape: PartShape, size: [f32; 3], color: u32) -> Part {
    let [_, r, g, b] = color.to_be_bytes();
    Part::new(shape, size.into(), Color::srgb_u8(r, g, b))
}

/// A part with a round base.
fn round(shape: PartShape, width: f32, height: f32, color: u32) -> Part {
    part(shape, [width, height, width], color)
}

fn turn_x(degrees: f32) -> Quat {
    Quat::from_rotation_x(degrees.to_radians())
}

fn turn_y(degrees: f32) -> Quat {
    Quat::from_rotation_y(degrees.to_radians())
}

fn turn_z(degrees: f32) -> Quat {
    Quat::from_rotation_z(degrees.to_radians())
}

/// Eyes and a smile on a front that curves back with `radius`; pass
/// `f32::INFINITY` for a flat front. `z` is the front's middle.
fn small_face(y: f32, z: f32, radius: f32, scale: f32) -> [Part; 3] {
    let x = 0.02 * scale;
    let eye = |x: f32| {
        part(Sphere, [0.013 * scale, 0.017 * scale, 0.008], INK).at(x, y, z - x * x / radius / 2.0)
    };
    let smile = [0.02 * scale, 0.011 * scale, 0.006];
    [
        eye(-x),
        eye(x),
        part(Slice { degrees: 180.0 }, smile, INK)
            .rotated(turn_z(180.0))
            .at(0.0, y - 0.011 * scale, z),
    ]
}

/// [`small_face`] with rosy cheeks.
fn face(y: f32, z: f32, radius: f32, scale: f32) -> Vec<Part> {
    let x = 0.036 * scale;
    let cheek = |x: f32| {
        part(Sphere, [0.015 * scale, 0.010 * scale, 0.006], PINK)
            .rotated(Quat::from_rotation_y(x / radius))
            .at(x, y - 0.012 * scale, z - x * x / radius / 2.0)
    };
    let mut parts = small_face(y, z, radius, scale).to_vec();
    parts.extend([cheek(-x), cheek(x)]);
    parts
}

/// A star of thin leaves, lying flat; each part makes two opposite leaves.
fn star(parts: usize, y: f32, size: [f32; 3], color: u32) -> impl Iterator<Item = Part> {
    (0..parts).map(move |index| {
        part(Sphere, size, color)
            .rotated(Quat::from_rotation_y(PI * index as f32 / parts as f32))
            .at(0.0, y, 0.0)
    })
}

/// `count` turns, evenly spaced round the Y axis, with the first at `start`
/// degrees from the front.
fn turns(count: usize, start: f32) -> impl Iterator<Item = Quat> {
    (0..count).map(move |index| {
        Quat::from_rotation_y(start.to_radians() + TAU * index as f32 / count as f32)
    })
}

/// Moves a part made for the front round the Y axis.
fn around(part: Part, turn: Quat) -> Part {
    Part {
        offset: turn * part.offset,
        rotation: turn * part.rotation,
        ..part
    }
}

// ---------------------------------------------------------------------------
// Produce

fn apple() -> Vec<Part> {
    let mut parts = vec![
        round(Sphere, 0.100, 0.086, RED).at(0.0, -0.022, 0.0),
        round(Sphere, 0.124, 0.090, RED).at(0.0, -0.002, 0.0),
        round(Cylinder, 0.012, 0.034, BROWN)
            .rotated(turn_z(-10.0))
            .at(0.0, 0.047, 0.0),
        part(Sphere, [0.046, 0.012, 0.026], GREEN)
            .rotated(turn_z(20.0))
            .at(0.024, 0.052, 0.0),
    ];
    parts.extend(face(0.010, 0.060, 0.062, 1.1));
    parts
}

fn banana_bunch() -> Vec<Part> {
    let mut parts = vec![
        part(Cylinder, [0.030, 0.026, 0.078], BROWN)
            .rotated(turn_z(30.0))
            .at(-0.090, 0.029, 0.0),
    ];
    for (z, turn, color) in [
        (-0.048, 10.0, 0xf6c83a),
        (0.0, 0.0, YELLOW),
        (0.048, -10.0, 0xf6c83a),
    ] {
        let turn = turn_y(turn);
        let place = |part: Part| Part {
            offset: turn * part.offset + Vec3::new(0.0035, 0.0, z),
            rotation: turn * part.rotation,
            ..part
        };
        parts.extend([
            place(
                round(Capsule, 0.040, 0.105, color)
                    .rotated(turn_z(90.0))
                    .at(0.0, -0.030, 0.0),
            ),
            place(
                round(Capsule, 0.034, 0.090, color)
                    .rotated(turn_z(48.0))
                    .at(-0.062, -0.005, 0.0),
            ),
            place(
                round(Capsule, 0.034, 0.090, color)
                    .rotated(turn_z(-48.0))
                    .at(0.062, -0.005, 0.0),
            ),
        ]);
    }
    parts
}

fn carrot() -> Vec<Part> {
    let mut parts = vec![
        round(Sphere, 0.034, 0.034, ORANGE).at(0.0, -0.113, 0.0),
        round(Frustum { top: 2.6 }, 0.034, 0.150, ORANGE).at(0.0, -0.040, 0.0),
        round(Dome, 0.0885, 0.028, ORANGE).at(0.0, 0.049, 0.0),
        round(Cylinder, 0.060, 0.005, DARK_ORANGE).at(0.0, -0.055, 0.0),
        round(Cylinder, 0.080, 0.005, DARK_ORANGE).at(0.0, 0.0, 0.0),
        round(Sphere, 0.028, 0.085, GREEN).at(0.0, 0.087, 0.0),
    ];
    parts.extend(turns(3, 0.0).map(|turn| {
        let leaf = round(Sphere, 0.024, 0.068, DARK_GREEN)
            .rotated(turn_x(28.0))
            .at(0.0, 0.082, 0.020);
        around(leaf, turn)
    }));
    parts
}

fn broccoli() -> Vec<Part> {
    let mut parts = vec![
        round(Frustum { top: 1.3 }, 0.072, 0.100, LIME).at(0.0, -0.040, 0.0),
        round(Sphere, 0.100, 0.090, GREEN).at(0.0, 0.045, 0.0),
    ];
    parts.extend(turns(5, 36.0).map(|turn| {
        around(
            round(Sphere, 0.068, 0.064, 0x56b152).at(0.0, 0.018, 0.046),
            turn,
        )
    }));
    parts.extend(small_face(-0.048, 0.040, 0.040, 1.0));
    parts
}

fn tomato() -> Vec<Part> {
    let mut parts = vec![
        round(Sphere, 0.130, 0.088, RED).at(0.0, -0.006, 0.0),
        round(Cylinder, 0.014, 0.024, DARK_GREEN).at(0.0, 0.038, 0.0),
    ];
    parts.extend(star(3, 0.037, [0.090, 0.010, 0.020], GREEN));
    parts
}

fn eggplant() -> Vec<Part> {
    let mut parts = vec![
        round(Sphere, 0.110, 0.140, PURPLE).at(0.0, -0.055, 0.0),
        round(Capsule, 0.080, 0.165, PURPLE).at(0.0, 0.010, 0.0),
        round(Dome, 0.094, 0.040, GREEN).at(0.0, 0.082, 0.0),
        round(Cylinder, 0.024, 0.034, DARK_GREEN).at(0.0, 0.108, 0.0),
    ];

    parts.extend(face(-0.045, 0.0525, 0.055, 1.0));
    parts
}

fn corn_cob() -> Vec<Part> {
    let mut parts = vec![
        round(Capsule, 0.078, 0.215, YELLOW).at(0.0, 0.0275, 0.0),
        round(Cylinder, 0.034, 0.030, LIME).at(0.0, -0.120, 0.0),
    ];
    // Rows of kernels: each part makes two opposite rows.
    parts.extend([0.0, 45.0, 90.0, 135.0].map(|degrees| {
        part(Cylinder, [0.087, 0.128, 0.020], 0xffc531)
            .rotated(turn_y(degrees))
            .at(0.0, 0.041, 0.0)
    }));
    parts.extend(
        [0.018, 0.048, 0.078].map(|y| round(Cylinder, 0.0865, 0.006, 0xe8a324).at(0.0, y, 0.0)),
    );
    parts.extend(turns(3, 60.0).map(|turn| {
        let leaf = part(Sphere, [0.066, 0.150, 0.022], GREEN)
            .rotated(turn_x(7.0))
            .at(0.0, -0.052, 0.024);
        around(leaf, turn)
    }));
    parts
}

fn pumpkin() -> Vec<Part> {
    let mut parts = vec![
        round(Sphere, 0.228, 0.160, ORANGE).at(0.0, -0.020, 0.0),
        round(Frustum { top: 0.7 }, 0.044, 0.050, DARK_GREEN)
            .rotated(turn_z(-8.0))
            .at(0.0, 0.074, 0.0),
    ];
    // Upright rings that show as grooves, clear of the face.
    parts.extend([30.0, 90.0, 150.0].map(|degrees| {
        part(Torus, [0.238, 0.018, 0.166], DARK_ORANGE)
            .rotated(turn_y(degrees + 90.0) * turn_x(90.0))
            .at(0.0, -0.017, 0.0)
    }));
    parts.extend(small_face(-0.005, 0.112, 0.114, 2.1));
    parts
}

fn strawberry() -> Vec<Part> {
    let mut parts = vec![
        round(Sphere, 0.036, 0.036, RED).at(0.0, -0.047, 0.0),
        round(Frustum { top: 3.0 }, 0.036, 0.068, RED).at(0.0, -0.017, 0.0),
        round(Dome, 0.108, 0.032, RED).at(0.0, 0.033, 0.0),
        round(Cylinder, 0.012, 0.024, DARK_GREEN).at(0.0, 0.053, 0.0),
    ];
    parts.extend(star(2, 0.046, [0.096, 0.012, 0.028], GREEN));
    parts.extend(turns(2, 0.0).map(|turn| {
        around(
            part(Sphere, [0.010, 0.016, 0.008], YELLOW).at(0.0, -0.022, 0.034),
            turn,
        )
    }));
    parts.extend(turns(4, 40.0).map(|turn| {
        around(
            part(Sphere, [0.010, 0.016, 0.008], YELLOW).at(0.0, 0.006, 0.048),
            turn,
        )
    }));
    parts
}

fn pineapple() -> Vec<Part> {
    let mut parts = vec![
        round(Sphere, 0.132, 0.180, YELLOW).at(0.0, -0.055, 0.0),
        round(Cone, 0.044, 0.130, GREEN).at(0.0, 0.080, 0.0),
    ];
    // Tilted rings that criss-cross.
    parts.extend([0.0, 90.0, 180.0].map(|degrees| {
        part(Torus, [0.146, 0.010, 0.138], DARK_ORANGE)
            .rotated(turn_y(degrees) * turn_z(30.0))
            .at(0.0, -0.055, 0.0)
    }));
    parts.extend(turns(5, 0.0).map(|turn| {
        let leaf = round(Cone, 0.036, 0.095, DARK_GREEN)
            .rotated(turn_x(32.0))
            .at(0.0, 0.066, 0.030);
        around(leaf, turn)
    }));
    parts
}

fn watermelon_slice() -> Vec<Part> {
    let half = Slice { degrees: 180.0 };
    let mut parts = vec![
        part(half, [0.260, 0.150, 0.064], DARK_GREEN),
        part(half, [0.236, 0.137, 0.069], LIME).at(0.0, -0.0065, 0.0),
        part(half, [0.212, 0.123, 0.074], RED).at(0.0, -0.0135, 0.0),
    ];
    // Each seed goes all the way through, so it shows on both sides.
    parts.extend(
        [
            (-0.068, -0.045),
            (-0.036, -0.008),
            (0.0, -0.045),
            (0.036, -0.008),
            (0.068, -0.045),
        ]
        .map(|(x, y)| {
            part(Cylinder, [0.014, 0.080, 0.022], INK)
                .rotated(turn_x(90.0))
                .at(x, y, 0.0)
        }),
    );
    parts
}

fn mushroom() -> Vec<Part> {
    let mut parts = vec![
        round(Frustum { top: 0.9 }, 0.092, 0.070, CREAM).at(0.0, -0.030, 0.0),
        round(Dome, 0.140, 0.072, RED).at(0.0, 0.028, 0.0),
        round(Sphere, 0.029, 0.012, WHITE).at(0.0, 0.0595, 0.0),
    ];
    parts.extend(turns(4, 40.0).map(|turn| {
        let spot = round(Sphere, 0.029, 0.012, WHITE)
            .rotated(turn_x(52.0))
            .at(0.0, 0.037, 0.050);
        around(spot, turn)
    }));
    parts.extend(face(-0.036, 0.0435, 0.044, 0.9));
    parts
}

// ---------------------------------------------------------------------------
// Bakery

fn bread_loaf() -> Vec<Part> {
    let mut parts = vec![
        part(RoundedCuboid { radius: 0.02 }, [0.240, 0.110, 0.124], CRUST).at(0.0, -0.020, 0.0),
        part(
            RoundedCuboid { radius: 0.036 },
            [0.260, 0.076, 0.140],
            DARK_CRUST,
        )
        .at(0.0, 0.034, 0.0),
    ];
    parts.extend([-0.07, 0.0, 0.07].map(|x| {
        part(Capsule, [0.018, 0.090, 0.010], CREAM)
            .rotated(turn_y(25.0) * turn_x(90.0))
            .at(x, 0.070, 0.0)
    }));
    parts.extend(face(-0.026, 0.062, f32::INFINITY, 1.5));
    parts
}

fn baguette() -> Vec<Part> {
    let mut parts = vec![round(Capsule, 0.080, 0.300, CRUST)];
    for z in [0.036, -0.036] {
        parts.extend([-0.075, -0.025, 0.025, 0.075].map(|y| {
            part(Sphere, [0.058, 0.018, 0.008], CREAM)
                .rotated(turn_z(30.0))
                .at(0.0, y, z)
        }));
    }
    parts
}

fn croissant() -> Vec<Part> {
    let mut parts = vec![part(Sphere, [0.074, 0.090, 0.080], CRUST).at(0.0, 0.0, -0.025)];
    for side in [-1.0, 1.0] {
        parts.extend([
            part(Sphere, [0.052, 0.078, 0.069], DARK_CRUST)
                .rotated(turn_y(side * -18.0))
                .at(side * 0.036, -0.006, -0.018),
            part(Sphere, [0.050, 0.064, 0.064], CRUST)
                .rotated(turn_y(side * -40.0))
                .at(side * 0.059, -0.013, 0.000),
            part(Sphere, [0.042, 0.050, 0.050], DARK_CRUST)
                .rotated(turn_y(side * -60.0))
                .at(side * 0.074, -0.020, 0.022),
            part(Sphere, [0.050, 0.029, 0.028], CRUST)
                .rotated(turn_y(side * -80.0))
                .at(side * 0.082, -0.0305, 0.040),
        ]);
    }
    parts
}

fn donut() -> Vec<Part> {
    let mut parts = vec![
        round(Torus, 0.160, 0.060, CRUST).at(0.0, -0.005, 0.0),
        round(Torus, 0.153, 0.052, PINK).at(0.0, 0.006, 0.0),
    ];
    let colors = [WHITE, YELLOW, BLUE, LIME, RED, WHITE, YELLOW, BLUE];
    parts.extend(
        turns(8, 10.0)
            .zip(colors)
            .enumerate()
            .map(|(index, (turn, color))| {
                let lean = if index % 2 == 0 { 35.0 } else { -50.0 };
                let sprinkle = round(Capsule, 0.007, 0.022, color)
                    .rotated(turn_y(lean) * turn_x(90.0))
                    .at(0.0, 0.0312, 0.051 + 0.006 * (index % 3) as f32 - 0.006);
                around(sprinkle, turn)
            }),
    );
    parts
}

fn cupcake() -> Vec<Part> {
    let mut parts = vec![
        round(Frustum { top: 1.3 }, 0.084, 0.070, BLUE).at(0.0, -0.040, 0.0),
        round(Sphere, 0.1195, 0.054, PINK).at(0.0, 0.006, 0.0),
        round(Sphere, 0.088, 0.046, 0xffb5cd).at(0.0, 0.031, 0.0),
        round(Sphere, 0.054, 0.036, PINK).at(0.0, 0.050, 0.0),
        round(Sphere, 0.028, 0.026, RED).at(0.0, 0.062, 0.0),
    ];
    parts.extend(face(-0.040, 0.047, 0.048, 0.9));
    parts
}

fn pretzel() -> Vec<Part> {
    let mut parts = vec![
        part(Torus, [0.112, 0.036, 0.110], DARK_CRUST).at(-0.044, -0.012, -0.025),
        part(Torus, [0.112, 0.036, 0.110], DARK_CRUST).at(0.044, -0.012, -0.025),
        part(Torus, [0.130, 0.036, 0.090], DARK_CRUST).at(0.0, -0.012, 0.035),
        part(Capsule, [0.030, 0.110, 0.030], CRUST)
            .rotated(turn_y(40.0) * turn_x(90.0))
            .at(0.0, 0.012, 0.012),
        part(Capsule, [0.030, 0.110, 0.030], CRUST)
            .rotated(turn_y(-40.0) * turn_x(90.0))
            .at(0.0, 0.012, 0.012),
    ];
    parts.extend(
        [
            (-0.080, -0.045),
            (-0.050, -0.066),
            (0.050, -0.066),
            (0.080, -0.045),
            (-0.030, 0.064),
            (0.030, 0.064),
        ]
        .map(|(x, z)| {
            part(Cuboid, [0.010, 0.010, 0.010], WHITE)
                .rotated(turn_y(x * 900.0))
                .at(x, 0.007, z)
        }),
    );
    parts
}

fn birthday_cake() -> Vec<Part> {
    let mut parts = vec![
        round(Cylinder, 0.232, 0.090, PINK).at(0.0, -0.065, 0.0),
        round(Torus, 0.240, 0.026, WHITE).at(0.0, -0.022, 0.0),
        round(Torus, 0.240, 0.020, WHITE).at(0.0, -0.100, 0.0),
        round(Cylinder, 0.232, 0.010, WHITE).at(0.0, -0.018, 0.0),
        round(Cylinder, 0.140, 0.060, 0xffc4d6).at(0.0, 0.015, 0.0),
        round(Torus, 0.148, 0.022, WHITE).at(0.0, 0.042, 0.0),
    ];
    for (turn, color) in turns(3, 0.0).zip([BLUE, YELLOW, GREEN]) {
        parts.push(around(
            round(Cylinder, 0.016, 0.048, color).at(0.0, 0.066, 0.040),
            turn,
        ));
        parts.push(around(
            round(Sphere, 0.016, 0.026, ORANGE).at(0.0, 0.097, 0.040),
            turn,
        ));
    }
    parts
}

fn cherry_pie() -> Vec<Part> {
    let mut parts = vec![
        round(Frustum { top: 1.22 }, 0.184, 0.044, SILVER).at(0.0, -0.018, 0.0),
        round(Torus, 0.240, 0.034, CRUST).at(0.0, 0.012, 0.0),
        round(Cylinder, 0.200, 0.010, DARK_RED).at(0.0, 0.014, 0.0),
        round(Sphere, 0.029, 0.026, RED).at(0.0, 0.027, 0.0),
    ];
    for (place, length) in [(-0.054, 0.168), (0.0, 0.200), (0.054, 0.168)] {
        parts.push(part(Cuboid, [length, 0.010, 0.024], CRUST).at(0.0, 0.021, place));
        parts.push(part(Cuboid, [0.024, 0.010, length], 0xf3c27c).at(place, 0.0235, 0.0));
    }
    parts
}

fn cookie() -> Vec<Part> {
    let mut parts = vec![
        round(Cylinder, 0.140, 0.020, CRUST).at(0.0, -0.020, 0.0),
        round(Dome, 0.140, 0.034, CRUST).at(0.0, 0.007, 0.0),
    ];
    parts.extend(
        [
            (0.0, 0.008, 0.023),
            (0.036, 0.022, 0.018),
            (-0.034, 0.028, 0.018),
            (0.020, -0.038, 0.018),
            (-0.026, -0.028, 0.020),
            (0.052, -0.014, 0.012),
            (-0.055, -0.004, 0.012),
            (0.006, 0.054, 0.012),
        ]
        .map(|(x, z, y)| round(Sphere, 0.024, 0.014, CHOCOLATE).at(x, y, z)),
    );
    parts
}

fn cinnamon_roll() -> Vec<Part> {
    let mut parts = vec![
        round(Torus, 0.150, 0.066, CRUST).at(0.0, -0.012, 0.0),
        round(Cylinder, 0.104, 0.066, BROWN).at(0.0, -0.009, 0.0),
        round(Torus, 0.078, 0.022, CRUST).at(0.0, 0.025, 0.0),
        round(Sphere, 0.026, 0.026, CRUST).at(0.0, 0.032, 0.0),
    ];
    // Icing that runs down the sides.
    parts.extend(turns(5, 20.0).map(|turn| {
        let drip = part(Sphere, [0.029, 0.014, 0.056], WHITE)
            .rotated(turn_x(24.0))
            .at(0.0, 0.017, 0.050);
        around(drip, turn)
    }));
    parts
}

fn cake_slice() -> Vec<Part> {
    let wedge = Slice { degrees: 40.0 };
    // The tip points forward.
    let layer = |bottom: f32, thickness: f32, color: u32| {
        part(wedge, [0.120, 0.180, thickness], color)
            .rotated(turn_x(-90.0))
            .at(0.0, bottom + thickness / 2.0, 0.0)
    };
    vec![
        layer(-0.070, 0.032, CREAM),
        layer(-0.038, 0.012, PINK),
        layer(-0.026, 0.032, CREAM),
        layer(0.006, 0.020, PINK),
        round(Dome, 0.056, 0.018, WHITE).at(0.0, 0.034, -0.035),
        round(Sphere, 0.040, 0.032, RED).at(0.0, 0.044, -0.035),
        round(Cone, 0.034, 0.024, RED).at(0.0, 0.058, -0.035),
    ]
}

fn gingerbread_person() -> Vec<Part> {
    const DOUGH: u32 = 0xc67f3f;
    let limb = |x: f32, y: f32, length: f32, degrees: f32| {
        part(Capsule, [0.050, length, 0.046], DOUGH)
            .rotated(turn_z(degrees))
            .at(x, y, 0.0)
    };
    let button = |y: f32, color: u32| {
        round(Cylinder, 0.016, 0.010, color)
            .rotated(turn_x(90.0))
            .at(0.0, y, 0.0225)
    };
    let mut parts = vec![
        part(Sphere, [0.096, 0.090, 0.050], DOUGH).at(0.0, 0.065, 0.0),
        part(
            RoundedCuboid { radius: 0.022 },
            [0.078, 0.096, 0.048],
            DOUGH,
        )
        .at(0.0, -0.010, 0.0),
        limb(-0.043, 0.008, 0.088, -62.0),
        limb(0.043, 0.008, 0.088, 62.0),
        limb(-0.030, -0.066, 0.090, -14.0),
        limb(0.030, -0.066, 0.090, 14.0),
        button(0.004, RED),
        button(-0.022, GREEN),
    ];
    parts.extend(small_face(0.070, 0.024, 0.09, 1.1));
    parts
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::build_mesh;

    const MAX_TRIANGLES: usize = 1500;

    fn food() -> impl Iterator<Item = ItemKind> {
        ItemKind::all().take(24)
    }

    /// A name that `recipe` doesn't know silently gets the one-part placeholder.
    #[test]
    fn every_food_kind_has_its_own_model() {
        for kind in food() {
            let parts = recipe(kind).len();
            assert!((4..=12).contains(&parts), "{}: {parts} parts", kind.name());
        }
    }

    #[test]
    fn models_stay_under_the_triangle_limit() {
        for kind in food() {
            let triangles = build_mesh(&recipe(kind)).indices().unwrap().len() / 3;
            assert!(
                triangles < MAX_TRIANGLES,
                "{}: {triangles} triangles",
                kind.name()
            );
        }
    }

    /// The collider fills the catalogue size, so a smaller model would float.
    #[test]
    fn models_fill_their_catalogue_size() {
        let mut wrong = Vec::new();
        for kind in food() {
            let half = kind.def().size / 2.0;
            let mesh = build_mesh(&recipe(kind));
            let positions = mesh.attribute(Mesh::ATTRIBUTE_POSITION).unwrap();
            let positions = positions.as_float3().unwrap();
            let points = || positions.iter().copied().map(Vec3::from);
            let min = points().reduce(Vec3::min).unwrap() + half;
            let max = half - points().reduce(Vec3::max).unwrap();
            // The bottom is what shows, so it has to be closer.
            let floats = min.y > 0.002;
            if floats || min.max(max).max_element() > 0.010 || min.min(max).min_element() < -0.001 {
                wrong.push(format!(
                    "{}: gaps {:.1} below, {:.1} above (mm)",
                    kind.name(),
                    min * 1000.0,
                    max * 1000.0
                ));
            }
        }
        assert!(wrong.is_empty(), "\n{}", wrong.join("\n"));
    }
}
