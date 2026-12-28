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

const PALE_BLUE: u32 = 0xbfe6fb;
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
        "Soup Can" => soup_can(),
        "Cereal Box" => cereal_box(),
        "Jam Jar" => jam_jar(),
        "Honey Bear" => honey_bear(),
        "Flour Sack" => flour_sack(),
        "Pasta Box" => pasta_box(),
        "Ketchup Bottle" => ketchup_bottle(),
        "Tuna Tin" => tuna_tin(),
        "Egg Carton" => egg_carton(),
        "Pickle Jar" => pickle_jar(),
        "Chocolate Bar" => chocolate_bar(),
        "Popcorn Bucket" => popcorn_bucket(),
        "Milk Carton" => milk_carton(),
        "Soda Can" => soda_can(),
        "Water Bottle" => water_bottle(),
        "Juice Box" => juice_box(),
        "Milk Jug" => milk_jug(),
        "Coffee Cup" => coffee_cup(),
        "Bubble Tea" => bubble_tea(),
        "Tea Box" => tea_box(),
        "Lemonade Pitcher" => lemonade_pitcher(),
        "Coconut Drink" => coconut_drink(),
        "Six-Pack" => six_pack(),
        "Soda Bottle" => soda_bottle(),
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

// ---------------------------------------------------------------------------
// Pantry

fn soup_can() -> Vec<Part> {
    let mut parts = vec![
        round(Cylinder, 0.114, 0.166, SILVER),
        round(Cylinder, 0.120, 0.010, SILVER).at(0.0, 0.080, 0.0),
        round(Cylinder, 0.120, 0.010, SILVER).at(0.0, -0.080, 0.0),
        round(Cylinder, 0.117, 0.130, RED),
        round(Cylinder, 0.1185, 0.060, WHITE).at(0.0, -0.016, 0.0),
    ];
    parts.extend(face(-0.012, 0.0575, 0.059, 1.3));
    parts
}

fn cereal_box() -> Vec<Part> {
    let mut parts = vec![
        part(
            RoundedCuboid { radius: 0.005 },
            [0.200, 0.246, 0.064],
            PURPLE,
        )
        .at(0.0, -0.017, 0.0),
        part(Cuboid, [0.150, 0.034, 0.066], YELLOW).at(0.0, 0.074, 0.0),
        part(Slice { degrees: 180.0 }, [0.140, 0.064, 0.072], PALE_BLUE)
            .rotated(turn_z(180.0))
            .at(0.0, -0.080, 0.0),
        part(Cuboid, [0.150, 0.010, 0.074], WHITE).at(0.0, -0.046, 0.0),
    ];
    // Open flaps.
    for side in [-1.0, 1.0] {
        parts.push(
            part(Cuboid, [0.190, 0.040, 0.004], 0xb593dd)
                .rotated(turn_x(side * 12.0))
                .at(0.0, 0.120, side * 0.034),
        );
    }
    parts.extend(
        [
            (-0.045, -0.018, RED),
            (0.0, -0.014, ORANGE),
            (0.045, -0.018, LIME),
            (-0.022, 0.022, YELLOW),
            (0.024, 0.024, PINK),
        ]
        .map(|(x, y, color)| {
            round(Torus, 0.038, 0.012, color)
                .rotated(turn_x(90.0))
                .at(x, y, 0.032)
        }),
    );
    parts
}

fn jam_jar() -> Vec<Part> {
    let mut parts = vec![
        round(Cylinder, 0.110, 0.084, DARK_RED).at(0.0, -0.028, 0.0),
        round(Dome, 0.110, 0.030, DARK_RED).at(0.0, 0.029, 0.0),
        // A cloth cover, tied with a ribbon.
        round(Frustum { top: 0.82 }, 0.120, 0.022, PINK).at(0.0, 0.034, 0.0),
        round(Torus, 0.106, 0.010, RED).at(0.0, 0.045, 0.0),
        round(Dome, 0.102, 0.026, PINK).at(0.0, 0.057, 0.0),
        round(Cylinder, 0.113, 0.048, CREAM).at(0.0, -0.030, 0.0),
    ];
    parts.extend(face(-0.025, 0.0550, 0.0565, 1.0));
    parts
}

