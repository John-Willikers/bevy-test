//! Sparkles, dust, coins, stars and confetti. Every particle is a small mesh
//! that shares its mesh and material with the others of its look, so hundreds
//! draw in a few calls. They aren't physics bodies, and they remove themselves.

use std::{f32::consts::TAU, time::Duration};

use bevy::{
    asset::RenderAssetUsages, camera::visibility::NoFrustumCulling, light::NotShadowCaster,
    mesh::PrimitiveTopology, prelude::*,
};

use super::synth::Noise;
use crate::core::*;

/// More particles than this at a time are left out, to protect the frame rate.
const MAX_PARTICLES: usize = 1_000;

/// How long it rains confetti after winning.
const SHOWER_SECONDS: f32 = 7.0;
const SHOWER_PER_SECOND: f32 = 170.0;

/// Particles come to rest just above the floor, which is at height 0.
const FLOOR: f32 = 0.012;

pub fn plugin(app: &mut App) {
    app.init_resource::<EffectAssets>()
        .init_resource::<ConfettiShower>()
        .insert_resource(Dice(Noise::new(2_024)))
        .add_systems(Startup, keep_shaders_ready)
        .add_systems(OnEnter(GameState::Won), start_shower)
        .add_systems(OnExit(GameState::Won), stop_shower)
        .add_systems(Update, move_particles)
        .add_systems(
            PostUpdate,
            // Boxes may have moved in this frame: use where they are now.
            (burst_on_messages, rain_confetti)
                .chain()
                .after(TransformSystems::Propagate),
        );
}

#[derive(Resource)]
struct Dice(Noise);

impl Dice {
    /// From `min` to `max`.
    fn range(&mut self, min: f32, max: f32) -> f32 {
        min + (self.0.sample() * 0.5 + 0.5) * (max - min)
    }

    fn direction(&mut self) -> Vec3 {
        let height = self.0.sample();
        let around = Vec2::from_angle(self.range(0.0, TAU)) * (1.0 - height * height).sqrt();
        Vec3::new(around.x, height, around.y)
    }

    fn pick<'a, T>(&mut self, options: &'a [T]) -> &'a T {
        let index = self.range(0.0, options.len() as f32) as usize;
        &options[index.min(options.len() - 1)]
    }
}

/// A mesh with the materials it comes in.
struct Look {
    mesh: Handle<Mesh>,
    materials: Vec<Handle<StandardMaterial>>,
}

#[derive(Resource)]
struct EffectAssets {
    sparkle: Look,
    dust: Look,
    coin: Look,
    star: Look,
    confetti: Look,
}

impl FromWorld for EffectAssets {
    fn from_world(world: &mut World) -> Self {
        let mut meshes = world.resource_mut::<Assets<Mesh>>();
        let sparkle = meshes.add(star_mesh(4, 0.28, 0.18));
        let dust = meshes.add(Sphere::new(0.5).mesh().ico(2).expect("few enough faces"));
        let coin = meshes.add(Cylinder::new(0.5, 0.14).mesh().resolution(20));
        let star = meshes.add(star_mesh(5, 0.5, 0.2));
        let confetti = meshes.add(Cuboid::new(1.0, 0.04, 0.65));

        let mut materials = world.resource_mut::<Assets<StandardMaterial>>();
        // Unlit, so they are bright from every side.
        let mut bright = |colors: &[Color]| -> Vec<_> {
            colors
                .iter()
                .map(|&base_color| {
                    materials.add(StandardMaterial {
                        base_color,
                        unlit: true,
                        ..default()
                    })
                })
                .collect()
        };
        let sparkles = bright(&[
            // Brighter than white paper, so they seem to give light.
            Color::linear_rgb(4.0, 3.4, 1.6),
            Color::linear_rgb(3.5, 2.0, 0.35),
            Color::linear_rgb(5.0, 5.0, 5.0),
        ]);
        let stars = bright(&[
            Color::srgb(1.0, 0.84, 0.30),
            Color::srgb(1.0, 0.68, 0.40),
            Color::srgb(1.0, 0.62, 0.78),
        ]);
        let confetti_colors = bright(&Department::ALL.map(|department| {
            // Stronger than the pastels, which look white against the walls.
            let color = Hsla::from(department.color());
            color.with_saturation(0.9).with_lightness(0.62).into()
        }));
        let dusts = vec![materials.add(StandardMaterial {
            base_color: Color::linear_rgba(2.6, 2.4, 2.0, 0.3),
            alpha_mode: AlphaMode::Blend,
            unlit: true,
            ..default()
        })];
        let coins = vec![materials.add(StandardMaterial {
            base_color: Color::srgb(1.0, 0.78, 0.22),
            // Some light of its own instead of metal, which needs
            // surroundings to reflect.
            emissive: LinearRgba::rgb(0.35, 0.22, 0.02),
            perceptual_roughness: 0.35,
            ..default()
        })];

        let look = |mesh, materials| Look { mesh, materials };
        Self {
            sparkle: look(sparkle, sparkles),
            dust: look(dust, dusts),
            coin: look(coin, coins),
            star: look(star, stars),
            confetti: look(confetti, confetti_colors),
        }
    }
}

