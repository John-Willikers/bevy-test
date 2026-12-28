//! Loose items that belong in an open box sparkle softly when the player is
//! near, which makes the last ones of a kind easier to find.

use std::f32::consts::TAU;

use bevy::{light::NotShadowCaster, prelude::*};

use super::{handling::HandleBoxes, rules};
use crate::{audio::star_mesh, core::*};

/// How near the player has to be, in metres.
const RANGE: f32 = 8.0;
/// Seconds between two twinkles on an item, on average.
const INTERVAL: f32 = 0.55;
/// Seconds a twinkle lasts.
const LIFE: f32 = 0.8;

pub fn plugin(app: &mut App) {
    app.init_resource::<TwinkleLook>().add_systems(
        Update,
        (
            move_twinkles,
            add_twinkles.run_if(in_state(GameState::Playing)),
        )
            .chain()
            .after(HandleBoxes),
    );
}

#[derive(Resource)]
struct TwinkleLook {
    mesh: Handle<Mesh>,
    material: Handle<StandardMaterial>,
}

impl FromWorld for TwinkleLook {
    fn from_world(world: &mut World) -> Self {
        Self {
            mesh: world
                .resource_mut::<Assets<Mesh>>()
                .add(star_mesh(4, 0.24, 0.1)),
            material: world
                .resource_mut::<Assets<StandardMaterial>>()
                .add(StandardMaterial {
                    // Brighter than white, so it seems to give light.
                    base_color: Color::linear_rgb(3.6, 3.0, 1.3),
                    unlit: true,
                    ..default()
                }),
        }
    }
}

/// A small star that opens and closes once.
#[derive(Component)]
struct Twinkle {
    age: f32,
    /// Metres across when it is fully open.
    size: f32,
}

/// A simple random number generator; how good the numbers are doesn't matter.
struct Dice(u32);

impl Default for Dice {
    fn default() -> Self {
        Self(0x9e37_79b9)
    }
}

impl Dice {
    /// From 0 to 1.
    fn roll(&mut self) -> f32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 17;
        self.0 ^= self.0 << 5;
        self.0 as f32 / u32::MAX as f32
    }
}

fn add_twinkles(
    mut commands: Commands,
    time: Res<Time>,
    look: Res<TwinkleLook>,
    camera: Single<&GlobalTransform, With<PlayerCamera>>,
    boxes: Query<&PackingBox>,
    items: Query<(&Item, &Transform), (Without<Carried>, Without<Packed>)>,
    mut dice: Local<Dice>,
) {
    let wanted: Vec<ItemKind> = boxes.iter().filter_map(rules::wanted_kind).collect();
    if wanted.is_empty() {
        return;
    }
    let eye = camera.translation();
    let chance = time.delta_secs() / INTERVAL;
    for (item, at) in &items {
        let to_eye = eye - at.translation;
        let distance = to_eye.length();
        if !wanted.contains(&item.kind) || distance > RANGE || dice.roll() >= chance {
            continue;
        }
        // Somewhere on the side that the player sees.
        let (sin, cos) = (dice.roll() * TAU).sin_cos();
        let height = dice.roll();
        let around = (1.0 - height * height).sqrt();
        let mut side = Vec3::new(around * cos, height, around * sin);
        if side.dot(to_eye) < 0.0 {
            side = side.reflect(to_eye / distance);
        }
        let half = item.kind.def().size / 2.0 + 0.01;
        let place = at.translation + at.rotation * (at.rotation.inverse() * side * half);

        commands.spawn((
            Name::new("Twinkle"),
            Twinkle {
                age: 0.0,
                // Not too small to see from afar.
                size: (0.02 * distance).clamp(0.045, 0.11),
            },
            Mesh3d(look.mesh.clone()),
            MeshMaterial3d(look.material.clone()),
            Transform::from_translation(place)
                .looking_at(eye, Vec3::Y)
                .with_scale(Vec3::ZERO),
            NotShadowCaster,
        ));
    }
}

fn move_twinkles(
    mut commands: Commands,
    time: Res<Time>,
    mut twinkles: Query<(Entity, &mut Twinkle, &mut Transform)>,
) {
    for (entity, mut twinkle, mut transform) in &mut twinkles {
        twinkle.age += time.delta_secs();
        if twinkle.age >= LIFE {
            commands.entity(entity).despawn();
            continue;
        }
        let open = (std::f32::consts::PI * twinkle.age / LIFE).sin();
        transform.scale = Vec3::splat(twinkle.size * open);
        transform.translation.y += 0.04 * time.delta_secs();
        transform.rotate_local_z(0.8 * time.delta_secs());
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::packing::test_support::*;

    /// Where stars appear in a second.
    fn twinkles(app: &mut App) -> Vec<Vec3> {
        let mut places = Vec::new();
        for _ in 0..2 * SECOND {
            step(app, 1);
            let mut twinkles = app.world_mut().query::<(&Twinkle, &Transform)>();
            places.extend(
                twinkles
                    .iter(app.world())
                    .filter(|(twinkle, _)| twinkle.age == 0.0)
                    .map(|(_, transform)| transform.translation),
            );
        }
        places
    }

    #[test]
    fn only_near_loose_items_that_a_box_needs_sparkle() {
        let mut app = packing_app();
        let boxes = station_boxes(&mut app);
        let near = Vec3::new(2.0, 0.5, 4.0);
        // The same kind far away, and another one nearby.
        for (kind, at) in [
            (0, near),
            (0, Vec3::new(2.0, 0.5, 12.0)),
            (1, Vec3::new(-2.0, 0.5, 4.0)),
        ] {
            spawn_still_item(&mut app, kind, Transform::from_translation(at));
        }
        fill_basket(&mut app, &[0]);
        look_at_box(&mut app, boxes[0]);
        assert!(twinkles(&mut app).is_empty());

        click(&mut app, MouseButton::Right);
        let places = twinkles(&mut app);
        assert!(places.len() >= 2);
        for place in places {
            assert!(place.distance(near) < 0.2, "{place}");
        }

        // The box is no longer open.
        let mut packing_box = app.world_mut().get_mut::<PackingBox>(boxes[0]).unwrap();
        packing_box.taped = true;
        step(&mut app, 1);
        assert!(twinkles(&mut app).is_empty());
    }
}