fn honey_bear() -> Vec<Part> {
    const HONEY: u32 = 0xf7a928;
    let mut parts = vec![
        round(Cylinder, 0.094, 0.040, HONEY).at(0.0, -0.090, 0.0),
        round(Sphere, 0.119, 0.120, HONEY).at(0.0, -0.045, 0.0),
        round(Sphere, 0.088, 0.078, HONEY).at(0.0, 0.032, 0.0),
        round(Sphere, 0.029, 0.029, HONEY).at(-0.034, 0.064, 0.0),
        round(Sphere, 0.029, 0.029, HONEY).at(0.034, 0.064, 0.0),
        round(Cylinder, 0.044, 0.018, YELLOW).at(0.0, 0.075, 0.0),
        round(Cone, 0.030, 0.030, YELLOW).at(0.0, 0.095, 0.0),
        part(Sphere, [0.072, 0.064, 0.020], CREAM).at(0.0, -0.048, 0.050),
        part(Sphere, [0.034, 0.024, 0.016], CREAM).at(0.0, 0.021, 0.041),
    ];
    parts.extend(small_face(0.036, 0.043, 0.044, 1.0));
    // The smile goes on the muzzle.
    parts.last_mut().unwrap().offset = Vec3::new(0.0, 0.021, 0.049);
    parts
}

fn flour_sack() -> Vec<Part> {
    let mut parts = vec![
        part(
            RoundedCuboid { radius: 0.035 },
            [0.180, 0.180, 0.114],
            CREAM,
        )
        .at(0.0, -0.030, 0.0),
        part(Sphere, [0.150, 0.070, 0.090], CREAM).at(0.0, 0.056, 0.0),
        part(Torus, [0.082, 0.018, 0.062], BROWN).at(0.0, 0.086, 0.0),
        part(Frustum { top: 1.7 }, [0.070, 0.040, 0.050], CREAM).at(0.0, 0.100, 0.0),
        part(Cuboid, [0.112, 0.012, 0.1155], BLUE).at(0.0, 0.016, 0.0),
        part(Cuboid, [0.112, 0.012, 0.1155], BLUE).at(0.0, -0.076, 0.0),
    ];
    parts.extend(face(-0.022, 0.056, f32::INFINITY, 1.7));
    parts
}

fn pasta_box() -> Vec<Part> {
    const PASTA: u32 = 0xffd667;
    let mut parts = vec![
        part(RoundedCuboid { radius: 0.005 }, [0.108, 0.235, 0.064], BLUE).at(0.0, -0.0225, 0.0),
        part(Cuboid, [0.110, 0.140, 0.066], CREAM).at(0.0, -0.040, 0.0),
    ];
    // Bow-tie pasta; each part shows on the front and the back.
    for y in [-0.004, -0.074] {
        let wing = part(Slice { degrees: 80.0 }, [0.058, 0.044, 0.069], 0xf2b93b);
        parts.extend([
            wing.rotated(turn_z(90.0)).at(-0.020, y, 0.0),
            wing.rotated(turn_z(-90.0)).at(0.020, y, 0.0),
            part(Cuboid, [0.014, 0.022, 0.070], DARK_ORANGE).at(0.0, y, 0.0),
        ]);
    }
    // Spaghetti sticking out of the top.
    parts.extend(
        [(-0.024, -3.0), (-0.008, 1.0), (0.008, -1.0), (0.024, 3.0)].map(
            |(x, lean): (f32, f32)| {
                round(Cylinder, 0.007, 0.060, PASTA)
                    .rotated(turn_z(-lean))
                    .at(x, 0.1095, 0.0)
            },
        ),
    );
    parts
}

fn ketchup_bottle() -> Vec<Part> {
    vec![
        round(Cylinder, 0.096, 0.135, RED).at(0.0, -0.0575, 0.0),
        round(Torus, 0.100, 0.020, RED).at(0.0, -0.115, 0.0),
        round(Dome, 0.096, 0.050, RED).at(0.0, 0.035, 0.0),
        round(Cylinder, 0.054, 0.024, WHITE).at(0.0, 0.064, 0.0),
        round(Frustum { top: 0.35 }, 0.036, 0.050, WHITE).at(0.0, 0.100, 0.0),
        round(Cylinder, 0.098, 0.070, WHITE).at(0.0, -0.048, 0.0),
        part(Cylinder, [0.046, 0.010, 0.040], RED)
            .rotated(turn_x(90.0))
            .at(0.0, -0.052, 0.0450),
        part(Sphere, [0.032, 0.012, 0.010], DARK_GREEN).at(0.0, -0.033, 0.0455),
    ]
}