/// Draws a speck of each look under the floor, all the time. Otherwise the GPU
/// starts preparing a look when it is first needed, which takes so long that
/// the first puff of dust would be over before it could be seen.
fn keep_shaders_ready(mut commands: Commands, assets: Res<EffectAssets>) {
    let looks = [
        &assets.sparkle,
        &assets.dust,
        &assets.coin,
        &assets.star,
        &assets.confetti,
    ];
    for look in looks {
        commands.spawn((
            Name::new("Effect shader warm-up"),
            Mesh3d(look.mesh.clone()),
            MeshMaterial3d(look.materials[0].clone()),
            Transform::from_xyz(0.0, -5.0, 0.0).with_scale(Vec3::splat(0.001)),
            NoFrustumCulling,
            NotShadowCaster,
        ));
    }
}

/// A star of one metre across that is thickest in the middle. `inner` is the
/// distance of the inner corners relative to the points.
pub fn star_mesh(points: usize, inner: f32, depth: f32) -> Mesh {
    let corner = |index: usize| {
        let radius = if index.is_multiple_of(2) {
            0.5
        } else {
            0.5 * inner
        };
        let angle = TAU * (index as f32 / (2 * points) as f32 + 0.25);
        [radius * angle.cos(), radius * angle.sin(), 0.0]
    };
    let mut positions = Vec::with_capacity(12 * points);
    for index in 0..2 * points {
        let (a, b) = (corner(index), corner(index + 1));
        positions.extend([[0.0, 0.0, depth / 2.0], a, b]);
        positions.extend([[0.0, 0.0, -depth / 2.0], b, a]);
    }
    let uvs = vec![[0.0_f32; 2]; positions.len()];
    Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::default(),
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, positions)
    .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, uvs)
    .with_computed_flat_normals()
}

/// Moves by itself, and despawns at the end of its life.
#[derive(Component, Debug, Clone, Copy)]
struct Particle {
    velocity: Vec3,
    /// Downwards, in m/s².
    gravity: f32,
    /// The part of the speed that the air takes away per second.
    drag: f32,
    /// Axis times radians per second.
    spin: Vec3,
    /// Metres across at full size.
    size: f32,
    age: f32,
    life: f32,
}

impl Particle {
    /// Pops up quickly, and shrinks away in the last third of its life.
    fn scale(&self) -> f32 {
        let grow = (self.age / 0.1).min(1.0);
        let shrink = ((self.life - self.age) / (self.life / 3.0)).clamp(0.0, 1.0);
        self.size * grow * shrink
    }
}

