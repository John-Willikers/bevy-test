use super::*;

pub fn recipe(name: &str) -> Option<Vec<Part>> {
    Some(match name {
        "Pencil" => with(
            vec![
                cylinder(0.054, 0.034, PINK).at(0.0, 0.017, 0.0),
                cylinder(0.06, 0.024, STEEL).at(0.0, 0.043, 0.0),
                cylinder(0.056, 0.15, YELLOW).at(0.0, 0.13, 0.0),
                tapered(0.056, 0.022, 0.05, CREAM).at(0.0, 0.23, 0.0),
                cone(0.022, 0.025, DARK).at(0.0, 0.2675, 0.0),
            ],
            Face::new(0.135, 0.028, 0.026).curve(0.028).blushing_smile(),
        ),
        "Notebook" => with(
            vec![
                rounded(0.19, 0.012, 0.25, 0.005, PURPLE).at(0.0, 0.006, 0.0),
                cuboid(0.178, 0.036, 0.236, WHITE).at(0.004, 0.029, 0.0),
                rounded(0.19, 0.012, 0.25, 0.005, PURPLE).at(0.0, 0.052, 0.0),
                rounded(0.022, 0.058, 0.25, 0.01, BLUE).at(-0.084, 0.029, 0.0),
                cuboid(0.014, 0.06, 0.2502, YELLOW).at(0.072, 0.0298, 0.0),
                cuboid(0.11, 0.002, 0.10, CREAM).at(-0.006, 0.0585, -0.02),
            ],
            Face::new(0.0601, -0.018, 0.05)
                .x(-0.006)
                .pitch(-90.0)
                .smile(),
        ),
        "Scissors" => {
            let half = |side: f32| {
                let z = 0.009 * side;
                [
                    ring(0.072, 0.028, ORANGE)
                        .deep(0.095)
                        .rotated(rot_x(90.0))
                        .at(0.034 * side, 0.0475, z),
                    // Crosses over to the other side above the pivot.
                    Part::new(
                        PartShape::Frustum { top: 0.25 },
                        Vec3::new(0.036, 0.17, 0.016),
                        STEEL,
                    )
                    .rotated(rot_z(11.0 * side))
                    .at(0.004 * side, 0.156, z),
                ]
            };
            let mut parts = half(1.0).to_vec();
            parts.extend(half(-1.0));
            parts.push(
                cylinder(0.026, 0.056, YELLOW)
                    .rotated(rot_x(90.0))
                    .at(0.0, 0.12, 0.0),
            );
            parts
        }
        "Tape Dispenser" => with(
            vec![
                rounded(0.09, 0.05, 0.20, 0.018, MINT).at(0.0, 0.025, 0.0),
                cylinder(0.09, 0.05, YELLOW)
                    .rotated(rot_z(90.0))
                    .at(0.0, 0.075, -0.03),
                cylinder(0.056, 0.056, WHITE)
                    .rotated(rot_z(90.0))
                    .at(0.0, 0.075, -0.03),
                cylinder(0.022, 0.08, MINT)
                    .rotated(rot_z(90.0))
                    .at(0.0, 0.075, -0.03),
                rounded(0.064, 0.04, 0.03, 0.008, MINT).at(0.0, 0.06, 0.07),
                cuboid(0.066, 0.01, 0.008, STEEL).at(0.0, 0.08, 0.083),
                // The loose end of the tape.
                cuboid(0.048, 0.003, 0.10, YELLOW)
                    .rotated(rot_x(19.0))
                    .at(0.0, 0.10, 0.035),
            ],
            Face::new(0.026, 0.10, 0.036).smile(),
        ),
        "Glue Bottle" => with(
            vec![
                cylinder(0.088, 0.115, WHITE).at(0.0, 0.0575, 0.0),
                cylinder(0.09, 0.075, BLUE).at(0.0, 0.055, 0.0),
                tapered(0.088, 0.042, 0.03, WHITE).at(0.0, 0.13, 0.0),
                cylinder(0.05, 0.016, ORANGE).at(0.0, 0.15, 0.0),
                tapered(0.04, 0.014, 0.054, ORANGE).at(0.0, 0.183, 0.0),
            ],
            Face::new(0.055, 0.045, 0.036).curve(0.045).smile(),
        ),
        "Stapler" => {
            let tilt = rot_x(-10.0);
            let eye = |x| {
                cylinder(0.016, 0.006, DARK)
                    .rotated(tilt * rot_x(90.0))
                    .at(x, 0.083, 0.093)
            };
            vec![
                rounded(0.08, 0.022, 0.21, 0.01, RED).at(0.0, 0.011, 0.0),
                rounded(0.066, 0.034, 0.19, 0.015, RED)
                    .rotated(tilt)
                    .at(0.0, 0.065, 0.0),
                cuboid(0.042, 0.016, 0.17, STEEL)
                    .rotated(tilt)
                    .at(0.0, 0.046, 0.004),
                cylinder(0.04, 0.074, DARK)
                    .rotated(rot_z(90.0))
                    .at(0.0, 0.036, -0.075),
                cuboid(0.05, 0.004, 0.04, STEEL).at(0.0, 0.022, 0.07),
                eye(-0.018),
                eye(0.018),
            ]
        }
        "Crayon Box" => {
            let crayon = |x: f32, top: f32, color| {
                [
                    cylinder(0.032, 0.05, color).at(x, top - 0.045, 0.0),
                    cone(0.026, 0.022, color).at(x, top - 0.011, 0.0),
                ]
            };
            let mut parts = vec![
                cuboid(0.14, 0.125, 0.066, YELLOW).at(0.0, 0.0625, 0.0),
                cuboid(0.12, 0.004, 0.05, DARK).at(0.0, 0.124, 0.0),
                cuboid(0.1405, 0.05, 0.07, GREEN).at(0.0, 0.055, 0.0),
            ];
            parts.extend(crayon(-0.048, 0.165, RED));
            parts.extend(crayon(-0.016, 0.18, BLUE));
            parts.extend(crayon(0.016, 0.17, PURPLE));
            parts.extend(crayon(0.048, 0.178, ORANGE));
            parts
        }
        "Watering Can" => {
            let tilt = rot_z(36.0);
            with(
                vec![
                    cylinder(0.145, 0.13, SKY).at(0.015, 0.065, 0.0),
                    cylinder(0.15, 0.014, WHITE).at(0.015, 0.13, 0.0),
                    cylinder(0.125, 0.002, DARK).at(0.015, 0.1375, 0.0),
                    tapered(0.036, 0.024, 0.14, SKY)
                        .rotated(tilt)
                        .at(-0.0725, 0.103, 0.0),
                    tapered(0.026, 0.058, 0.028, YELLOW)
                        .rotated(tilt)
                        .at(-0.109, 0.160, 0.0),
                    ring(0.11, 0.018, WHITE)
                        .rotated(rot_x(90.0))
                        .at(0.015, 0.144, 0.0),
                    ring(0.10, 0.018, WHITE)
                        .rotated(rot_x(90.0))
                        .at(0.09, 0.08, 0.0),
                ],
                Face::new(0.065, 0.0725, 0.05)
                    .x(0.015)
                    .curve(0.0725)
                    .smile(),
            )
        }
        "Flower Pot" => {
            let mut parts = vec![
                tapered(0.12, 0.165, 0.09, ORANGE).at(0.0, 0.045, 0.0),
                cylinder(0.18, 0.026, ORANGE).at(0.0, 0.095, 0.0),
                cylinder(0.155, 0.003, BROWN).at(0.0, 0.1085, 0.0),
                cylinder(0.014, 0.10, GREEN).at(0.0, 0.155, 0.0),
                ellipsoid(0.055, 0.02, 0.03, GREEN)
                    .rotated(rot_z(35.0))
                    .at(0.028, 0.133, 0.0),
                ellipsoid(0.055, 0.02, 0.03, GREEN)
                    .rotated(rot_z(-35.0))
                    .at(-0.028, 0.133, 0.0),
                cylinder(0.04, 0.022, YELLOW)
                    .rotated(rot_x(90.0))
                    .at(0.0, 0.203, 0.018),
            ];
            parts.extend((0..5).map(|petal| {
                let (sin, cos) = (petal as f32 * 72.0).to_radians().sin_cos();
                ellipsoid(0.046, 0.046, 0.022, PINK).at(0.034 * sin, 0.203 + 0.034 * cos, 0.014)
            }));
            parts
        }
        "Garden Trowel" => vec![
            capsule(0.046, 0.125, ORANGE).at(0.0, 0.0625, -0.012),
            cylinder(0.05, 0.012, WHITE).at(0.0, 0.10, -0.01),
            cylinder(0.018, 0.07, STEEL)
                .rotated(rot_x(18.0))
                .at(0.0, 0.145, 0.0),
            tapered(0.066, 0.10, 0.075, STEEL)
                .deep(0.018)
                .at(0.0, 0.1875, 0.016),
            cone(0.10, 0.065, STEEL).deep(0.027).at(0.0, 0.2575, 0.016),
            capsule(0.02, 0.09, WHITE).at(0.0, 0.205, 0.0245),
        ],
        "Cactus" => with(
            vec![
                tapered(0.11, 0.145, 0.07, RED).at(0.0, 0.035, 0.0),
                cylinder(0.16, 0.022, RED).at(0.0, 0.071, 0.0),
                cylinder(0.14, 0.003, BROWN).at(0.0, 0.082, 0.0),
                capsule(0.08, 0.17, GREEN).at(0.0, 0.142, 0.0),
                capsule(0.036, 0.075, GREEN)
                    .rotated(rot_z(35.0))
                    .at(-0.05, 0.15, 0.0),
                capsule(0.036, 0.065, GREEN)
                    .rotated(rot_z(-35.0))
                    .at(0.052, 0.172, 0.0),
                ellipsoid(0.044, 0.028, 0.044, PINK).at(0.0, 0.226, 0.0),
            ],
            Face::new(0.15, 0.04, 0.034).curve(0.04).smile(),
        ),
        "Birdhouse" => {
            let roof = |side: f32| {
                cuboid(0.13, 0.018, 0.18, RED)
                    .rotated(rot_z(-45.0 * side))
                    .at(0.0475 * side, 0.2145, 0.0)
            };
            let eye = |x| {
                cylinder(0.008, 0.006, DARK)
                    .rotated(rot_x(90.0))
                    .at(x, 0.143, 0.080)
            };
            vec![
                cuboid(0.18, 0.02, 0.17, WOOD).at(0.0, 0.01, 0.0),
                cuboid(0.14, 0.15, 0.14, SKY).at(0.0, 0.095, 0.0),
                cuboid(0.0985, 0.0985, 0.1395, SKY)
                    .rotated(rot_z(45.0))
                    .at(0.0, 0.17, 0.0),
                roof(-1.0),
                roof(1.0),
                cylinder(0.066, 0.006, DARK)
                    .rotated(rot_x(90.0))
                    .at(0.0, 0.135, 0.07),
                // A chick looks out above its perch.
                ellipsoid(0.048, 0.048, 0.04, YELLOW).at(0.0, 0.135, 0.063),
                cone(0.014, 0.012, ORANGE)
                    .rotated(rot_x(90.0))
                    .at(0.0, 0.134, 0.0835),
                eye(-0.011),
                eye(0.011),
                cylinder(0.014, 0.022, WOOD)
                    .rotated(rot_x(90.0))
                    .at(0.0, 0.085, 0.079),
            ]
        }
        _ => return None,
    })
}