fn tuna_tin() -> Vec<Part> {
    vec![
        round(Cylinder, 0.144, 0.046, SILVER).at(0.0, -0.007, 0.0),
        round(Torus, 0.150, 0.009, SILVER).at(0.0, -0.0255, 0.0),
        round(Torus, 0.150, 0.009, SILVER).at(0.0, 0.0145, 0.0),
        round(Cylinder, 0.147, 0.028, YELLOW).at(0.0, -0.005, 0.0),
        // A fish on the lid.
        part(Sphere, [0.080, 0.024, 0.044], BLUE).at(-0.008, 0.018, 0.0),
        part(Slice { degrees: 70.0 }, [0.044, 0.034, 0.010], BLUE)
            .rotated(turn_y(-90.0) * turn_x(-90.0))
            .at(0.040, 0.020, 0.0),
        round(Sphere, 0.009, 0.008, INK).at(-0.032, 0.026, 0.009),
        part(Sphere, [0.026, 0.010, 0.012], PALE_BLUE)
            .rotated(turn_y(30.0))
            .at(0.000, 0.0250, 0.0),
    ]
}

fn egg_carton() -> Vec<Part> {
    const PULP: u32 = 0x9fb0c4;
    let mut parts = vec![
        part(Cuboid, [0.268, 0.046, 0.110], PULP).at(0.0, -0.022, 0.0),
        part(Cuboid, [0.280, 0.008, 0.120], 0xb5c4d4).at(0.0, -0.002, 0.0),
    ];
    for (row, z) in [-0.028, 0.028].into_iter().enumerate() {
        for column in 0..4 {
            let color = if (row + column) % 3 == 0 {
                0xe9b68c
            } else {
                WHITE
            };
            parts.push(part(Sphere, [0.050, 0.070, 0.050], color).at(
                -0.096 + 0.064 * column as f32,
                0.010,
                z,
            ));
        }
    }
    parts
}

fn pickle_jar() -> Vec<Part> {
    let mut parts = vec![
        round(Cylinder, 0.138, 0.150, LIME).at(0.0, -0.030, 0.0),
        round(Torus, 0.146, 0.022, LIME).at(0.0, -0.094, 0.0),
        round(Frustum { top: 0.85 }, 0.138, 0.022, LIME).at(0.0, 0.056, 0.0),
        round(Cylinder, 0.124, 0.036, YELLOW).at(0.0, 0.087, 0.0),
        round(Torus, 0.130, 0.012, YELLOW).at(0.0, 0.075, 0.0),
    ];
    // Pickles pressed against the glass.
    parts.extend(turns(5, 0.0).enumerate().map(|(index, turn)| {
        let pickle = part(Capsule, [0.040, 0.100, 0.022], DARK_GREEN)
            .rotated(turn_z(if index % 2 == 0 { 9.0 } else { -9.0 }))
            .at(0.0, -0.022, 0.063);
        around(pickle, turn)
    }));
    parts
}

fn chocolate_bar() -> Vec<Part> {
    let mut parts = vec![
        part(RoundedCuboid { radius: 0.014 }, [0.108, 0.058, 0.116], RED).at(0.0, 0.0, 0.052),
        part(Cuboid, [0.104, 0.050, 0.020], SILVER)
            .rotated(turn_y(4.0))
            .at(0.0, 0.0, -0.010),
        part(Cuboid, [0.110, 0.060, 0.026], YELLOW).at(0.0, 0.0, 0.056),
        part(Cuboid, [0.098, 0.042, 0.110], CHOCOLATE).at(0.0, -0.009, -0.055),
    ];
    for x in [-0.024, 0.024] {
        for z in [-0.037, -0.082] {
            parts.push(part(Frustum { top: 0.75 }, [0.056, 0.014, 0.056], BROWN).at(x, 0.016, z));
        }
    }
    parts
}

fn popcorn_bucket() -> Vec<Part> {
    const BUTTER: u32 = 0xffe08a;
    let mut parts = vec![
        round(Frustum { top: 1.36 }, 0.126, 0.170, WHITE).at(0.0, -0.030, 0.0),
        round(Sphere, 0.068, 0.060, CREAM).at(0.0, 0.084, 0.0),
    ];
    parts.extend(turns(5, 0.0).map(|turn| {
        let stripe = part(Cuboid, [0.040, 0.171, 0.010], RED)
            .rotated(turn_x(7.6))
            .at(0.0, -0.030, 0.0685);
        around(stripe, turn)
    }));
    parts.extend(turns(5, 36.0).enumerate().map(|(index, turn)| {
        let color = if index % 2 == 0 { BUTTER } else { CREAM };
        around(
            round(Sphere, 0.066, 0.058, color).at(0.0, 0.062, 0.048),
            turn,
        )
    }));
    parts
}