fn move_particles(
    mut commands: Commands,
    // Real time, so effects also finish while the game itself is paused.
    time: Res<Time<Real>>,
    mut particles: Query<(Entity, &mut Particle, &mut Transform)>,
) {
    // After a hiccup, go on smoothly instead of jumping ahead.
    let delta = time.delta().min(Duration::from_millis(50)).as_secs_f32();
    for (entity, mut particle, mut transform) in &mut particles {
        particle.age += delta;
        if particle.age >= particle.life {
            commands.entity(entity).despawn();
            continue;
        }
        let velocity = particle.velocity;
        let change = -velocity * particle.drag - Vec3::Y * particle.gravity;
        particle.velocity += change * delta;
        transform.translation += particle.velocity * delta;
        transform.scale = Vec3::splat(particle.scale());
        if transform.translation.y < FLOOR && particle.gravity > 0.0 {
            transform.translation.y = FLOOR;
            particle.velocity = Vec3::ZERO;
            particle.spin = Vec3::ZERO;
            // Lie flat.
            let (yaw, _, _) = transform.rotation.to_euler(EulerRot::YXZ);
            transform.rotation = Quat::from_rotation_y(yaw);
        } else {
            transform.rotate(Quat::from_scaled_axis(particle.spin * delta));
        }
    }
}

/// Spawns particles until the limit is reached.
struct Spawner<'a, 'w, 's> {
    commands: Commands<'w, 's>,
    assets: &'a EffectAssets,
    dice: &'a mut Dice,
    room_for: usize,
}

impl Spawner<'_, '_, '_> {
    fn spawn(&mut self, look: &Look, position: Vec3, particle: Particle) {
        if self.room_for == 0 {
            return;
        }
        self.room_for -= 1;
        let rotation = Quat::from_scaled_axis(self.dice.direction() * self.dice.range(0.0, 3.0));
        let transform = Transform::from_translation(position)
            .with_rotation(rotation)
            .with_scale(Vec3::ZERO);
        self.commands.spawn((
            particle,
            Mesh3d(look.mesh.clone()),
            MeshMaterial3d(self.dice.pick(&look.materials).clone()),
            transform,
            // Transforms were already propagated in this frame. Without this,
            // the particle would show up in the middle of the room at first.
            GlobalTransform::from(transform),
            NotShadowCaster,
        ));
    }

    /// Twinkles that float up around a freshly taped box.
    fn sparkles(&mut self, center: Vec3) {
        for _ in 0..26 {
            let direction = self.dice.direction();
            let particle = Particle {
                velocity: direction * self.dice.range(0.3, 0.9) + Vec3::Y * 0.5,
                gravity: 0.0,
                drag: 2.0,
                spin: Vec3::Y * self.dice.range(-5.0, 5.0),
                size: self.dice.range(0.05, 0.13),
                age: 0.0,
                life: self.dice.range(0.5, 1.2),
            };
            self.spawn(&self.assets.sparkle, center + direction * 0.25, particle);
        }
    }

    /// Little clouds that roll away from under a box that is set down.
    fn dust(&mut self, center: Vec3) {
        for _ in 0..28 {
            let around = Vec2::from_angle(self.dice.range(0.0, TAU));
            let outward = Vec3::new(around.x, 0.0, around.y);
            let particle = Particle {
                velocity: outward * self.dice.range(0.3, 1.0) + Vec3::Y * self.dice.range(0.0, 0.3),
                gravity: 0.0,
                drag: 3.5,
                spin: Vec3::ZERO,
                size: self.dice.range(0.07, 0.17),
                age: 0.0,
                life: self.dice.range(0.4, 0.8),
            };
            let position = center + outward * 0.22 - Vec3::Y * 0.12;
            self.spawn(&self.assets.dust, position, particle);
        }
    }

    /// `forward` points to the player, so the coins don't fly into the shelf.
    fn coins(&mut self, center: Vec3, forward: Vec3) {
        for _ in 0..7 {
            let sideways = forward.cross(Vec3::Y) * self.dice.range(-0.7, 0.7);
            let particle = Particle {
                velocity: forward * self.dice.range(0.5, 1.1)
                    + sideways
                    + Vec3::Y * self.dice.range(1.6, 2.6),
                gravity: 6.0,
                drag: 0.2,
                spin: self.dice.direction() * self.dice.range(6.0, 12.0),
                size: self.dice.range(0.07, 0.09),
                age: 0.0,
                life: self.dice.range(0.8, 1.2),
            };
            self.spawn(&self.assets.coin, center + forward * 0.2, particle);
        }
    }

    fn stars(&mut self, center: Vec3) {
        for _ in 0..40 {
            let direction = self.dice.direction();
            let particle = Particle {
                velocity: direction * self.dice.range(1.0, 2.6) + Vec3::Y * 1.2,
                gravity: 2.5,
                drag: 1.2,
                spin: self.dice.direction() * self.dice.range(2.0, 7.0),
                size: self.dice.range(0.05, 0.13),
                age: 0.0,
                life: self.dice.range(0.9, 1.8),
            };
            self.spawn(&self.assets.star, center + direction * 0.1, particle);
        }
    }

    fn confetti_piece(&mut self, position: Vec3, velocity: Vec3) {
        let particle = Particle {
            velocity,
            // Paper: it soon falls at a steady, slow speed.
            gravity: 2.2,
            drag: 2.2,
            spin: self.dice.direction() * self.dice.range(3.0, 10.0),
            size: self.dice.range(0.05, 0.085),
            age: 0.0,
            life: self.dice.range(3.5, 5.5),
        };
        self.spawn(&self.assets.confetti, position, particle);
    }

    fn confetti_burst(&mut self, center: Vec3, count: usize) {
        for _ in 0..count {
            let velocity = self.dice.direction() * self.dice.range(0.5, 4.0)
                + Vec3::Y * self.dice.range(1.0, 4.0);
            self.confetti_piece(center, velocity);
        }
    }
}

