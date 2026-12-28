//! Carrying taped boxes to the shelves and winning the game.
//!
//! Everything here runs in `PostUpdate`, after all areas have responded to
//! this frame's clicks. So a click that lifts or places a box means nothing
//! else to them, and a box that has just lost its last item doesn't also
//! refuse to be lifted.

// Systems ask for everything they need as parameters.
#![allow(clippy::too_many_arguments, clippy::type_complexity)]

#[cfg(debug_assertions)]
mod debug_key;
mod ghost;
mod motion;
mod places;
mod rules;
#[cfg(test)]
mod tests;

use bevy::{camera::visibility::VisibilitySystems, prelude::*};

use crate::core::*;
use motion::Wobble;
use places::{LandBox, LiftBox, SendBox};
// For loading a saved game.
#[allow(unused_imports)]
pub use places::{BoxPlace, PutBox};

/// Where a box starts to slide in, relative to a spot on a shelf: just in
/// front of the shelf.
const BEFORE_SHELF: Vec3 = Vec3::new(0.0, 0.0, 0.42);

/// And relative to a spot on the pallet: from above.
const ABOVE_PALLET: Vec3 = Vec3::new(0.0, 0.3, 0.0);

pub struct ShelvingPlugin;

impl Plugin for ShelvingPlugin {
    fn build(&self, app: &mut App) {
        let playing = in_state(GameState::Playing);
        app.add_systems(Startup, ghost::spawn_ghost)
            .add_systems(
                PostUpdate,
                (
                    use_hands.run_if(playing.clone()),
                    motion::move_landing_boxes.run_if(playing),
                    (
                        motion::wobble_boxes,
                        motion::hold_box,
                        motion::show_held_box,
                        ghost::show_ghost,
                    ),
                )
                    .chain()
                    .before(TransformSystems::Propagate)
                    .before(VisibilitySystems::VisibilityPropagate),
            )
            // Whatever comes next, like saving, finds all boxes in place.
            .add_systems(OnExit(GameState::Playing), land_boxes);
        #[cfg(debug_assertions)]
        app.add_plugins(debug_key::plugin);
    }
}

/// Left click lifts a box, right click places it.
fn use_hands(
    mut commands: Commands,
    state: Res<State<GameState>>,
    buttons: Res<ButtonInput<MouseButton>>,
    look_target: Res<LookTarget>,
    carried_box: Res<CarriedBox>,
    boxes: Query<Ref<PackingBox>>,
    station_slots: Query<(&StationSlot, &Transform)>,
    box_spots: Query<&BoxSpot>,
    shelves: Query<&Shelf>,
    mut rejected: MessageWriter<BoxRejected>,
) {
    // The click that leaves a menu or the shop is not meant for a box.
    if state.is_changed() {
        return;
    }
    if let Some(entity) = carried_box.0 {
        if !buttons.just_pressed(MouseButton::Right) {
            return;
        }
        let Ok(packing_box) = boxes.get(entity) else {
            return;
        };
        let (place, welcome, approach) = match *look_target {
            LookTarget::PalletSpot(place) => (place, true, ABOVE_PALLET),
            LookTarget::BoxSpot(place) => {
                let Ok(shelf) = box_spots
                    .get(place)
                    .and_then(|spot| shelves.get(spot.shelf))
                else {
                    return;
                };
                let welcome = rules::belongs_in(&packing_box, shelf.department);
                (place, welcome, BEFORE_SHELF)
            }
            // Boxes can't be put anywhere else, so they never get lost.
            _ => return,
        };
        if welcome {
            commands.queue(SendBox {
                packing_box: entity,
                place,
                approach,
            });
        } else {
            rejected.write(BoxRejected {
                packing_box: entity,
                spot: place,
            });
        }
    } else if buttons.just_pressed(MouseButton::Left) {
        let LookTarget::Box(entity) = *look_target else {
            return;
        };
        let Ok(packing_box) = boxes.get(entity) else {
            return;
        };
        let shelved = box_spots
            .iter()
            .any(|spot| spot.packing_box == Some(entity));
        if rules::can_lift(&packing_box, shelved) {
            commands.queue(LiftBox(entity));
        } else if rules::refuses_to_be_lifted(&packing_box)
            // This click may have taken the last item out.
            && !packing_box.is_changed()
            && let Some((_, place)) = station_slots
                .iter()
                .find(|(slot, _)| slot.packing_box == Some(entity))
        {
            commands.entity(entity).insert(Wobble::new(*place));
        }
    }
}

fn land_boxes(mut commands: Commands, boxes: Query<Entity, With<motion::Landing>>) {
    for entity in &boxes {
        commands.queue(LandBox(entity));
    }
}