// ---------------------------------------------------------------------------
// Drinks

fn milk_carton() -> Vec<Part> {
    let mut parts = vec![
        part(
            RoundedCuboid { radius: 0.006 },
            [0.120, 0.174, 0.114],
            WHITE,
        )
        .at(0.0, -0.043, 0.0),
        // A cuboid on its edge makes the sloping roof.
        part(Cuboid, [0.118, 0.080, 0.080], BLUE)
            .rotated(turn_x(45.0))
            .at(0.0, 0.043, 0.0),
        part(Cuboid, [0.120, 0.036, 0.014], WHITE).at(0.0, 0.112, 0.0),
        part(Cuboid, [0.1205, 0.040, 0.1155], BLUE).at(0.0, -0.105, 0.0),
    ];
    parts.extend(face(-0.022, 0.0565, f32::INFINITY, 1.3));
    parts
}

fn soda_can() -> Vec<Part> {
    vec![
        round(Cylinder, 0.086, 0.122, ORANGE).at(0.0, -0.003, 0.0),
        round(Frustum { top: 0.8 }, 0.090, 0.014, SILVER).at(0.0, 0.065, 0.0),
        round(Frustum { top: 1.25 }, 0.072, 0.016, SILVER).at(0.0, -0.072, 0.0),
        round(Torus, 0.076, 0.008, SILVER).at(0.0, 0.0735, 0.0),
        part(Sphere, [0.030, 0.006, 0.018], WHITE).at(0.006, 0.0765, 0.0),
        round(Cylinder, 0.088, 0.014, WHITE).at(0.0, -0.046, 0.0),
        // An orange slice on the front.
        round(Cylinder, 0.050, 0.010, WHITE)
            .rotated(turn_x(90.0))
            .at(0.0, 0.010, 0.0390),
        round(Cylinder, 0.038, 0.010, YELLOW)
            .rotated(turn_x(90.0))
            .at(0.0, 0.010, 0.0400),
    ]
}

fn water_bottle() -> Vec<Part> {
    let mut parts = vec![
        round(Cylinder, 0.082, 0.170, PALE_BLUE).at(0.0, -0.050, 0.0),
        round(Dome, 0.082, 0.050, PALE_BLUE).at(0.0, 0.060, 0.0),
        round(Cylinder, 0.040, 0.034, PALE_BLUE).at(0.0, 0.090, 0.0),
        round(Cylinder, 0.050, 0.030, BLUE).at(0.0, 0.120, 0.0),
        round(Cylinder, 0.086, 0.054, BLUE).at(0.0, -0.008, 0.0),
        // A water drop on the label.
        part(Sphere, [0.024, 0.024, 0.008], WHITE).at(0.0, -0.016, 0.0405),
        part(Cone, [0.021, 0.024, 0.007], WHITE).at(0.0, 0.002, 0.041),
    ];
    parts.extend(
        [-0.123, -0.095, -0.067, 0.034]
            .map(|y| round(Torus, 0.090, 0.024, PALE_BLUE).at(0.0, y, 0.0)),
    );
    parts
}

fn juice_box() -> Vec<Part> {
    let mut parts = vec![
        part(RoundedCuboid { radius: 0.005 }, [0.100, 0.122, 0.062], LIME).at(0.0, -0.024, 0.0),
        part(Cuboid, [0.101, 0.020, 0.063], GREEN).at(0.0, 0.022, 0.0),
        round(Cylinder, 0.011, 0.040, WHITE).at(0.026, 0.054, 0.0),
        round(Capsule, 0.011, 0.040, WHITE)
            .rotated(turn_z(68.0))
            .at(0.011, 0.0745, 0.0),
        // An apple with a face.
        part(Sphere, [0.062, 0.056, 0.014], RED).at(0.0, -0.036, 0.0265),
        part(Sphere, [0.024, 0.010, 0.010], DARK_GREEN)
            .rotated(turn_z(25.0))
            .at(0.010, -0.006, 0.0295),
    ];
    parts.extend(small_face(-0.032, 0.0315, 0.12, 0.8));
    parts
}