/// Everything that makes an effect.
#[derive(bevy::ecs::system::SystemParam)]
struct EffectMessages<'w, 's> {
    taped: MessageReader<'w, 's, BoxTaped>,
    shelved: MessageReader<'w, 's, BoxShelved>,
    upgraded: MessageReader<'w, 's, UpgradeBought>,
    completed: MessageReader<'w, 's, DepartmentCompleted>,
}

#[allow(clippy::too_many_arguments)]
fn burst_on_messages(
    commands: Commands,
    mut messages: EffectMessages,
    assets: Res<EffectAssets>,
    mut dice: ResMut<Dice>,
    transforms: Query<&GlobalTransform>,
    camera: Query<&GlobalTransform, With<PlayerCamera>>,
    counters: Query<&GlobalTransform, With<ShopCounter>>,
    shelves: Query<(&Shelf, &GlobalTransform)>,
    particles: Query<(), With<Particle>>,
) {
    let mut spawner = Spawner {
        commands,
        assets: &assets,
        dice: &mut dice,
        room_for: MAX_PARTICLES.saturating_sub(particles.iter().len()),
    };
    let camera = camera.iter().next().copied().unwrap_or_default();
    let eye = camera.translation();
    // Where the player surely sees it, for when the real place is unknown.
    let in_view = eye + camera.forward() * 2.5;
    let place_of = |entity| {
        transforms
            .get(entity)
            .map_or(in_view, GlobalTransform::translation)
    };

    for message in messages.taped.read() {
        spawner.sparkles(place_of(message.packing_box));
    }
    for message in messages.shelved.read() {
        let place = place_of(message.packing_box);
        spawner.dust(place);
        spawner.coins(place, towards(place, eye));
    }
    for _ in messages.upgraded.read() {
        let place = counters
            .iter()
            .next()
            .map_or(in_view, |counter| counter.translation().with_y(eye.y));
        spawner.stars(place);
    }
    for message in messages.completed.read() {
        let mut places: Vec<Vec3> = shelves
            .iter()
            .filter(|(shelf, _)| shelf.department == message.department)
            .map(|(_, transform)| {
                // In front of the shelf, at eye height.
                let place = transform.translation().with_y(eye.y);
                place + towards(place, eye) * 0.7
            })
            .collect();
        if places.is_empty() {
            places.push(in_view);
        }
        let count = 180 / places.len();
        for place in places {
            spawner.confetti_burst(place, count);
        }
    }
}

/// The level direction from one place to another.
fn towards(from: Vec3, to: Vec3) -> Vec3 {
    (to - from).with_y(0.0).normalize_or(Vec3::Z)
}

