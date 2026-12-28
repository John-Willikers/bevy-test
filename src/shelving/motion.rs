//! How boxes move: into the player's arms, along with the view, into a place,
//! and wobbling.

use bevy::prelude::*;

use super::places::LandBox;
use crate::core::*;

/// Where the player holds the box at its full size, relative to the eyes:
/// below the middle of the view, with the front turned up a little.
const HOLD: Vec3 = Vec3::new(0.0, -0.55, -0.95);
const HOLD_TILT: f32 = 0.12;
/// The held box is drawn this much smaller and closer to the eyes, which looks
/// exactly the same. All of it is then within the 0.3 m that the player keeps
/// from walls and shelves, so it never disappears into them.
const HELD_SCALE: f32 = 0.2;
/// Seconds a box takes to reach the player's arms.
const LIFT_TIME: f32 = 0.35;

/// Seconds a box takes from the arms to just in front of its place, and from
/// there into the place, with a small bounce at the end.
const REACH_TIME: f32 = 0.25;
const SLIDE_TIME: f32 = 0.4;

/// Seconds a wobble lasts, how far it turns in radians, and its speed.
const WOBBLE_TIME: f32 = 0.4;
const WOBBLE_ANGLE: f32 = 0.045;
const WOBBLE_SPEED: f32 = 38.0;

/// How a box is seen from the eyes.
#[derive(Debug, Clone, Copy)]
pub struct View {
    pub eye: Transform,
    /// Relative to the eyes, at full size.
    pub pose: Transform,
    /// How much the box is shrunk towards the eyes, which can't be seen.
    pub scale: f32,
}

impl View {
    /// The pose at full size of something in the world.
    fn pose_of(eye: &Transform, place: &Transform) -> Transform {
        let to_eye = eye.rotation.inverse();
        Transform::from_translation(to_eye * (place.translation - eye.translation))
            .with_rotation(to_eye * place.rotation)
    }

    fn held(eye: Transform) -> Self {
        Self {
            eye,
            pose: Transform::from_translation(HOLD).with_rotation(Quat::from_rotation_x(HOLD_TILT)),
            scale: HELD_SCALE,
        }
    }

    /// Part of the way from this view to another pose and scale.
    fn towards(&self, pose: &Transform, scale: f32, t: f32) -> Self {
        Self {
            eye: self.eye,
            pose: Transform::from_translation(self.pose.translation.lerp(pose.translation, t))
                .with_rotation(self.pose.rotation.slerp(pose.rotation, t)),
            scale: self.scale.lerp(scale, t),
        }
    }

    pub fn in_world(&self) -> Transform {
        self.eye
            * Transform::from_translation(self.pose.translation * self.scale)
                .with_rotation(self.pose.rotation)
                .with_scale(Vec3::splat(self.scale))
    }
}

/// The box is in the player's arms, or on its way there.
#[derive(Component, Debug, Default, Clone, Copy)]
pub struct InArms {
    /// Where it was lifted from, and for how many seconds it has been moving.
    /// `None` once it is held.
    lift: Option<(Transform, f32)>,
    /// What the player sees of it.
    pub view: Option<View>,
}

impl InArms {
    pub fn from(start: Transform) -> Self {
        Self {
            lift: Some((start, 0.0)),
            view: None,
        }
    }
}

/// Moves the box in the arms along with the camera.
pub fn hold_box(
    time: Res<Time>,
    camera: Single<Entity, With<PlayerCamera>>,
    mut transforms: ParamSet<(TransformHelper, Query<(&mut InArms, &mut Transform)>)>,
) {
    // The camera has moved since its global transform was last updated.
    let Ok(eye) = transforms.p0().compute_global_transform(*camera) else {
        return;
    };
    let held = View::held(eye.compute_transform());
    for (mut in_arms, mut transform) in &mut transforms.p1() {
        let mut view = held;
        if let Some((start, seconds)) = &mut in_arms.lift {
            *seconds += time.delta_secs();
            let t = EaseFunction::SineInOut.sample_clamped(*seconds / LIFT_TIME);
            view = held.towards(&View::pose_of(&held.eye, start), 1.0, 1.0 - t);
            if *seconds >= LIFT_TIME {
                in_arms.lift = None;
            }
        }
        in_arms.view = Some(view);
        *transform = view.in_world();
    }
}

/// The box is on its way from the player's arms into a place, which is taken
/// already. It isn't solid until it has landed.
#[derive(Component, Debug, Clone, Copy)]
pub struct Landing {
    /// What the player saw of the box when letting go of it.
    pub from: Option<View>,
    pub place: Transform,
    /// Where it starts to slide, relative to the place.
    pub approach: Vec3,
    pub seconds: f32,
}

impl Landing {
    /// `None` once it has landed.
    fn current(&self) -> Option<Transform> {
        let reach_time = if self.from.is_some() { REACH_TIME } else { 0.0 };
        let before = |approach: Vec3| {
            Transform::from_translation(self.place.transform_point(approach))
                .with_rotation(self.place.rotation)
        };
        if let Some(from) = &self.from
            && self.seconds < reach_time
        {
            let goal = View::pose_of(&from.eye, &before(self.approach));
            let t = EaseFunction::SineInOut.sample_clamped(self.seconds / reach_time);
            return Some(from.towards(&goal, 1.0, t).in_world());
        }
        let t = (self.seconds - reach_time) / SLIDE_TIME;
        let left = 1.0 - EaseFunction::BounceOut.sample_clamped(t);
        (t < 1.0).then(|| before(self.approach * left))
    }
}