fn milk_jug() -> Vec<Part> {
    const PLASTIC: u32 = 0xeaf4fb;
    let mut parts = vec![
        part(
            RoundedCuboid { radius: 0.026 },
            [0.170, 0.160, 0.144],
            PLASTIC,
        )
        .at(0.0, -0.055, 0.0),
        part(Frustum { top: 0.34 }, [0.150, 0.090, 0.130], PLASTIC).at(-0.010, 0.062, 0.0),
        round(Cylinder, 0.050, 0.020, PLASTIC).at(-0.010, 0.108, 0.0),
        round(Cylinder, 0.060, 0.026, RED).at(-0.010, 0.122, 0.0),
        part(Torus, [0.100, 0.024, 0.110], PLASTIC)
            .rotated(turn_x(90.0))
            .at(0.034, 0.050, 0.0),
        part(Cuboid, [0.118, 0.014, 0.1455], RED).at(0.0, -0.106, 0.0),
    ];
    parts.extend(face(-0.036, 0.071, f32::INFINITY, 1.7));
    parts
}

fn coffee_cup() -> Vec<Part> {
    let mut parts = vec![
        round(Frustum { top: 1.3 }, 0.078, 0.140, WHITE).at(0.0, -0.025, 0.0),
        round(Frustum { top: 1.12 }, 0.090, 0.064, DARK_CRUST).at(0.0, -0.026, 0.0),
        round(Cylinder, 0.110, 0.014, BROWN).at(0.0, 0.050, 0.0),
        round(Frustum { top: 0.88 }, 0.100, 0.026, BROWN).at(0.0, 0.069, 0.0),
        part(Sphere, [0.026, 0.020, 0.014], CHOCOLATE).at(0.0, 0.085, 0.030),
    ];
    parts.extend(face(-0.020, 0.0475, 0.049, 1.0));
    parts
}

fn bubble_tea() -> Vec<Part> {
    let mut parts = vec![
        round(Frustum { top: 1.36 }, 0.080, 0.150, 0xf0c39c).at(0.0, -0.050, 0.0),
        round(Cylinder, 0.120, 0.012, PINK).at(0.0, 0.028, 0.0),
        round(Dome, 0.110, 0.046, PALE_BLUE).at(0.0, 0.057, 0.0),
        round(Cylinder, 0.020, 0.080, PINK)
            .rotated(turn_z(-12.0))
            .at(0.012, 0.084, 0.0),
    ];
    parts.extend(turns(5, 36.0).map(|turn| {
        around(
            round(Sphere, 0.026, 0.026, CHOCOLATE).at(0.0, -0.104, 0.035),
            turn,
        )
    }));
    parts.extend(small_face(-0.030, 0.050, 0.050, 1.2));
    parts
}

fn tea_box() -> Vec<Part> {
    let mut parts = vec![
        part(
            RoundedCuboid { radius: 0.005 },
            [0.170, 0.078, 0.104],
            GREEN,
        )
        .at(0.0, -0.016, 0.0),
        part(Cuboid, [0.156, 0.004, 0.090], DARK_GREEN).at(0.0, 0.023, 0.0),
        // A cup on the front.
        part(Slice { degrees: 180.0 }, [0.062, 0.036, 0.107], WHITE)
            .rotated(turn_z(180.0))
            .at(-0.006, -0.020, 0.0),
        round(Torus, 0.026, 0.007, WHITE)
            .rotated(turn_x(90.0))
            .at(0.028, -0.014, 0.0510),
        part(Capsule, [0.006, 0.020, 0.006], WHITE)
            .rotated(turn_z(14.0))
            .at(-0.006, 0.010, 0.0515),
    ];
    // Tea bags in a row, sticking out of the top.
    parts.extend(
        [
            (-0.060, PINK),
            (-0.036, YELLOW),
            (-0.012, PALE_BLUE),
            (0.012, ORANGE),
            (0.036, LIME),
            (0.060, PURPLE),
        ]
        .map(|(x, color)| {
            part(Cuboid, [0.010, 0.060, 0.076], color)
                .rotated(turn_z(-6.0))
                .at(x, 0.0245, 0.0)
        }),
    );
    parts
}

