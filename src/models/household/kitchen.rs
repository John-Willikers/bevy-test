use super::*;

pub fn recipe(name: &str) -> Option<Vec<Part>> {
    Some(match name {
        "Frying Pan" => vec![
            tapered(0.14, 0.176, 0.045, RED).at(0.0, 0.0225, -0.06),
            ring(0.18, 0.016, RED).at(0.0, 0.044, -0.06),
            cylinder(0.155, 0.004, DARK).at(0.0, 0.045, -0.06),
            // A fried egg.
            cylinder(0.11, 0.008, WHITE)
                .deep(0.095)
                .at(0.005, 0.05, -0.06),
            ellipsoid(0.045, 0.034, 0.045, YELLOW).at(0.012, 0.053, -0.065),
            capsule(0.034, 0.14, WOOD)
                .rotated(rot_x(90.0))
                .at(0.0, 0.036, 0.08),
        ],
        "Cooking Pot" => with(
            vec![
                cylinder(0.19, 0.115, BLUE).at(0.0, 0.0575, 0.0),
                cylinder(0.20, 0.014, WHITE).at(0.0, 0.115, 0.0),
                ellipsoid(0.185, 0.08, 0.185, SKY).at(0.0, 0.118, 0.0),
                ball(0.036, WHITE).at(0.0, 0.162, 0.0),
                rounded(0.06, 0.022, 0.08, 0.01, WHITE).at(-0.105, 0.085, 0.0),
                rounded(0.06, 0.022, 0.08, 0.01, WHITE).at(0.105, 0.085, 0.0),
            ],
            Face::new(0.06, 0.095, 0.07).curve(0.095).smile(),
        ),
        "Mug" => with(
            vec![
                cylinder(0.12, 0.126, MINT).at(-0.02, 0.063, 0.0),
                cylinder(0.10, 0.006, BROWN).at(-0.02, 0.127, 0.0),
                ring(0.085, 0.022, MINT)
                    .rotated(rot_x(90.0))
                    .at(0.0375, 0.065, 0.0),
            ],
            Face::new(0.065, 0.06, 0.045)
                .x(-0.02)
                .curve(0.06)
                .blushing_smile(),
        ),
        "Teapot" => vec![
            ellipsoid(0.17, 0.14, 0.17, PURPLE).at(0.0, 0.08, 0.0),
            cylinder(0.10, 0.02, WHITE).at(0.0, 0.01, 0.0),
            tapered(0.09, 0.07, 0.014, WHITE).at(0.0, 0.145, 0.0),
            ball(0.036, YELLOW).at(0.0, 0.162, 0.0),
            tapered(0.055, 0.028, 0.11, PURPLE)
                .rotated(rot_z(48.0))
                .at(-0.08, 0.09, 0.0),
            ring(0.10, 0.02, WHITE)
                .rotated(rot_x(90.0))
                .at(0.08, 0.085, 0.0),
        ],
        "Rolling Pin" => vec![
            cylinder(0.076, 0.18, WOOD).at(0.0, 0.15, 0.0),
            cylinder(0.08, 0.012, CREAM).at(0.0, 0.09, 0.0),
            cylinder(0.08, 0.012, CREAM).at(0.0, 0.21, 0.0),
            capsule(0.04, 0.085, RED).at(0.0, 0.0425, 0.0),
            capsule(0.04, 0.085, RED).at(0.0, 0.2575, 0.0),
        ],
        "Whisk" => {
            let wire = |turn: f32| {
                ring(0.10, 0.01, STEEL)
                    .deep(0.17)
                    .rotated(rot_y(turn) * rot_x(90.0))
                    .at(0.0, 0.195, 0.0)
            };
            vec![
                tapered(0.045, 0.032, 0.115, PINK).at(0.0, 0.0625, 0.0),
                cylinder(0.05, 0.012, WHITE).at(0.0, 0.006, 0.0),
                cylinder(0.04, 0.016, WHITE).at(0.0, 0.122, 0.0),
                wire(0.0),
                wire(60.0),
                wire(120.0),
            ]
        }
        "Spatula" => {
            let tilt = rot_x(20.0);
            let slot = |x| {
                cuboid(0.012, 0.06, 0.022, DARK)
                    .rotated(tilt)
                    .at(x, 0.245, 0.0)
            };
            vec![
                capsule(0.04, 0.15, MINT).at(0.0, 0.075, -0.01),
                cylinder(0.018, 0.08, STEEL).at(0.0, 0.17, -0.016),
                rounded(0.10, 0.11, 0.02, 0.01, STEEL)
                    .rotated(tilt)
                    .at(0.0, 0.245, 0.0),
                slot(-0.026),
                slot(0.0),
                slot(0.026),
            ]
        }
        "Mixing Bowl" => vec![
            cylinder(0.14, 0.014, WHITE).at(0.0, 0.007, 0.0),
            tapered(0.13, 0.19, 0.055, YELLOW).at(0.0, 0.0375, 0.0),
            tapered(0.19, 0.215, 0.022, WHITE).at(0.0, 0.074, 0.0),
            tapered(0.215, 0.24, 0.03, YELLOW).at(0.0, 0.10, 0.0),
            ring(0.25, 0.02, YELLOW).at(0.0, 0.113, 0.0),
            // Pink batter with a little peak.
            cylinder(0.22, 0.004, PINK).at(0.0, 0.114, 0.0),
            tapered(0.10, 0.03, 0.014, PINK).at(0.02, 0.122, 0.01),
        ],
        "Toaster" => with(
            vec![
                rounded(0.235, 0.14, 0.15, 0.04, RED).at(-0.0075, 0.074, 0.0),
                cuboid(0.17, 0.02, 0.12, DARK).at(-0.0075, 0.01, 0.0),
                rounded(0.13, 0.09, 0.026, 0.012, WOOD).at(-0.0075, 0.135, -0.03),
                rounded(0.13, 0.09, 0.026, 0.012, WOOD).at(-0.0075, 0.125, 0.03),
                cuboid(0.03, 0.02, 0.04, WHITE).at(0.11, 0.09, 0.0),
            ],
            Face::new(0.07, 0.075, 0.07).x(-0.0075).blushing_smile(),
        ),
        "Oven Mitt" => vec![
            capsule(0.135, 0.19, ORANGE)
                .deep(0.074)
                .at(-0.0225, 0.155, 0.0),
            capsule(0.056, 0.115, ORANGE)
                .rotated(rot_z(-38.0))
                .at(0.044, 0.125, 0.0),
            rounded(0.134, 0.06, 0.08, 0.02, WHITE).at(-0.0225, 0.03, 0.0),
            // A heart.
            cylinder(0.036, 0.01, RED)
                .rotated(rot_x(90.0))
                .at(-0.0355, 0.17, 0.034),
            cylinder(0.036, 0.01, RED)
                .rotated(rot_x(90.0))
                .at(-0.0095, 0.17, 0.034),
            cuboid(0.036, 0.036, 0.01, RED)
                .rotated(rot_z(45.0))
                .at(-0.0225, 0.158, 0.034),
        ],
        "Cutting Board" => with(
            vec![
                rounded(0.20, 0.23, 0.052, 0.02, WOOD).at(0.0, 0.115, 0.0),
                cuboid(0.018, 0.19, 0.054, BROWN).at(-0.072, 0.115, 0.0),
                cuboid(0.018, 0.19, 0.054, BROWN).at(0.072, 0.115, 0.0),
                ring(0.10, 0.032, WOOD)
                    .rotated(rot_x(90.0))
                    .at(0.0, 0.25, 0.0),
            ],
            Face::new(0.12, 0.027, 0.06).blushing_smile(),
        ),
        "Salt Shaker" => {
            let hole = |x, z| cylinder(0.009, 0.006, DARK).at(x, 0.146, z);
            with(
                vec![
                    tapered(0.09, 0.064, 0.10, SKY).at(0.0, 0.05, 0.0),
                    cylinder(0.072, 0.022, STEEL).at(0.0, 0.111, 0.0),
                    ellipsoid(0.07, 0.056, 0.07, STEEL).at(0.0, 0.122, 0.0),
                    hole(-0.013, 0.006),
                    hole(0.013, 0.006),
                    hole(0.0, -0.013),
                ],
                Face::new(0.05, 0.0385, 0.036)
                    .curve(0.0385)
                    .pitch(-7.0)
                    .smile(),
            )
        }
        _ => return None,
    })
}