/// Rains confetti on the whole room while there are `seconds` left.
#[derive(Resource, Default)]
struct ConfettiShower {
    seconds: f32,
    /// Starts with a burst in front of the player, because the rain takes a
    /// moment to come into view.
    bang: bool,
    /// Pieces that are due, including a fraction.
    due: f32,
}

fn start_shower(mut shower: ResMut<ConfettiShower>) {
    *shower = ConfettiShower {
        seconds: SHOWER_SECONDS,
        bang: true,
        due: 150.0,
    };
}

fn stop_shower(mut shower: ResMut<ConfettiShower>) {
    *shower = default();
}

/// Anything that shows how far the room reaches.
type Furniture = Or<(
    With<Shelf>,
    With<StationSlot>,
    With<PalletSpot>,
    With<ShopCounter>,
)>;

#[allow(clippy::too_many_arguments)]
fn rain_confetti(
    commands: Commands,
    time: Res<Time<Real>>,
    mut shower: ResMut<ConfettiShower>,
    assets: Res<EffectAssets>,
    mut dice: ResMut<Dice>,
    camera: Query<&GlobalTransform, With<PlayerCamera>>,
    furniture: Query<&GlobalTransform, Furniture>,
    particles: Query<(), With<Particle>>,
) {
    if shower.seconds <= 0.0 {
        return;
    }
    let delta = time.delta_secs().min(0.05);
    shower.seconds -= delta;
    shower.due += SHOWER_PER_SECOND * delta;

    let camera = camera.iter().next().copied().unwrap_or_default();
    let eye = camera.translation();
    let (mut min, mut max) = (eye - 3.0, eye + 3.0);
    for transform in &furniture {
        min = min.min(transform.translation());
        max = max.max(transform.translation());
    }

    let mut spawner = Spawner {
        commands,
        assets: &assets,
        dice: &mut dice,
        room_for: MAX_PARTICLES.saturating_sub(particles.iter().len()),
    };
    if std::mem::take(&mut shower.bang) {
        let ahead = camera.forward().with_y(0.0).normalize_or(Vec3::NEG_Z);
        spawner.confetti_burst(eye + ahead * 2.5 - Vec3::Y * 0.4, 150);
    }
    while shower.due >= 1.0 {
        shower.due -= 1.0;
        let height = eye.y + spawner.dice.range(0.8, 2.0);
        // Half of it near the player, where it is seen best.
        let (min, max) = if spawner.dice.range(0.0, 1.0) < 0.5 {
            let center = eye + camera.forward() * 2.0;
            (center - 2.5, center + 2.5)
        } else {
            (min, max)
        };
        let position = Vec3::new(
            spawner.dice.range(min.x, max.x),
            height,
            spawner.dice.range(min.z, max.z),
        );
        // A piece right before the eyes would cover half the screen.
        if position.xz().distance(eye.xz()) < 0.8 {
            continue;
        }
        let drift = spawner.dice.direction() * 0.6;
        spawner.confetti_piece(position, drift);
    }
}

#[cfg(test)]
mod tests {
    use bevy::{asset::AssetPlugin, state::app::StatesPlugin, time::TimeUpdateStrategy};

    use super::*;

    const EYE: Vec3 = Vec3::new(0.0, 1.6, 0.0);
    const KIND: ItemKind = ItemKind(0);

