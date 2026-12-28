//! The see-through box that shows where the carried box would go.

use bevy::{light::NotShadowCaster, prelude::*};

use super::{motion::wobble_angle, rules};
use crate::{
    core::*,
    models::{Part, PartShape, build_mesh},
    warehouse::BOX_SIZE,
};

/// How much larger the wobble of the ghost is than that of a box.
const WOBBLE_SIZE: f32 = 2.0;

#[derive(Component)]
pub struct Ghost {
    welcome: Handle<StandardMaterial>,
    refused: Handle<StandardMaterial>,
    /// Seconds since the spot it stands in refused the box.
    wobble: Option<f32>,
}

pub fn spawn_ghost(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    // A little smaller than a box, so it doesn't touch the boards.
    let body = Part::new(
        PartShape::RoundedCuboid { radius: 0.02 },
        BOX_SIZE - 0.01,
        Color::WHITE,
    )
    .at(0.0, BOX_SIZE.y / 2.0, 0.0);
    let mut look = |red, green, blue| {
        materials.add(StandardMaterial {
            base_color: Color::srgba(red, green, blue, 0.6),
            emissive: LinearRgba::rgb(red, green, blue) * 0.35,
            alpha_mode: AlphaMode::Blend,
            perceptual_roughness: 0.9,
            ..default()
        })
    };
    let ghost = Ghost {
        // Stands out against all departments' colours.
        welcome: look(1.0, 0.97, 0.75),
        refused: look(1.0, 0.45, 0.40),
        wobble: None,
    };
    commands.spawn((
        Name::new("Box Ghost"),
        Mesh3d(meshes.add(build_mesh(&[body]))),
        MeshMaterial3d(ghost.welcome.clone()),
        ghost,
        Transform::default(),
        Visibility::Hidden,
        NotShadowCaster,
    ));
}

pub fn show_ghost(
    time: Res<Time>,
    look_target: Res<LookTarget>,
    carried_box: Res<CarriedBox>,
    boxes: Query<&PackingBox>,
    box_spots: Query<&BoxSpot>,
    shelves: Query<&Shelf>,
    places: Query<&Transform, Without<Ghost>>,
    mut rejected: MessageReader<BoxRejected>,
    ghost: Single<(
        &mut Ghost,
        &mut Transform,
        &mut Visibility,
        &mut MeshMaterial3d<StandardMaterial>,
    )>,
    mut shown_in: Local<Option<Entity>>,
) {
    let (mut ghost, mut transform, mut visibility, mut material) = ghost.into_inner();
    let packing_box = carried_box.0.and_then(|entity| boxes.get(entity).ok());
    let target = packing_box.and_then(|packing_box| match *look_target {
        LookTarget::PalletSpot(spot) => Some((spot, true)),
        LookTarget::BoxSpot(spot) => {
            let shelf = shelves.get(box_spots.get(spot).ok()?.shelf).ok()?;
            Some((spot, rules::belongs_in(packing_box, shelf.department)))
        }
        _ => None,
    });

    let spot = target.map(|(spot, _)| spot);
    if *shown_in != spot {
        *shown_in = spot;
        ghost.wobble = None;
    }
    if rejected.read().any(|message| Some(message.spot) == spot) {
        ghost.wobble = Some(0.0);
    }
    let Some((spot, welcome)) = target else {
        visibility.set_if_neq(Visibility::Hidden);
        return;
    };
    let Ok(place) = places.get(spot) else {
        return;
    };

    *transform = *place;
    if let Some(seconds) = &mut ghost.wobble {
        *seconds += time.delta_secs();
        match wobble_angle(*seconds) {
            Some(angle) => transform.rotate_local_y(WOBBLE_SIZE * angle),
            None => ghost.wobble = None,
        }
    }
    let wanted = if welcome {
        &ghost.welcome
    } else {
        &ghost.refused
    };
    if material.0 != *wanted {
        material.0 = wanted.clone();
    }
    visibility.set_if_neq(Visibility::Inherited);
}