/// Only runs while playing, so a box waits in the air during a pause.
pub fn move_landing_boxes(
    mut commands: Commands,
    time: Res<Time>,
    mut boxes: Query<(Entity, &mut Landing, &mut Transform)>,
) {
    for (entity, mut landing, mut transform) in &mut boxes {
        landing.seconds += time.delta_secs();
        match landing.current() {
            Some(current) => *transform = current,
            None => commands.queue(LandBox(entity)),
        }
    }
}

/// Like the basket, the box is out of sight in the menu.
pub fn show_held_box(
    state: Res<State<GameState>>,
    mut boxes: Query<&mut Visibility, With<InArms>>,
) {
    let wanted = match state.get() {
        GameState::Menu => Visibility::Hidden,
        _ => Visibility::Inherited,
    };
    for mut visibility in &mut boxes {
        visibility.set_if_neq(wanted);
    }
}

/// How far something that shakes its head is turned, and `None` at the end.
pub fn wobble_angle(seconds: f32) -> Option<f32> {
    let left = 1.0 - seconds / WOBBLE_TIME;
    (left > 0.0).then(|| WOBBLE_ANGLE * left * (WOBBLE_SPEED * seconds).sin())
}

/// The small wobble of a box that can't be lifted.
#[derive(Component, Debug, Clone, Copy)]
pub struct Wobble {
    place: Transform,
    seconds: f32,
}

impl Wobble {
    pub fn new(place: Transform) -> Self {
        Self {
            place,
            seconds: 0.0,
        }
    }
}

pub fn wobble_boxes(
    mut commands: Commands,
    time: Res<Time>,
    mut boxes: Query<(Entity, &mut Wobble, &mut Transform)>,
) {
    for (entity, mut wobble, mut transform) in &mut boxes {
        wobble.seconds += time.delta_secs();
        let angle = wobble_angle(wobble.seconds);
        *transform = wobble.place;
        transform.rotate_local_y(angle.unwrap_or(0.0));
        if angle.is_none() {
            commands.entity(entity).remove::<Wobble>();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::warehouse::BOX_SIZE;

    /// The corners of a box, with some extra height for its lid.
    fn corners() -> impl Iterator<Item = Vec3> {
        (0..8).map(|corner| {
            let side = |bit: u32| if corner >> bit & 1 == 1 { 0.5 } else { -0.5 };
            Vec3::new(side(0), side(1) + 0.5, side(2)) * (BOX_SIZE + Vec3::Y * 0.02)
        })
    }

    #[test]
    fn the_held_box_stays_out_of_walls_and_in_front_of_the_near_plane() {
        let view = View::held(Transform::IDENTITY);
        for corner in corners() {
            let at = view.in_world().transform_point(corner);
            // With some room for the head bob.
            assert!(at.length() < 0.285, "{at} can be in a wall");
            assert!(at.z < -0.11, "{at} is cut off");
        }
    }

    #[test]
    fn the_player_sees_over_the_held_box() {
        let view = View::held(Transform::IDENTITY);
        for corner in corners() {
            let at = view.in_world().transform_point(corner);
            // 1 is the lower edge of the view.
            let below_middle = at.y / at.z / (65f32.to_radians() / 2.0).tan();
            assert!(below_middle > 0.4, "{at} is in the way");
        }
    }

    #[test]
    fn shrinking_a_box_towards_the_eyes_looks_the_same() {
        let eye = Transform::from_xyz(3.0, 1.6, -2.0).with_rotation(Quat::from_rotation_y(0.7));
        let full = View {
            scale: 1.0,
            ..View::held(eye)
        };
        let small = View::held(eye);
        for corner in corners() {
            let [a, b] = [full, small].map(|view| {
                (view.in_world().transform_point(corner) - eye.translation).normalize()
            });
            assert!(a.distance(b) < 1e-4);
        }
        let place = Transform::from_xyz(1.0, 0.75, 0.0);
        let there = View {
            eye,
            pose: View::pose_of(&eye, &place),
            scale: 1.0,
        };
        assert!(there.in_world().translation.distance(place.translation) < 1e-5);
    }

    #[test]
    fn a_landing_box_moves_smoothly_and_ends_in_its_place() {
        let eye = Transform::from_xyz(0.0, 1.6, 2.0);
        let view = View::held(eye);
        let mut landing = Landing {
            from: Some(view),
            place: Transform::from_xyz(0.5, 1.3, 0.2),
            approach: Vec3::Z * 0.4,
            seconds: 0.0,
        };
        let start = landing.current().unwrap();
        assert!(start.translation.distance(view.in_world().translation) < 1e-5);
        assert!((start.scale.x - HELD_SCALE).abs() < 1e-5);

        let mut last = start;
        while let Some(current) = landing.current() {
            assert!(current.translation.distance(last.translation) < 0.15);
            // Never through the back of the shelf.
            assert!(current.translation.z >= landing.place.translation.z - 1e-5);
            last = current;
            landing.seconds += 0.01;
        }
        assert!(last.translation.distance(landing.place.translation) < 0.02);
        assert!((last.scale.x - 1.0).abs() < 1e-5);
    }
}
