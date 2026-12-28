//! The packing station, which grows with the number of open slots, and the
//! pallet for finished boxes.

use avian3d::prelude::*;
use bevy::{
    camera::primitives::{Frustum, Sphere},
    prelude::*,
};

use super::{layout::*, packing_box::place_target, props::*};
use crate::{
    core::{
        ArrivingSection, GameState, MAX_OPEN_SLOTS, PackingStation, PalletSpot, PlayerCamera,
        StationSlot,
    },
    models::{Part, PartShape},
};

const TOP: f32 = 0.06;
const PALLET_HEIGHT: f32 = 0.15;

/// The piece of the table below one [`StationSlot`]. There is one for each
/// open slot. It is solid and in its place from the start; only the
/// [`SectionModel`] below it moves.
#[derive(Component, Debug, Clone, Copy)]
pub struct StationSection {
    pub index: u8,
}

/// What is seen of a [`StationSection`].
#[derive(Component)]
pub struct SectionModel {
    index: u8,
}

/// The section was bought just now. It stays out of sight until the player
/// could see it or comes near, because the shop counter faces away from the
/// station. Then it slides out from below the table and bounces up into place.
#[derive(Component, Default)]
pub struct SlidingOut {
    /// It is on its way, or next in line, wherever the player looks.
    started: bool,
    /// Seconds since it began to move.
    age: f32,
}

const SLIDE_TIME: f32 = 0.45;
/// The section starts to rise a little before it is all the way out.
const RISE_START: f32 = 0.35;
const RISE_TIME: f32 = 0.55;
/// A section is there for a player this close, wherever they look, so they
/// don't bump into something they haven't seen. In metres along the floor.
const NEAR: f32 = 3.0;

/// The slots all exist from the start, whether the table is there or not.
pub fn spawn_station(mut props: Props) {
    for index in 0..MAX_OPEN_SLOTS {
        props.commands.spawn((
            Name::new("Station Slot"),
            StationSlot {
                index,
                packing_box: None,
            },
            station_slot(index),
            place_target(),
        ));
    }
    spawn_supplies(&mut props);

    // A painted outline that shows how far the table can grow.
    const LINE: f32 = 0.08;
    let size = STATION_SIZE + 0.5;
    let line = |width, depth, x, z| block([width, 0.006, depth], [x, 0.003, z], MINT);
    let mut outline = Vec::new();
    for side in [-0.5, 0.5] {
        outline.push(line(size.x + LINE, LINE, 0.0, side * size.y));
        outline.push(line(LINE, size.y - LINE, side * size.x, 0.0));
    }
    props.spawn("Station Outline", &outline, on_floor(STATION));
}

/// Adds and removes sections so there is one for each open slot. Those bought
/// in the shop slide out; those from a loaded save are simply there.
pub fn resize_station(
    station: Res<PackingStation>,
    state: Res<State<GameState>>,
    sections: Query<(Entity, &StationSection)>,
    mut props: Props,
) {
    let open_slots = station.open_slots.min(MAX_OPEN_SLOTS);
    for (entity, section) in &sections {
        if section.index >= open_slots {
            props.commands.entity(entity).despawn();
        }
    }
    for index in 0..open_slots {
        if !sections.iter().any(|(_, section)| section.index == index) {
            let model = spawn_section(&mut props, index);
            if *state.get() == GameState::Shopping {
                props.commands.entity(model).insert((
                    SlidingOut::default(),
                    ArrivingSection { index },
                    Visibility::Hidden,
                ));
            }
        }
    }
}

/// Moves the new sections one after the other, as each comes out from below
/// the one before it. Seeing one of them starts them all.
pub fn slide_out(
    mut commands: Commands,
    time: Res<Time>,
    camera: Query<(&GlobalTransform, &Frustum), With<PlayerCamera>>,
    mut models: Query<(
        Entity,
        &SectionModel,
        &mut SlidingOut,
        &mut Transform,
        &mut Visibility,
    )>,
) {
    let noticed = models.iter().any(|(_, model, sliding, ..)| {
        !sliding.started
            && camera
                .iter()
                .any(|(eye, frustum)| notices(eye, frustum, model.index))
    });
    if noticed {
        for (_, _, mut sliding, ..) in &mut models {
            sliding.started = true;
        }
    }

    let Some((entity, model, mut sliding, mut transform, mut visibility)) = models
        .iter_mut()
        .filter(|(_, _, sliding, ..)| sliding.started)
        .min_by_key(|(_, model, ..)| model.index)
    else {
        return;
    };
    visibility.set_if_neq(Visibility::Inherited);
    sliding.age += time.delta_secs();
    transform.translation = slide_offset(model.index, sliding.age);
    if sliding.age >= RISE_START + RISE_TIME {
        commands
            .entity(entity)
            .remove::<(SlidingOut, ArrivingSection)>();
    }
}