    fn test_app() -> App {
        let mut app = App::new();
        app.add_plugins((
            MinimalPlugins,
            AssetPlugin::default(),
            StatesPlugin,
            TransformPlugin,
            CorePlugin,
        ))
        .init_asset::<Mesh>()
        .init_asset::<StandardMaterial>()
        .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(
            20,
        )))
        .add_plugins(plugin);
        app.world_mut()
            .spawn((PlayerCamera, Transform::from_translation(EYE)));
        app.update();
        app
    }

    fn positions(app: &mut App) -> Vec<Vec3> {
        app.world_mut()
            .query_filtered::<&Transform, With<Particle>>()
            .iter(app.world())
            .map(|transform| transform.translation)
            .collect()
    }

    fn center(positions: &[Vec3]) -> Vec3 {
        positions.iter().sum::<Vec3>() / positions.len() as f32
    }

    fn wait(app: &mut App, seconds: f32) {
        for _ in 0..(seconds / 0.02) as usize {
            app.update();
        }
    }

    #[test]
    fn box_effects_start_at_the_box_and_clean_up() {
        // The box moves in the same frame as the message.
        let place = Vec3::new(4.0, 1.0, -3.0);
        for shelved in [false, true] {
            let mut app = test_app();
            let packing_box = app.world_mut().spawn(Transform::default()).id();
            app.update();
            *app.world_mut().get_mut::<Transform>(packing_box).unwrap() =
                Transform::from_translation(place);
            if shelved {
                app.world_mut().write_message(BoxShelved {
                    packing_box,
                    kind: KIND,
                });
            } else {
                app.world_mut().write_message(BoxTaped {
                    packing_box,
                    kind: KIND,
                });
            }
            app.update();

            let particles = positions(&mut app);
            assert!(particles.len() > 10);
            // Nothing shows at a wrong place in the first frame.
            let mut query = app
                .world_mut()
                .query_filtered::<(&Transform, &GlobalTransform), With<Particle>>();
            for (transform, global) in query.iter(app.world()) {
                assert_eq!(global.translation(), transform.translation);
                assert_eq!(global.affine().matrix3, bevy::math::Mat3A::ZERO);
            }
            for particle in particles {
                assert!(particle.distance(place) < 0.5, "{particle}");
            }
            wait(&mut app, 2.0);
            assert!(positions(&mut app).is_empty());
        }
    }

    #[test]
    fn an_upgrade_bursts_at_the_counter() {
        let mut app = test_app();
        app.world_mut()
            .spawn((ShopCounter, Transform::from_xyz(-5.0, 0.0, 2.0)));
        app.world_mut().write_message(UpgradeBought {
            kind: UpgradeKind::Shoes,
        });
        app.update();
        let stars = positions(&mut app);
        assert_eq!(stars.len(), 40);
        assert!(center(&stars).distance(Vec3::new(-5.0, EYE.y, 2.0)) < 0.2);
        wait(&mut app, 2.0);
        assert!(positions(&mut app).is_empty());
    }

    #[test]
    fn a_department_bursts_at_its_own_shelves() {
        let mut app = test_app();
        for (department, x) in [(Department::Toys, 6.0), (Department::Bakery, -6.0)] {
            let shelf = Shelf {
                department,
                index: 0,
            };
            app.world_mut()
                .spawn((shelf, Transform::from_xyz(x, 0.0, 0.0)));
        }
        app.world_mut().write_message(DepartmentCompleted {
            department: Department::Toys,
        });
        app.update();
        let confetti = positions(&mut app);
        assert_eq!(confetti.len(), 180);
        assert!(confetti.iter().all(|position| position.x > 4.0));
        wait(&mut app, 6.0);
        assert!(positions(&mut app).is_empty());
    }

    #[test]
    fn winning_rains_confetti_across_the_room_and_stops() {
        let mut app = test_app();
        for x in [-9.0, 9.0] {
            app.world_mut()
                .spawn((ShopCounter, Transform::from_xyz(x, 0.0, x)));
        }
        app.world_mut()
            .resource_mut::<NextState<GameState>>()
            .set(GameState::Won);
        let mut most = 0;
        let mut reach = (0.0_f32, 0.0_f32);
        for _ in 0..350 {
            app.update();
            let confetti = positions(&mut app);
            most = most.max(confetti.len());
            for position in confetti {
                assert!(position.y >= FLOOR);
                reach = (reach.0.min(position.x), reach.1.max(position.x));
            }
        }
        assert!((400..=MAX_PARTICLES).contains(&most), "{most}");
        assert!(reach.0 < -7.0 && reach.1 > 7.0, "{reach:?}");
        wait(&mut app, 7.0);
        assert!(positions(&mut app).is_empty());
    }

    #[test]
    fn the_number_of_particles_is_limited() {
        let mut app = test_app();
        for _ in 0..50 {
            app.world_mut().write_message(DepartmentCompleted {
                department: Department::Toys,
            });
        }
        app.update();
        assert_eq!(positions(&mut app).len(), MAX_PARTICLES);
    }
}
