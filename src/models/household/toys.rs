use super::*;

pub fn recipe(name: &str) -> Option<Vec<Part>> {
    Some(match name {
        "Teddy Bear" => {
            let ear = |x| {
                cylinder(0.052, 0.03, BROWN)
                    .rotated(rot_x(90.0))
                    .at(x, 0.242, -0.005)
            };
            let arm = |x: f32| {
                ellipsoid(0.045, 0.06, 0.045, WOOD)
                    .rotated(rot_z(x * 450.0))
                    .at(x, 0.105, 0.03)
            };
            let leg = |x| ellipsoid(0.058, 0.055, 0.06, WOOD).at(x, 0.0275, 0.05);
            let eye = |x| {
                cylinder(0.014, 0.01, DARK)
                    .rotated(rot_x(90.0))
                    .at(x, 0.202, 0.058)
            };
            vec![
                rounded(0.14, 0.14, 0.12, 0.06, WOOD).at(0.0, 0.07, -0.015),
                rounded(0.15, 0.125, 0.12, 0.06, WOOD).at(0.0, 0.19, 0.0),
                ear(-0.055),
                ear(0.055),
                arm(-0.0755),
                arm(0.0755),
                leg(-0.048),
                leg(0.048),
                ellipsoid(0.056, 0.042, 0.04, CREAM).at(0.0, 0.175, 0.056),
                eye(-0.03),
                eye(0.03),
                cylinder(0.02, 0.01, DARK)
                    .deep(0.013)
                    .rotated(rot_x(90.0))
                    .at(0.0, 0.184, 0.074),
            ]
        }
        "Toy Car" => {
            // Each axle is one long cylinder, whose ends are the wheels.
            let wheels = |z| {
                cylinder(0.054, 0.13, DARK)
                    .rotated(rot_z(90.0))
                    .at(0.0, 0.027, z)
            };
            let hubs = |z| {
                cylinder(0.024, 0.1315, WHITE)
                    .rotated(rot_z(90.0))
                    .at(0.0, 0.027, z)
            };
            let lamp = |x| {
                cylinder(0.024, 0.008, YELLOW)
                    .rotated(rot_x(90.0))
                    .at(x, 0.05, 0.1115)
            };
            vec![
                rounded(0.12, 0.05, 0.23, 0.02, RED).at(0.0, 0.043, 0.0),
                rounded(0.10, 0.06, 0.12, 0.02, RED).at(0.0, 0.08, -0.02),
                cuboid(0.102, 0.026, 0.075, SKY).at(0.0, 0.082, -0.02),
                cuboid(0.07, 0.026, 0.122, SKY).at(0.0, 0.082, -0.02),
                wheels(-0.065),
                wheels(0.065),
                hubs(-0.065),
                hubs(0.065),
                lamp(-0.036),
                lamp(0.036),
                cuboid(0.036, 0.012, 0.006, WHITE).at(0.0, 0.042, 0.113),
            ]
        }
        "Beach Ball" => {
            // Two flattened spheres show through the white one as wedges.
            let wedges = |turn, color| {
                ellipsoid(0.24, 0.24, 0.164, color)
                    .rotated(rot_y(turn))
                    .at(0.0, 0.12, 0.0)
            };
            vec![
                ball(0.222, WHITE).at(0.0, 0.12, 0.0),
                wedges(0.0, RED),
                wedges(90.0, BLUE),
                cylinder(0.062, 0.008, YELLOW).at(0.0, 0.236, 0.0),
                cylinder(0.062, 0.008, YELLOW).at(0.0, 0.004, 0.0),
            ]
        }
        "Alphabet Block" => {
            // The panels and letters go right through, so opposite sides match.
            let across = rot_y(90.0);
            let up = rot_x(-90.0);
            let center = |part: Part| part.at(part.offset.x, part.offset.y + 0.065, part.offset.z);
            [
                rounded(0.124, 0.124, 0.124, 0.012, WOOD),
                cuboid(0.098, 0.098, 0.127, CREAM),
                cuboid(0.127, 0.098, 0.098, CREAM),
                cuboid(0.098, 0.127, 0.098, CREAM),
                // A
                cuboid(0.015, 0.076, 0.13, RED)
                    .rotated(rot_z(-20.0))
                    .at(-0.0145, 0.0, 0.0),
                cuboid(0.015, 0.076, 0.13, RED)
                    .rotated(rot_z(20.0))
                    .at(0.0145, 0.0, 0.0),
                cuboid(0.036, 0.013, 0.1296, RED).at(0.0, -0.014, 0.0),
                // X
                cuboid(0.016, 0.084, 0.13, BLUE).rotated(across * rot_z(35.0)),
                cuboid(0.016, 0.084, 0.1296, BLUE).rotated(across * rot_z(-35.0)),
                // H
                cuboid(0.016, 0.07, 0.13, GREEN)
                    .rotated(up)
                    .at(-0.022, 0.0, 0.0),
                cuboid(0.016, 0.07, 0.13, GREEN)
                    .rotated(up)
                    .at(0.022, 0.0, 0.0),
                cuboid(0.04, 0.015, 0.1296, GREEN).rotated(up),
            ]
            .map(center)
            .to_vec()
        }
        "Stacking Rings" => vec![
            cylinder(0.15, 0.02, WHITE).at(0.0, 0.01, 0.0),
            tapered(0.05, 0.03, 0.17, WHITE).at(0.0, 0.10, 0.0),
            ring(0.18, 0.058, BLUE).at(0.0, 0.045, 0.0),
            ring(0.148, 0.052, YELLOW).at(0.0, 0.095, 0.0),
            ring(0.116, 0.044, PINK).at(0.0, 0.14, 0.0),
            ball(0.056, RED).at(0.0, 0.192, 0.0),
        ],
        "Toy Rocket" => {
            let fins = |turn| {
                Part::new(
                    PartShape::Frustum { top: 0.55 },
                    Vec3::new(0.15, 0.09, 0.016),
                    RED,
                )
                .rotated(rot_y(turn))
                .at(0.0, 0.045, 0.0)
            };
            vec![
                tapered(0.05, 0.036, 0.03, DARK).at(0.0, 0.015, 0.0),
                tapered(0.07, 0.10, 0.06, WHITE).at(0.0, 0.055, 0.0),
                cylinder(0.10, 0.11, WHITE).at(0.0, 0.14, 0.0),
                cylinder(0.102, 0.012, BLUE).at(0.0, 0.092, 0.0),
                cylinder(0.106, 0.012, BLUE).at(0.0, 0.192, 0.0),
                tapered(0.10, 0.06, 0.05, RED).at(0.0, 0.22, 0.0),
                cone(0.06, 0.045, RED).at(0.0, 0.2675, 0.0),
                fins(0.0),
                fins(90.0),
                // The window.
                ring(0.062, 0.014, YELLOW)
                    .rotated(rot_x(90.0))
                    .at(0.0, 0.145, 0.046),
                cylinder(0.05, 0.01, SKY)
                    .rotated(rot_x(90.0))
                    .at(0.0, 0.145, 0.0465),
            ]
        }
        "Robot" => {
            let arm = |x| capsule(0.034, 0.10, ORANGE).at(x, 0.095, 0.0);
            let foot = |x| cuboid(0.05, 0.036, 0.13, ORANGE).at(x, 0.018, 0.0);
            let eye = |x| {
                cylinder(0.032, 0.01, YELLOW)
                    .rotated(rot_x(90.0))
                    .at(x, 0.185, 0.05)
            };
            vec![
                rounded(0.115, 0.10, 0.10, 0.015, MINT).at(0.0, 0.085, 0.0),
                rounded(0.135, 0.08, 0.10, 0.018, MINT).at(0.0, 0.175, 0.0),
                cylinder(0.012, 0.025, STEEL).at(0.0, 0.2225, 0.0),
                ball(0.026, RED).at(0.0, 0.237, 0.0),
                arm(-0.073),
                arm(0.073),
                foot(-0.032),
                foot(0.032),
                eye(-0.03),
                eye(0.03),
                cuboid(0.05, 0.009, 0.006, DARK).at(0.0, 0.155, 0.049),
                cuboid(0.07, 0.045, 0.006, WHITE).at(0.0, 0.092, 0.049),
            ]
        }
        "Spinning Top" => vec![
            tapered(0.022, 0.05, 0.025, WOOD).at(0.0, 0.0125, 0.0),
            tapered(0.05, 0.15, 0.045, PURPLE).at(0.0, 0.0475, 0.0),
            cylinder(0.16, 0.022, YELLOW).at(0.0, 0.08, 0.0),
            tapered(0.15, 0.09, 0.022, PURPLE).at(0.0, 0.10, 0.0),
            tapered(0.09, 0.03, 0.014, PINK).at(0.0, 0.117, 0.0),
            cylinder(0.02, 0.04, WOOD).at(0.0, 0.135, 0.0),
            ball(0.036, RED).at(0.0, 0.152, 0.0),
        ],
        "Toy Train" => {
            let wheels = |z| {
                cylinder(0.052, 0.12, RED)
                    .rotated(rot_z(90.0))
                    .at(0.0, 0.026, z)
            };
            with(
                vec![
                    cuboid(0.096, 0.028, 0.25, DARK).at(0.0, 0.036, 0.0),
                    cylinder(0.08, 0.15, BLUE)
                        .rotated(rot_x(90.0))
                        .at(0.0, 0.085, 0.045),
                    rounded(0.10, 0.105, 0.085, 0.012, GREEN).at(0.0, 0.10, -0.075),
                    rounded(0.12, 0.018, 0.11, 0.008, YELLOW).at(0.0, 0.157, -0.07),
                    tapered(0.026, 0.048, 0.055, YELLOW).at(0.0, 0.1425, 0.075),
                    wheels(-0.075),
                    wheels(0.075),
                ],
                Face::new(0.087, 0.12, 0.034).smile(),
            )
        }
        "Toy Dinosaur" => {
            let leg = |x, z| cylinder(0.046, 0.06, GREEN).at(x, 0.03, z);
            let spike = |y, z, lean| {
                cone(0.04, 0.04, ORANGE)
                    .deep(0.045)
                    .rotated(rot_x(lean))
                    .at(0.0, y, z)
            };
            let eye = |x: f32| {
                cylinder(0.014, 0.006, DARK)
                    .rotated(rot_z(90.0))
                    .at(x, 0.19, 0.105)
            };
            vec![
                rounded(0.12, 0.09, 0.15, 0.045, GREEN).at(0.0, 0.085, -0.01),
                capsule(0.058, 0.13, GREEN)
                    .rotated(rot_x(25.0))
                    .at(0.0, 0.145, 0.062),
                rounded(0.072, 0.062, 0.08, 0.03, GREEN).at(0.0, 0.187, 0.095),
                cone(0.07, 0.10, GREEN)
                    .rotated(rot_x(-80.0))
                    .at(0.0, 0.0755, -0.0855),
                leg(-0.041, 0.035),
                leg(0.041, 0.035),
                leg(-0.041, -0.05),
                leg(0.041, -0.05),
                spike(0.14, 0.005, 0.0),
                spike(0.135, -0.045, -20.0),
                eye(-0.035),
                eye(0.035),
            ]
        }
        "Toy Drum" => {
            // Each cord goes through the drum and shows on both sides.
            let cord = |turn: f32, lean: f32| {
                cuboid(0.009, 0.098, 0.186, WHITE)
                    .rotated(rot_y(turn) * rot_z(lean))
                    .at(0.0, 0.062, 0.0)
            };
            let stick = |turn: f32| {
                capsule(0.014, 0.16, WOOD)
                    .rotated(rot_y(turn) * rot_z(90.0))
                    .at(0.0, 0.138, 0.0)
            };
            vec![
                cylinder(0.18, 0.11, RED).at(0.0, 0.062, 0.0),
                cylinder(0.20, 0.022, YELLOW).at(0.0, 0.011, 0.0),
                cylinder(0.20, 0.022, YELLOW).at(0.0, 0.113, 0.0),
                cylinder(0.18, 0.006, WHITE).at(0.0, 0.1255, 0.0),
                cord(-22.5, 30.0),
                cord(22.5, -30.0),
                cord(67.5, 30.0),
                cord(112.5, -30.0),
                stick(25.0),
                stick(-25.0),
                ball(0.024, WOOD).at(0.07, 0.138, 0.033),
                ball(0.024, WOOD).at(0.07, 0.138, -0.033),
            ]
        }
        "Toy Boat" => {
            // A cone squashed flat makes a triangular sail.
            let sail = |length, height, color| {
                cone(length, height, color).deep(0.012).rotated(rot_y(90.0))
            };
            vec![
                rounded(0.13, 0.07, 0.17, 0.014, RED).at(0.0, 0.035, -0.035),
                cone(0.128, 0.076, RED)
                    .deep(0.066)
                    .rotated(rot_x(90.0))
                    .at(0.0, 0.036, 0.082),
                rounded(0.10, 0.02, 0.15, 0.008, CREAM).at(0.0, 0.068, -0.03),
                cylinder(0.016, 0.17, WOOD).at(0.0, 0.15, 0.0),
                sail(0.12, 0.15, WHITE).at(0.0, 0.158, -0.045),
                sail(0.075, 0.11, YELLOW).at(0.0, 0.142, 0.05),
                cuboid(0.014, 0.018, 0.092, BLUE).at(0.0, 0.106, -0.045),
                cylinder(0.024, 0.1305, SKY)
                    .rotated(rot_z(90.0))
                    .at(0.0, 0.038, -0.07),
                cylinder(0.024, 0.1305, SKY)
                    .rotated(rot_z(90.0))
                    .at(0.0, 0.038, -0.01),
            ]
        }
        _ => return None,
    })
}