/// Whether any of the section, or of a box on it, can be on screen, or the
/// player is near it.
fn notices(eye: &GlobalTransform, frustum: &Frustum, index: u8) -> bool {
    let place = station_slot(index).translation;
    let height = place.y + BOX_SIZE.y;
    let around = Sphere {
        center: place.with_y(height / 2.0).into(),
        radius: Vec3::new(STATION_SECTION.x, height, STATION_SECTION.y).length() / 2.0,
    };
    frustum.intersects_sphere(&around, false) || eye.translation().xz().distance(place.xz()) <= NEAR
}

/// How far a section is from its place. It is never above it, where a box
/// may stand already.
fn slide_offset(index: u8, age: f32) -> Vec3 {
    // Just enough to pass below the top of the table beside it.
    const BELOW: f32 = TOP + 0.01;
    let from = if index == SLOTS_PER_TIER {
        // The first of the back tier comes from below the lower front tier.
        Vec3::new(0.0, FRONT_TIER - BACK_TIER - BELOW, STATION_SECTION.y)
    } else {
        Vec3::new(-STATION_SECTION.x, -BELOW, 0.0)
    };
    let slid = EaseFunction::CubicOut.sample_clamped(age / SLIDE_TIME);
    let risen = EaseFunction::BounceOut.sample_clamped((age - RISE_START) / RISE_TIME);
    from * Vec3::new(1.0 - slid, 1.0 - risen, 1.0 - slid)
}

/// Returns the entity of the [`SectionModel`].
fn spawn_section(props: &mut Props, index: u8) -> Entity {
    let slot = station_slot(index);
    let height = slot.translation.y;
    let (width, depth) = (STATION_SECTION.x, STATION_SECTION.y);
    let mut parts = vec![
        block([width, TOP, depth], [0.0, height - TOP / 2.0, 0.0], WOOD),
        // A coloured edge along the front.
        block(
            [width, TOP + 0.02, 0.02],
            [0.0, height - TOP / 2.0 - 0.012, depth / 2.0 - 0.006],
            if index < SLOTS_PER_TIER { CORAL } else { MINT },
        ),
        block(
            [width - 0.12, 0.04, depth - 0.1],
            [0.0, 0.2, 0.0],
            DARK_WOOD,
        ),
    ];
    parts.extend(legs(width, depth, height - TOP));
    let section = props
        .commands
        .spawn((
            Name::new("Station Section"),
            StationSection { index },
            RigidBody::Static,
            solid(&parts),
            slot.with_translation(slot.translation.with_y(0.0)),
            Visibility::default(),
        ))
        .id();
    props
        .spawn("Station Section Model", &parts, Transform::IDENTITY)
        .insert((SectionModel { index }, ChildOf(section)))
        .id()
}

fn legs(width: f32, depth: f32, height: f32) -> impl Iterator<Item = Part> {
    const SIDE: f32 = 0.07;
    [(-1.0, -1.0), (-1.0, 1.0), (1.0, -1.0), (1.0, 1.0)]
        .map(|(x, z)| {
            block(
                [SIDE, height, SIDE],
                [
                    x * (width - SIDE) / 2.0,
                    height / 2.0,
                    z * (depth - SIDE) / 2.0,
                ],
                CREAM,
            )
        })
        .into_iter()
}