fn lemonade_pitcher() -> Vec<Part> {
    let mut parts = vec![
        round(Frustum { top: 1.14 }, 0.128, 0.190, YELLOW).at(-0.028, -0.030, 0.0),
        round(Cylinder, 0.150, 0.026, PALE_BLUE).at(-0.028, 0.074, 0.0),
        part(Cone, [0.050, 0.040, 0.050], PALE_BLUE)
            .rotated(turn_z(140.0))
            .at(-0.094, 0.074, 0.0),
        part(Torus, [0.130, 0.024, 0.150], PALE_BLUE)
            .rotated(turn_x(90.0))
            .at(0.045, -0.010, 0.0),
        part(Cuboid, [0.044, 0.044, 0.044], WHITE)
            .rotated(turn_y(30.0) * turn_x(20.0))
            .at(-0.054, 0.090, -0.015),
        // A lemon slice on the rim.
        round(Cylinder, 0.070, 0.012, 0xffc928)
            .rotated(turn_y(-20.0) * turn_x(90.0))
            .at(0.012, 0.090, 0.030),
        round(Cylinder, 0.056, 0.014, 0xfff3a6)
            .rotated(turn_y(-20.0) * turn_x(90.0))
            .at(0.012, 0.090, 0.030),
    ];
    parts.extend(face(-0.020, 0.067, 0.068, 1.6).into_iter().map(|mut part| {
        part.offset.x -= 0.028;
        part
    }));
    parts
}

fn coconut_drink() -> Vec<Part> {
    let mut parts = vec![
        round(Dome, 0.170, 0.134, BROWN)
            .rotated(turn_x(180.0))
            .at(0.0, -0.033, 0.0),
        round(Torus, 0.168, 0.020, WHITE).at(0.0, 0.034, 0.0),
        round(Cylinder, 0.140, 0.006, PALE_BLUE).at(0.0, 0.036, 0.0),
        round(Cylinder, 0.014, 0.080, PINK)
            .rotated(turn_z(18.0))
            .at(-0.040, 0.060, 0.0),
        // A paper umbrella.
        round(Cylinder, 0.006, 0.070, CREAM)
            .rotated(turn_z(-14.0))
            .at(0.022, 0.055, 0.010),
        round(Cone, 0.094, 0.036, ORANGE)
            .rotated(turn_z(-14.0))
            .at(0.031, 0.073, 0.010),
        round(Sphere, 0.012, 0.012, YELLOW).at(0.035, 0.093, 0.010),
    ];
    parts.extend(face(0.004, 0.081, 0.083, 1.6));
    parts
}

fn six_pack() -> Vec<Part> {
    let mut parts = vec![
        part(RoundedCuboid { radius: 0.006 }, [0.270, 0.080, 0.180], RED).at(0.0, -0.045, 0.0),
        part(Cuboid, [0.271, 0.018, 0.181], WHITE).at(0.0, -0.045, 0.0),
        // The handle.
        part(Cuboid, [0.018, 0.150, 0.014], RED).at(-0.055, 0.004, 0.0),
        part(Cuboid, [0.018, 0.150, 0.014], RED).at(0.055, 0.004, 0.0),
        part(RoundedCuboid { radius: 0.007 }, [0.140, 0.024, 0.022], RED).at(0.0, 0.073, 0.0),
    ];
    for x in [-0.086, 0.0, 0.086] {
        for z in [-0.045, 0.045] {
            parts.push(round(Cylinder, 0.076, 0.110, SILVER).at(x, -0.005, z));
        }
    }
    parts
}

fn soda_bottle() -> Vec<Part> {
    const COLA: u32 = 0x6b3a2e;
    vec![
        round(Cylinder, 0.120, 0.052, COLA).at(0.0, -0.124, 0.0),
        round(Frustum { top: 0.75 }, 0.120, 0.036, COLA).at(0.0, -0.080, 0.0),
        round(Cylinder, 0.090, 0.050, RED).at(0.0, -0.040, 0.0),
        round(Cylinder, 0.092, 0.012, WHITE).at(0.0, -0.040, 0.0),
        round(Sphere, 0.116, 0.080, COLA).at(0.0, 0.014, 0.0),
        round(Frustum { top: 0.36 }, 0.100, 0.080, COLA).at(0.0, 0.070, 0.0),
        round(Cylinder, 0.036, 0.030, COLA).at(0.0, 0.120, 0.0),
        round(Cylinder, 0.050, 0.026, RED).at(0.0, 0.137, 0.0),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::build_mesh;

    const MAX_TRIANGLES: usize = 1500;

    fn food() -> impl Iterator<Item = ItemKind> {
        ItemKind::all().take(48)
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
