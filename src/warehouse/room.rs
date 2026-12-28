//! The shell of the room, its lamps and the props along the walls.

use avian3d::prelude::*;
use bevy::{
    light::{CascadeShadowConfigBuilder, NotShadowCaster},
    prelude::*,
};

use super::{
    layout::{CRATES, CRATES_SIZE, PLANT_SIZE, PLANTS, ROOM, on_floor},
    props::*,
};
use crate::models::{Part, PartShape};

const FLOOR: Color = Color::srgb(0.84, 0.78, 0.70);
const CEILING: Color = Color::srgb(0.95, 0.88, 0.80);
const BEAM: Color = Color::srgb(0.90, 0.70, 0.60);
const SKY: Color = Color::srgb(0.78, 0.91, 0.98);
const LAMP_LIGHT: Color = Color::srgb(1.0, 0.89, 0.75);

/// How far the walls, floor and ceiling reach outwards. They are thick so
/// that nothing can be pushed through them.
const THICKNESS: f32 = 1.0;
const DOOR: Vec2 = Vec2::new(4.4, 3.4);

pub fn spawn_room(mut props: Props) {
    spawn_shell(&mut props);
    spawn_wall_decorations(&mut props);
    spawn_floor_lines(&mut props);
    spawn_ceiling_structure(&mut props);
    spawn_lighting(&mut props);
    spawn_plants_and_crates(&mut props);
}

fn spawn_shell(props: &mut Props) {
    let Vec3 { x, y, z } = ROOM;
    let outside = THICKNESS / 2.0;
    let (wide, deep) = (x + 2.0 * THICKNESS, z + 2.0 * THICKNESS);
    let parts = [
        block([wide, THICKNESS, deep], [0.0, -outside, 0.0], FLOOR),
        block([wide, THICKNESS, deep], [0.0, y + outside, 0.0], CEILING),
        block(
            [wide, y, THICKNESS],
            [0.0, y / 2.0, -z / 2.0 - outside],
            CREAM,
        ),
        block(
            [wide, y, THICKNESS],
            [0.0, y / 2.0, z / 2.0 + outside],
            CREAM,
        ),
        block([THICKNESS, y, z], [-x / 2.0 - outside, y / 2.0, 0.0], CREAM),
        block([THICKNESS, y, z], [x / 2.0 + outside, y / 2.0, 0.0], CREAM),
    ];
    // The sun shines through the ceiling, so the shell casts no shadows.
    props
        .spawn_solid("Room", &parts, Transform::IDENTITY)
        .insert(NotShadowCaster);
}

fn spawn_wall_decorations(props: &mut Props) {
    let (half_x, half_z) = (ROOM.x / 2.0, ROOM.z / 2.0);
    let mut trim = Vec::new();
    // The lower part of the walls, with a rail along its top.
    for (height, center, depth, color) in [(1.2, 0.6, 0.02, MINT), (0.08, 1.24, 0.05, BEAM)] {
        for side in [-1.0, 1.0] {
            let at_z = side * (half_z - depth / 2.0);
            let at_x = side * (half_x - depth / 2.0);
            trim.push(block([ROOM.x, height, depth], [0.0, center, at_z], color));
            trim.push(block([depth, height, ROOM.z], [at_x, center, 0.0], color));
        }
    }

    // The windows, each a frame behind panes. North, then both sides.
    let mut panes = Vec::new();
    for x in [-9.0, 0.0, 9.0] {
        trim.push(block([3.0, 1.5, 0.06], [x, 4.2, 0.03 - half_z], BEAM));
        for pane in [-0.72, 0.72] {
            panes.push(block(
                [1.34, 1.3, 0.02],
                [x + pane, 4.2, 0.07 - half_z],
                SKY,
            ));
        }
    }
    for side in [-1.0, 1.0] {
        for z in [-8.0, 8.0] {
            trim.push(block(
                [0.06, 1.5, 3.0],
                [side * (half_x - 0.03), 4.2, z],
                BEAM,
            ));
            for pane in [-0.72, 0.72] {
                panes.push(block(
                    [0.02, 1.3, 1.34],
                    [side * (half_x - 0.07), 4.2, z + pane],
                    SKY,
                ));
            }
        }
    }
    props.spawn("Wall Trim", &trim, Transform::IDENTITY);
    props.spawn_glowing("Windows", &panes, Transform::IDENTITY);

    // The roll-up loading door: its frame, slats, handle and lights.
    const SLATS: usize = 10;
    const STRIPES: usize = 14;
    let mut door = vec![block([0.7, 0.08, 0.05], [0.0, 0.9, -0.16], INK)];
    let slat = DOOR.y / SLATS as f32;
    for i in 0..SLATS {
        let color = if i % 2 == 0 {
            SKY
        } else {
            Color::srgb(0.68, 0.84, 0.93)
        };
        door.push(soft_block(
            [DOOR.x, slat - 0.01, 0.08],
            [0.0, (i as f32 + 0.5) * slat, -0.08],
            color,
        ));
    }
    for side in [-1.0, 1.0] {
        let x = side * (DOOR.x / 2.0 + 0.14);
        let height = DOOR.y / STRIPES as f32;
        for i in 0..STRIPES {
            let color = if i % 2 == 0 { BUTTER } else { CREAM };
            door.push(block(
                [0.28, height, 0.2],
                [x, (i as f32 + 0.5) * height, -0.1],
                color,
            ));
        }
    }
    door.push(soft_block(
        [DOOR.x + 0.8, 0.45, 0.4],
        [0.0, DOOR.y + 0.2, -0.2],
        CORAL,
    ));
    props.spawn_solid("Loading Door", &door, Transform::from_xyz(0.0, 0.0, half_z));
}

