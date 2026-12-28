//! How packed items stand in their box and hop into it, and how a box shakes
//! off what it doesn't accept.

use bevy::prelude::*;

use crate::{
    core::*,
    warehouse::{COMPARTMENT_SIZE, compartment_position},
};

pub const HOP_TIME: f32 = 0.35;
/// How high a hop curves above a straight line, in metres.
const HOP_HEIGHT: f32 = 0.22;

const WOBBLE_TIME: f32 = 0.45;
/// How far a box turns to each side, in radians.
const WOBBLE_ANGLE: f32 = 0.05;
const WOBBLES: f32 = 3.0;

pub fn plugin(app: &mut App) {
    app.add_systems(
        PostUpdate,
        (hop, wobble).before(TransformSystems::Propagate),
    );
}

/// Where an item stands in its box, relative to that. Items that are too
/// large for their compartment are scaled down.
pub fn packed_place(kind: ItemKind, index: usize) -> Transform {
    /// Leaves some air around the item and below the lid.
    const FILL: Vec3 = Vec3::new(0.94, 0.9, 0.94);

    let size = kind.def().size;
    let scale = (COMPARTMENT_SIZE * FILL / size).min_element().min(1.0);
    let middle = compartment_position(index);
    let bottom = middle.y - COMPARTMENT_SIZE.y / 2.0;
    Transform::from_translation(middle.with_y(bottom + size.y * scale / 2.0))
        .with_scale(Vec3::splat(scale))
}

/// The item is on its way to its place in the box.
#[derive(Component)]
pub struct Hop {
    /// Both relative to the box.
    from: Transform,
    to: Transform,
    /// From 0 to 1.
    progress: f32,
}

impl Hop {
    pub fn new(from: Transform, to: Transform) -> Self {
        Self {
            from,
            to,
            progress: 0.0,
        }
    }
}

fn hop(
    mut commands: Commands,
    time: Res<Time>,
    mut items: Query<(Entity, &mut Hop, &mut Transform)>,
) {
    for (entity, mut hop, mut transform) in &mut items {
        hop.progress += time.delta_secs() / HOP_TIME;
        if hop.progress >= 1.0 {
            *transform = hop.to;
            commands.entity(entity).remove::<Hop>();
            continue;
        }
        let t = EaseFunction::SineInOut.sample_clamped(hop.progress);
        let (from, to) = (&hop.from, &hop.to);
        *transform = Transform {
            translation: from.translation.lerp(to.translation, t)
                + Vec3::Y * HOP_HEIGHT * 4.0 * t * (1.0 - t),
            rotation: from.rotation.slerp(to.rotation, t),
            // By ratio: an item in the basket is many times smaller.
            scale: Vec3::splat(from.scale.x.powf(1.0 - t) * to.scale.x.powf(t)),
        };
    }
}

/// A box shakes its head. Start it with [`Wobble::start`]; whoever moves the
/// box meanwhile has to remove it.
#[derive(Component)]
pub struct Wobble {
    /// The box's rotation without the wobble.
    rest: Quat,
    seconds: f32,
}

impl Wobble {
    /// Makes the box wobble, from the beginning if it does already.
    pub fn start(packing_box: &mut EntityCommands) {
        packing_box.queue(|mut packing_box: EntityWorldMut| {
            if let Some(mut wobble) = packing_box.get_mut::<Self>() {
                wobble.seconds = 0.0;
            } else if let Some(at) = packing_box.get::<Transform>() {
                let rest = at.rotation;
                packing_box.insert(Self { rest, seconds: 0.0 });
            }
        });
    }
}

fn wobble(
    mut commands: Commands,
    time: Res<Time>,
    mut boxes: Query<(Entity, &mut Wobble, &mut Transform)>,
) {
    for (entity, mut wobble, mut transform) in &mut boxes {
        wobble.seconds += time.delta_secs();
        let progress = wobble.seconds / WOBBLE_TIME;
        if progress >= 1.0 {
            transform.rotation = wobble.rest;
            commands.entity(entity).remove::<Wobble>();
            continue;
        }
        let swing = (progress * WOBBLES * std::f32::consts::TAU).sin() * (1.0 - progress);
        transform.rotation = wobble.rest * Quat::from_rotation_y(WOBBLE_ANGLE * swing);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_kind_fits_in_its_compartment() {
        for kind in ItemKind::all() {
            for index in 0..BOX_CAPACITY {
                let place = packed_place(kind, index);
                let half = kind.def().size * place.scale / 2.0;
                let offset = (place.translation - compartment_position(index)).abs();
                let room = COMPARTMENT_SIZE / 2.0 - offset - half;
                assert!(room.min_element() > -1e-5, "{}: {room}", kind.name());
                assert!(place.scale.x <= 1.0);
            }
        }
    }
}
