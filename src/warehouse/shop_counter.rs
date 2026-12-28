//! The counter where the player buys upgrades.

use bevy::prelude::*;

use super::{layout::*, lettering::sign, props::*};
use crate::{
    core::ShopCounter,
    models::{Part, PartShape},
};

pub fn spawn_shop_counter(mut props: Props) {
    const HEIGHT: f32 = 1.0;
    const STRIPES: usize = 9;

    let (width, depth) = (COUNTER_SIZE.x, COUNTER_SIZE.y);
    let front = depth / 2.0;
    let mut parts = vec![
        block(
            [width - 0.1, HEIGHT - 0.06, depth - 0.1],
            [0.0, (HEIGHT - 0.06) / 2.0, 0.0],
            CREAM,
        ),
        soft_block([width, 0.06, depth], [0.0, HEIGHT - 0.03, 0.0], WOOD),
        block(
            [width - 0.08, 0.1, depth - 0.08],
            [0.0, 0.05, 0.0],
            DARK_WOOD,
        ),
    ];
    // Stripes down the front and across the awning.
    let pitch = (width - 0.1) / STRIPES as f32;
    for i in 0..STRIPES {
        let x = (i as f32 - (STRIPES as f32 - 1.0) / 2.0) * pitch;
        if i % 2 == 0 {
            parts.push(block(
                [pitch, HEIGHT - 0.16, 0.02],
                [x, HEIGHT / 2.0 + 0.02, front - 0.045],
                MINT,
            ));
        }
        parts.push(
            block(
                [pitch, 0.04, depth + 0.1],
                [x, 2.12, 0.0],
                if i % 2 == 0 { CORAL } else { CREAM },
            )
            .rotated(Quat::from_rotation_x(0.25)),
        );
    }
    for x in [-1.0, 1.0] {
        let x = x * (width / 2.0 - 0.08);
        let z = -front + 0.08;
        parts.push(block(
            [0.06, 2.2 - HEIGHT, 0.06],
            [x, (2.2 + HEIGHT) / 2.0, z],
            WOOD,
        ));
    }
    let at = on_floor(COUNTER).with_rotation(Quat::from_rotation_y(COUNTER_YAW));
    props
        .spawn_solid("Shop Counter", &parts, at)
        .insert(ShopCounter);

    // The rest stands on the counter, or hangs from the awning.
    let on_counter = |x, y, z| at * Transform::from_xyz(x, y, z);
    props.spawn_solid(
        "Upgrades Sign",
        &sign("UPGRADES", Vec2::new(1.9, 0.42), BUTTER),
        on_counter(0.0, 2.3, front + 0.02),
    );

    let mut register = vec![
        soft_block([0.46, 0.14, 0.40], [0.0, 0.07, 0.0], CORAL),
        block([0.38, 0.08, 0.01], [0.0, 0.07, 0.2], CREAM),
        soft_block([0.40, 0.14, 0.22], [0.0, 0.2, -0.08], CORAL),
        soft_block([0.26, 0.15, 0.06], [0.0, 0.35, -0.12], CREAM),
        block([0.20, 0.09, 0.01], [0.0, 0.35, -0.088], MINT),
    ];
    for row in 0..3 {
        for column in 0..4 {
            let color = if column == 3 { BUTTER } else { CREAM };
            register.push(soft_block(
                [0.05, 0.03, 0.035],
                [
                    (column as f32 - 1.5) * 0.075,
                    0.155 + row as f32 * 0.004,
                    0.145 - row as f32 * 0.047,
                ],
                color,
            ));
        }
    }
    props.spawn_solid("Cash Register", &register, on_counter(0.45, HEIGHT, 0.0));

    let coin = |x: f32, layer: i32, z: f32| {
        Part::new(PartShape::Cylinder, Vec3::new(0.08, 0.012, 0.08), BUTTER).at(
            x,
            0.006 + 0.013 * layer as f32,
            z,
        )
    };
    let mut trinkets: Vec<Part> = (0..5).map(|i| coin(0.0, i, 0.0)).collect();
    trinkets.extend((0..3).map(|i| coin(0.1, i, 0.05)));
    trinkets.push(coin(-0.02, 0, 0.12));
    // A flower in a pot.
    trinkets.push(
        Part::new(
            PartShape::Frustum { top: 1.3 },
            Vec3::new(0.12, 0.13, 0.12),
            MINT,
        )
        .at(-0.5, 0.065, 0.0),
    );
    let stem = Color::srgb(0.52, 0.76, 0.52);
    trinkets.push(block([0.015, 0.2, 0.015], [-0.5, 0.22, 0.0], stem));
    for i in 0..6 {
        let (sin, cos) = (i as f32 * std::f32::consts::TAU / 6.0).sin_cos();
        trinkets.push(
            Part::new(PartShape::Sphere, Vec3::new(0.07, 0.07, 0.03), CORAL).at(
                -0.5 + 0.05 * cos,
                0.34 + 0.05 * sin,
                0.0,
            ),
        );
    }
    trinkets.push(Part::new(PartShape::Sphere, Vec3::splat(0.05), BUTTER).at(-0.5, 0.34, 0.01));
    props.spawn(
        "Coins and Flower",
        &trinkets,
        on_counter(-0.2, HEIGHT, 0.05),
    );
}
