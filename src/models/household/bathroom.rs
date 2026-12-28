use super::*;

pub fn recipe(name: &str) -> Option<Vec<Part>> {
    Some(match name {
        "Rubber Duck" => {
            let wing = |x: f32| {
                ellipsoid(0.024, 0.04, 0.06, ORANGE)
                    .rotated(rot_x(15.0))
                    .at(x, 0.055, -0.015)
            };
            let eye = |x: f32| {
                cylinder(0.013, 0.01, DARK)
                    .rotated(rot_y(x * 900.0) * rot_x(90.0))
                    .at(x, 0.117, 0.061)
            };
            vec![
                ellipsoid(0.13, 0.085, 0.15, YELLOW).at(0.0, 0.0425, -0.003),
                cone(0.06, 0.06, YELLOW)
                    .rotated(rot_x(-50.0))
                    .at(0.0, 0.066, -0.057),
                ball(0.09, YELLOW).at(0.0, 0.105, 0.025),
                tapered(0.045, 0.03, 0.03, ORANGE)
                    .deep(0.02)
                    .rotated(rot_x(90.0))
                    .at(0.0, 0.098, 0.07),
                eye(-0.024),
                eye(0.024),
                wing(-0.0575),
                wing(0.0575),
            ]
        }
        "Toilet Paper" => with(
            vec![
                cylinder(0.146, 0.138, WHITE).at(0.0, 0.069, 0.0),
                cylinder(0.15, 0.006, SKY).at(0.0, 0.02, 0.0),
                cylinder(0.15, 0.006, SKY).at(0.0, 0.118, 0.0),
                cylinder(0.062, 0.004, WOOD).at(0.0, 0.1375, 0.0),
                cylinder(0.046, 0.004, DARK).at(0.0, 0.138, 0.0),
            ],
            Face::new(0.07, 0.073, 0.05).curve(0.073).blushing_smile(),
        ),
        "Shampoo Bottle" => vec![
            cylinder(0.10, 0.014, PURPLE).at(0.0, 0.007, 0.0),
            cylinder(0.09, 0.14, PURPLE).at(0.0, 0.07, 0.0),
            cylinder(0.094, 0.075, WHITE).at(0.0, 0.07, 0.0),
            tapered(0.09, 0.04, 0.03, PURPLE).at(0.0, 0.155, 0.0),
            cylinder(0.04, 0.018, WHITE).at(0.0, 0.176, 0.0),
            cylinder(0.018, 0.035, WHITE).at(0.0, 0.20, 0.0),
            // The pump.
            rounded(0.04, 0.026, 0.07, 0.01, WHITE).at(0.0, 0.227, 0.014),
            // A drop on the label.
            cylinder(0.034, 0.006, BLUE)
                .rotated(rot_x(90.0))
                .at(0.0, 0.06, 0.0475),
            cone(0.031, 0.034, BLUE).deep(0.01).at(0.0, 0.082, 0.0455),
        ],
        "Soap Bar" => with(
            vec![
                rounded(0.15, 0.05, 0.10, 0.022, PINK).at(0.0, 0.025, 0.0),
                // Bubbles.
                ball(0.036, SKY).at(-0.035, 0.052, -0.01),
                ball(0.026, WHITE).at(-0.008, 0.052, 0.01),
                ball(0.02, SKY).at(-0.045, 0.052, 0.022),
                ball(0.024, WHITE).at(0.045, 0.05, -0.02),
            ],
            Face::new(0.026, 0.05, 0.036).blushing_smile(),
        ),
        "Toothbrush" => {
            let bristles = |y, color| cuboid(0.044, 0.02, 0.034, color).at(0.0, y, 0.013);
            vec![
                capsule(0.042, 0.16, MINT).at(0.0, 0.08, -0.009),
                cylinder(0.022, 0.07, MINT).at(0.0, 0.17, -0.014),
                rounded(0.06, 0.09, 0.022, 0.01, MINT).at(0.0, 0.225, -0.014),
                rounded(0.022, 0.07, 0.01, 0.005, WHITE).at(0.0, 0.08, 0.011),
                bristles(0.2025, WHITE),
                bristles(0.225, BLUE),
                bristles(0.2475, WHITE),
            ]
        }
        "Toothpaste" => {
            // Two slabs that lean together make the flattened tube.
            let side = |sign: f32| {
                rounded(0.082, 0.18, 0.034, 0.009, WHITE)
                    .rotated(rot_x(-5.0 * sign))
                    .at(0.0, 0.138, 0.011 * sign)
            };
            with(
                vec![
                    cylinder(0.05, 0.036, RED).at(0.0, 0.018, 0.0),
                    tapered(0.045, 0.07, 0.016, WHITE).at(0.0, 0.044, 0.0),
                    side(1.0),
                    side(-1.0),
                    cuboid(0.09, 0.022, 0.014, RED).at(0.0, 0.229, 0.0),
                    cuboid(0.078, 0.024, 0.006, RED)
                        .rotated(rot_x(-5.0) * rot_z(14.0))
                        .at(0.0, 0.178, 0.0225),
                ],
                Face::new(0.115, 0.030, 0.036).pitch(-5.0).smile(),
            )
        }
        "Spray Bottle" => vec![
            cylinder(0.092, 0.12, SKY).at(0.03, 0.06, 0.0),
            tapered(0.092, 0.04, 0.06, SKY).at(0.03, 0.15, 0.0),
            cylinder(0.10, 0.012, WHITE).at(0.03, 0.126, 0.0),
            cylinder(0.044, 0.03, WHITE).at(0.03, 0.195, 0.0),
            rounded(0.13, 0.05, 0.046, 0.016, RED).at(0.005, 0.255, 0.0),
            cylinder(0.026, 0.026, WHITE)
                .rotated(rot_z(90.0))
                .at(-0.067, 0.257, 0.0),
            rounded(0.018, 0.07, 0.026, 0.008, RED)
                .rotated(rot_z(-22.0))
                .at(-0.03, 0.205, 0.0),
            // A star-shaped sparkle.
            cuboid(0.028, 0.028, 0.01, YELLOW).at(0.03, 0.065, 0.0455),
            cuboid(0.028, 0.028, 0.01, YELLOW)
                .rotated(rot_z(45.0))
                .at(0.03, 0.065, 0.0455),
        ],
        "Sponge" => {
            let hole = |x, y, width| {
                cylinder(width, 0.004, ORANGE)
                    .rotated(rot_x(90.0))
                    .at(x, y, 0.0585)
            };
            vec![
                rounded(0.17, 0.056, 0.12, 0.014, YELLOW).at(0.0, 0.028, 0.0),
                rounded(0.17, 0.028, 0.12, 0.006, GREEN).at(0.0, 0.066, 0.0),
                hole(-0.055, 0.032, 0.020),
                hole(-0.025, 0.018, 0.012),
                hole(-0.008, 0.036, 0.014),
                hole(0.022, 0.022, 0.022),
                hole(0.045, 0.038, 0.012),
                hole(0.062, 0.020, 0.015),
            ]
        }
        "Bucket" => with(
            vec![
                tapered(0.17, 0.225, 0.16, GREEN).at(0.0, 0.08, 0.0),
                cylinder(0.24, 0.022, WHITE).at(0.0, 0.16, 0.0),
                cylinder(0.21, 0.004, SKY).at(0.0, 0.171, 0.0),
                // The part of the handle below the rim is hidden inside.
                ring(0.19, 0.014, STEEL)
                    .rotated(rot_x(90.0))
                    .at(0.0, 0.135, 0.0),
                ball(0.06, WHITE).at(-0.03, 0.172, 0.05),
                ball(0.045, WHITE).at(0.02, 0.172, 0.06),
            ],
            Face::new(0.08, 0.099, 0.07)
                .curve(0.099)
                .pitch(10.0)
                .smile(),
        ),
        "Scrub Brush" => {
            let bristles = |x: f32| {
                cuboid(0.03, 0.047, 0.07, WHITE)
                    .rotated(rot_z(x * 120.0))
                    .at(x, 0.026, 0.0)
            };
            vec![
                rounded(0.22, 0.03, 0.09, 0.014, PINK).at(0.0, 0.058, 0.0),
                capsule(0.03, 0.15, PINK)
                    .rotated(rot_z(90.0))
                    .at(0.0, 0.095, 0.0),
                cylinder(0.024, 0.03, PINK).at(-0.05, 0.08, 0.0),
                cylinder(0.024, 0.03, PINK).at(0.05, 0.08, 0.0),
                bristles(-0.08),
                bristles(-0.04),
                bristles(0.0),
                bristles(0.04),
                bristles(0.08),
            ]
        }
        "Plunger" => vec![
            ring(0.16, 0.026, RED).at(0.0, 0.013, 0.0),
            tapered(0.146, 0.10, 0.05, RED).at(0.0, 0.04, 0.0),
            ellipsoid(0.10, 0.05, 0.10, RED).at(0.0, 0.065, 0.0),
            cylinder(0.046, 0.022, WHITE).at(0.0, 0.094, 0.0),
            cylinder(0.026, 0.19, WOOD).at(0.0, 0.185, 0.0),
            ball(0.042, WOOD).at(0.0, 0.279, 0.0),
        ],
        "Folded Towel" => vec![
            rounded(0.24, 0.032, 0.18, 0.015, BLUE).at(0.0, 0.016, 0.0),
            rounded(0.232, 0.032, 0.174, 0.015, SKY).at(0.0, 0.044, 0.0),
            rounded(0.24, 0.032, 0.18, 0.015, BLUE).at(0.0, 0.072, 0.0),
            // A ribbon with a bow.
            cuboid(0.03, 0.089, 0.1805, YELLOW).at(0.0, 0.0447, 0.0),
            cone(0.04, 0.05, YELLOW)
                .deep(0.018)
                .rotated(rot_x(90.0) * rot_z(90.0))
                .at(0.025, 0.09, 0.0),
            cone(0.04, 0.05, YELLOW)
                .deep(0.018)
                .rotated(rot_x(90.0) * rot_z(-90.0))
                .at(-0.025, 0.09, 0.0),
            ball(0.02, ORANGE).at(0.0, 0.09, 0.0),
        ],
        _ => return None,
    })
}