/// The paint is as thin as it can be without flickering, and not solid.
fn spawn_floor_lines(props: &mut Props) {
    const LINE: f32 = 0.16;
    let line = |width: f32, depth: f32, x: f32, z: f32| {
        block([width, 0.006, depth], [x, 0.003, z], BUTTER)
    };

    let mut lines = Vec::new();
    // A walkway around the middle of the room.
    let walkway = Vec2::new(24.0, 17.0);
    for side in [-1.0, 1.0] {
        lines.push(line(walkway.x + LINE, LINE, 0.0, side * walkway.y / 2.0));
        lines.push(line(LINE, walkway.y - LINE, side * walkway.x / 2.0, 0.0));
        // The lane to the loading door.
        let start = walkway.y / 2.0 + LINE / 2.0;
        let length = ROOM.z / 2.0 - start;
        lines.push(line(
            LINE,
            length,
            side * DOOR.x / 2.0,
            start + length / 2.0,
        ));
    }
    // Stripes to keep the space in front of the door clear.
    for i in 0..7 {
        let x = (i as f32 - 3.0) * 0.56;
        lines.push(line(0.22, 1.1, x, 14.0));
    }
    props
        .spawn("Floor Lines", &lines, Transform::IDENTITY)
        .insert(NotShadowCaster);
}

fn spawn_ceiling_structure(props: &mut Props) {
    let top = ROOM.y;
    let mut parts = Vec::new();
    // Trusses across the room: two chords with slanted braces between them.
    for i in 0..7 {
        let x = (i as f32 - 3.0) * 6.0;
        parts.push(block([0.18, 0.14, ROOM.z], [x, top - 0.1, 0.0], BEAM));
        parts.push(block([0.14, 0.12, ROOM.z], [x, top - 0.75, 0.0], BEAM));
        for brace in 0..20 {
            let z = (brace as f32 - 9.5) * 1.5;
            let lean = if brace % 2 == 0 { 1.18 } else { -1.18 };
            parts.push(
                block([0.07, 0.07, 1.6], [x, top - 0.42, z], BEAM)
                    .rotated(Quat::from_rotation_x(lean * 0.35)),
            );
        }
    }
    for z in [-10.0, 0.0, 10.0] {
        parts.push(block([ROOM.x, 0.12, 0.12], [0.0, top - 0.22, z], BEAM));
    }
    // An air duct along the room.
    parts.push(
        Part::new(PartShape::Cylinder, Vec3::new(0.6, ROOM.x, 0.6), MINT)
            .at(0.0, top - 1.15, -5.0)
            .rotated(Quat::from_rotation_z(std::f32::consts::FRAC_PI_2)),
    );
    for i in 0..9 {
        parts.push(
            Part::new(PartShape::Cylinder, Vec3::new(0.68, 0.1, 0.68), CREAM)
                .at((i as f32 - 4.0) * 4.5, top - 1.15, -5.0)
                .rotated(Quat::from_rotation_z(std::f32::consts::FRAC_PI_2)),
        );
    }
    props
        .spawn("Ceiling Structure", &parts, Transform::IDENTITY)
        .insert(NotShadowCaster);
}

