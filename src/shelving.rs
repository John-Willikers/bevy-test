//! Carrying taped boxes to the shelves and winning the game.
//!
//! Everything here runs in `PostUpdate`, after all areas have responded to
//! this frame's clicks. So a click that lifts or places a box means nothing
//! else to them, and a box that has just lost its last item doesn't also
//! refuse to be lifted.

// Systems ask for everything they need as parameters.
#![allow(clippy::too_many_arguments, clippy::type_complexity)]

mod motion;
mod places;
mod rules;
#[cfg(test)]
mod tests;

use bevy::{camera::visibility::VisibilitySystems, prelude::*};

use crate::core::*;
use motion::Wobble;
use places::LiftBox;
// For loading a saved game.
#[allow(unused_imports)]
pub use places::{BoxPlace, PutBox};

pub struct ShelvingPlugin;

impl Plugin for ShelvingPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            PostUpdate,
            (
                use_hands.run_if(in_state(GameState::Playing)),
                (
                    motion::wobble_boxes,
                    motion::hold_box,
                    motion::show_held_box,
                ),
            )
                .chain()
                .before(TransformSystems::Propagate)
                .before(VisibilitySystems::VisibilityPropagate),
        );
    }
}

/// Left click lifts a box.
fn use_hands(
    mut commands: Commands,
    state: Res<State<GameState>>,
    buttons: Res<ButtonInput<MouseButton>>,
    look_target: Res<LookTarget>,
    carried_box: Res<CarriedBox>,
    boxes: Query<Ref<PackingBox>>,
    station_slots: Query<(&StationSlot, &Transform)>,
    box_spots: Query<&BoxSpot>,
) {
    // The click that leaves a menu or the shop is not meant for a box.
    if state.is_changed() {
        return;
    }
    if carried_box.0.is_none() && buttons.just_pressed(MouseButton::Left) {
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