/// The end of the table that is always there, with the tape and cardboard.
fn spawn_supplies(props: &mut Props) {
    let (width, depth) = (STATION_SUPPLIES_WIDTH, STATION_SIZE.y);
    let height = FRONT_TIER;
    let mut parts = vec![
        block([width, TOP, depth], [0.0, height - TOP / 2.0, 0.0], WOOD),
        block(
            [width, TOP + 0.02, 0.02],
            [0.0, height - TOP / 2.0 - 0.012, depth / 2.0 - 0.006],
            CORAL,
        ),
        block(
            [width - 0.12, 0.04, depth - 0.1],
            [0.0, 0.2, 0.0],
            DARK_WOOD,
        ),
    ];
    parts.extend(legs(width, depth, height - TOP));
    // The flat cardboard, not quite tidily stacked.
    for i in 0..9 {
        let layer = i as f32;
        let shade = if i % 2 == 0 { CARDBOARD } else { WOOD };
        parts.push(
            block(
                [0.76, 0.014, 0.42],
                [
                    0.012 * (layer * 2.4).sin(),
                    height + 0.008 + layer * 0.016,
                    -0.23 + 0.01 * (layer * 1.7).cos(),
                ],
                shade,
            )
            .rotated(Quat::from_rotation_y(0.04 * (layer * 1.9).sin())),
        );
    }
    let at = on_floor(STATION + Vec2::X * (width - STATION_SIZE.x) / 2.0);
    props.spawn_solid("Station Supplies", &parts, at);

    let across = Quat::from_rotation_x(std::f32::consts::FRAC_PI_2);
    let dispenser = [
        soft_block([0.30, 0.05, 0.11], [0.0, 0.025, 0.0], CORAL),
        soft_block([0.05, 0.12, 0.09], [-0.09, 0.08, 0.0], CORAL),
        soft_block([0.04, 0.09, 0.09], [0.13, 0.07, 0.0], CORAL),
        Part::new(PartShape::Cylinder, Vec3::new(0.16, 0.06, 0.16), BUTTER)
            .at(-0.05, 0.14, 0.0)
            .rotated(across),
        Part::new(PartShape::Cylinder, Vec3::new(0.09, 0.07, 0.09), CREAM)
            .at(-0.05, 0.14, 0.0)
            .rotated(across),
        block([0.012, 0.03, 0.07], [0.145, 0.12, 0.0], INK),
    ];
    props.spawn_solid(
        "Tape Dispenser",
        &dispenser,
        at.with_translation(at.translation + Vec3::new(0.1, height, 0.26))
            .with_rotation(Quat::from_rotation_y(0.25)),
    );
}

pub fn spawn_pallet(mut props: Props) {
    let (width, depth) = (PALLET_SIZE.x, PALLET_SIZE.y);
    let mut parts = Vec::new();
    for i in 0..3 {
        let x = (i as f32 - 1.0) * (width - 0.12) / 2.0;
        parts.push(block([0.12, 0.10, depth], [x, 0.05, 0.0], DARK_WOOD));
    }
    const PLANKS: usize = 7;
    let pitch = depth / PLANKS as f32;
    for i in 0..PLANKS {
        let z = (i as f32 - (PLANKS as f32 - 1.0) / 2.0) * pitch;
        parts.push(block(
            [width, PALLET_HEIGHT - 0.10, pitch - 0.02],
            [0.0, PALLET_HEIGHT - 0.025, z],
            WOOD,
        ));
    }
    // Closed below, so no item slides out of reach.
    let below = block([width, 0.10, depth], [0.0, 0.05, 0.0], DARK_WOOD);
    let closed = [parts.clone(), vec![below]].concat();
    props
        .spawn_solid("Finished Pallet", &parts, on_floor(PALLET))
        .insert(solid(&closed));

    // Corner marks painted on the floor around it.
    let mut marks = Vec::new();
    for x in [-1.0, 1.0] {
        for z in [-1.0, 1.0] {
            let corner = Vec2::new(x * (width / 2.0 + 0.2), z * (depth / 2.0 + 0.2));
            marks.push(block(
                [0.5, 0.006, 0.1],
                [corner.x - x * 0.2, 0.003, corner.y],
                CORAL,
            ));
            marks.push(block(
                [0.1, 0.006, 0.4],
                [corner.x, 0.003, corner.y - z * 0.25],
                CORAL,
            ));
        }
    }
    props.spawn("Pallet Marks", &marks, on_floor(PALLET));

    // Two columns of three, all on the pallet itself.
    for index in 0..PALLET_SPOTS {
        let (column, row) = (index % 2, index / 2);
        let x = (column as f32 - 0.5) * (BOX_SIZE.x + 0.06);
        let z = (row as f32 - 1.0) * (BOX_SIZE.z + 0.06);
        props.commands.spawn((
            Name::new("Pallet Spot"),
            PalletSpot {
                index,
                packing_box: None,
            },
            Transform::from_xyz(PALLET.x + x, PALLET_HEIGHT, PALLET.y + z),
            place_target(),
        ));
    }
}
