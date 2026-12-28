//! Brings back items that left the room, so the game can always be finished.

use avian3d::prelude::*;
use bevy::prelude::*;

use super::{layout::open_spot, random::Random};
use crate::{
    core::{Carried, Item, OpenFloor, Packed},
    warehouse::ROOM,
};

/// Seconds of game time between two checks.
pub const INTERVAL: f32 = 1.0;
/// Returned items fall from here, above anything that lies on the floor.
const DROP_HEIGHT: f32 = 1.0;

/// Items in the basket or a box aren't in the simulation: whoever holds them
/// decides where they are.
type Loose = (
    With<Item>,
    Without<Carried>,
    Without<Packed>,
    Without<RigidBodyDisabled>,
);

pub fn return_lost_items(
    time: Res<Time>,
    floor: Res<OpenFloor>,
    mut items: Query<
        (
            &Name,
            &mut Position,
            &mut LinearVelocity,
            &mut AngularVelocity,
        ),
        Loose,
    >,
) {
    let mut random = Random::new(time.elapsed().as_nanos() as u64);
    for (name, mut position, mut velocity, mut spin) in &mut items {
        if is_in_room(position.0) {
            continue;
        }
        info!("{name} left the room at {}", position.0);
        let spot = open_spot(&mut random, &floor);
        position.0 = Vec3::new(spot.x, DROP_HEIGHT, spot.y);
        velocity.0 = Vec3::ZERO;
        spin.0 = Vec3::ZERO;
    }
}

/// Also says no to a position that isn't a number.
fn is_in_room(position: Vec3) -> bool {
    position.xz().abs().cmple(ROOM.xz() / 2.0).all() && (0.0..=ROOM.y).contains(&position.y)
}