fn spawn_lighting(props: &mut Props) {
    props.commands.insert_resource(GlobalAmbientLight {
        color: Color::srgb(1.0, 0.96, 0.92),
        brightness: 1500.0,
        ..default()
    });
    props.commands.spawn((
        Name::new("Sun"),
        DirectionalLight {
            color: Color::srgb(1.0, 0.92, 0.80),
            illuminance: 4000.0,
            shadow_maps_enabled: true,
            ..default()
        },
        CascadeShadowConfigBuilder {
            maximum_distance: 45.0,
            first_cascade_far_bound: 6.0,
            ..default()
        }
        .build(),
        Transform::from_xyz(4.0, 12.0, 5.0).looking_at(Vec3::ZERO, Vec3::Y),
    ));

    let shade = [
        block([0.03, 1.1, 0.03], [0.0, 0.75, 0.0], INK),
        Part::new(
            PartShape::Frustum { top: 0.3 },
            Vec3::new(0.9, 0.35, 0.9),
            CORAL,
        )
        .at(0.0, 0.15, 0.0),
    ];
    let bulb = [Part::new(PartShape::Sphere, Vec3::splat(0.4), CREAM)];
    for x in [-15.0, -5.0, 5.0, 15.0] {
        for z in [-9.0, 0.0, 9.0] {
            let at = Transform::from_xyz(x, 4.7, z);
            props.spawn("Lamp", &shade, at).insert(NotShadowCaster);
            props.spawn_glowing("Bulb", &bulb, at);
            props.commands.spawn((
                Name::new("Lamp Light"),
                PointLight {
                    color: LAMP_LIGHT,
                    intensity: 250_000.0,
                    range: 14.0,
                    ..default()
                },
                // Below the shade.
                at.with_translation(at.translation - Vec3::Y * 0.3),
            ));
        }
    }
}

fn spawn_plants_and_crates(props: &mut Props) {
    const LEAF: Color = Color::srgb(0.52, 0.76, 0.52);
    let size = PLANT_SIZE;
    let mut plant = vec![
        Part::new(
            PartShape::Frustum { top: 1.3 },
            Vec3::new(0.4, 0.45, 0.4),
            CORAL,
        )
        .at(0.0, 0.225, 0.0),
        Part::new(PartShape::Sphere, Vec3::new(size, 0.8, size), LEAF).at(0.0, 0.85, 0.0),
    ];
    plant.push(
        Part::new(
            PartShape::Sphere,
            Vec3::new(0.55, 0.6, 0.55),
            Color::srgb(0.62, 0.84, 0.58),
        )
        .at(0.05, 1.3, 0.0),
    );
    for corner in PLANTS {
        props
            .spawn("Potted Plant", &plant, on_floor(corner))
            .insert((
                RigidBody::Static,
                Collider::compound(vec![(
                    Vec3::Y * 0.8,
                    Quat::IDENTITY,
                    Collider::cylinder(size / 2.0, 1.6),
                )]),
            ));
    }

    let mut crates = Vec::new();
    let half = CRATES_SIZE / 2.0;
    for ([x, y, z], side) in [
        ([-half.x + 0.5, 0.5, 0.0], 1.0),
        ([half.x - 0.5, 0.45, 0.05], 0.9),
        ([-0.35, 1.35, 0.0], 0.7),
    ] {
        crates.push(block([side - 0.06; 3], [x, y, z], WOOD));
        for edge in [-1.0, 1.0] {
            let at = edge * (side / 2.0 - 0.05);
            crates.push(block([side, 0.1, side], [x, y + at, z], DARK_WOOD));
            for other in [-1.0, 1.0] {
                let across = other * (side / 2.0 - 0.05);
                crates.push(block(
                    [0.1, side - 0.2, 0.1],
                    [x + at, y, z + across],
                    DARK_WOOD,
                ));
            }
        }
    }
    props.spawn_solid("Crates", &crates, on_floor(CRATES));
}
