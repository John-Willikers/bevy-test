//! First-person movement and looking around.

use avian3d::prelude::*;
use bevy::{
    input::mouse::AccumulatedMouseMotion,
    prelude::*,
    window::{CursorGrabMode, CursorOptions, PrimaryWindow},
};

use crate::core::{GameState, PlayerCamera, WalkSpeed};

/// Where the player stands at the start, looking towards -Z: in front of the
/// middle of the room.
const START: Vec3 = Vec3::new(0.0, 0.0, 5.0);
const EYE_HEIGHT: f32 = 1.6;
const HEIGHT: f32 = 1.75;
const RADIUS: f32 = 0.3;
const FIELD_OF_VIEW: f32 = 65.0;

/// Radians per pixel of mouse movement.
const MOUSE_SENSITIVITY: f32 = 0.002;
/// How far the player can look up and down. Short of straight up, where
/// turning would spin the view.
const MAX_PITCH: f32 = 85.0 * std::f32::consts::PI / 180.0;

/// Metres per second, before [`WalkSpeed::multiplier`].
const WALK_SPEED: f32 = 3.0;
const RUN_SPEED: f32 = 5.0;
/// How fast the player gets up to speed and stops, in m/s².
const ACCELERATION: f32 = 35.0;
const GRAVITY: f32 = 14.0;
const MAX_FALL_SPEED: f32 = 10.0;
const HOP_HEIGHT: f32 = 0.35;
/// The player can stand on surfaces whose normal points up at least this much
/// (about 45 degrees). Steeper ones are walls.
const MIN_GROUND_NORMAL_Y: f32 = 0.7;
/// The player still stands on the ground when it is this close, because a
/// fixed step doesn't always end in touch with it.
const GROUND_REACH: f32 = 0.02;

pub struct PlayerPlugin;

impl Plugin for PlayerPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, spawn_player)
            .add_systems(
                RunFixedMainLoop,
                (look_around, request_hop)
                    .in_set(RunFixedMainLoopSystems::BeforeFixedMainLoop)
                    .run_if(in_state(GameState::Playing)),
            )
            // The fixed timestep makes movement the same at every frame rate.
            .add_systems(
                FixedUpdate,
                move_player.run_if(in_state(GameState::Playing)),
            )
            .add_systems(OnExit(GameState::Playing), stop_player)
            .add_systems(Update, (turn_camera, lock_cursor));
    }
}

/// The player's body. Its `Transform` is where the feet are and never rotates;
/// the view direction is in `yaw` and `pitch`, which turn the child camera.
///
/// It deliberately has no `Collider` of its own, so rays cast from the camera
/// can't hit it: [`move_player`] sweeps a [`BodyShape`] through the world.
#[derive(Component, Debug, Default, Clone, Reflect)]
#[reflect(Component)]
#[require(BodyShape, Transform, Visibility, TranslationInterpolation)]
pub struct Player {
    /// Radians, anticlockwise seen from above; 0 looks towards -Z.
    pub yaw: f32,
    /// Radians, positive looks up.
    pub pitch: f32,
    pub velocity: Vec3,
    pub grounded: bool,
    wants_hop: bool,
}

/// The upright capsule that bumps into things.
#[derive(Component)]
struct BodyShape(Collider);

impl Default for BodyShape {
    fn default() -> Self {
        Self(Collider::capsule(RADIUS, HEIGHT - 2.0 * RADIUS))
    }
}

fn spawn_player(mut commands: Commands) {
    commands.spawn((
        Name::new("Player"),
        Player::default(),
        Transform::from_translation(START),
        children![(
            Name::new("Player Camera"),
            PlayerCamera,
            Camera3d::default(),
            Projection::Perspective(PerspectiveProjection {
                fov: FIELD_OF_VIEW.to_radians(),
                ..default()
            }),
            Transform::from_xyz(0.0, EYE_HEIGHT, 0.0),
        )],
    ));
}

/// Runs before the fixed steps, so movement already follows the new direction.
fn look_around(mouse: Res<AccumulatedMouseMotion>, mut player: Single<&mut Player>) {
    let turn = mouse.delta * MOUSE_SENSITIVITY;
    if turn != Vec2::ZERO {
        player.yaw = (player.yaw - turn.x).rem_euclid(std::f32::consts::TAU);
        player.pitch = (player.pitch - turn.y).clamp(-MAX_PITCH, MAX_PITCH);
    }
}

fn turn_camera(
    player: Single<&Player, Changed<Player>>,
    mut camera: Single<&mut Transform, With<PlayerCamera>>,
) {
    camera.rotation = Quat::from_euler(EulerRot::YXZ, player.yaw, player.pitch, 0.0);
}

/// Holds the cursor while playing and lets go of it in every other state.
fn lock_cursor(
    state: Res<State<GameState>>,
    buttons: Res<ButtonInput<MouseButton>>,
    window: Single<(&Window, &mut CursorOptions), With<PrimaryWindow>>,
) {
    let (window, mut cursor) = window.into_inner();
    let lock = *state.get() == GameState::Playing && window.focused;
    // The system or browser can end the lock without Bevy noticing, so a
    // click in the window asks for it again.
    let retry = lock && buttons.get_just_pressed().next().is_some();
    if cursor.visible == lock || retry {
        cursor.visible = !lock;
        cursor.grab_mode = if lock {
            CursorGrabMode::Locked
        } else {
            CursorGrabMode::None
        };
    }
}

/// Remembers the key press until the next fixed step, which may be a few
/// frames away.
fn request_hop(keys: Res<ButtonInput<KeyCode>>, mut player: Single<&mut Player>) {
    if keys.just_pressed(KeyCode::Space) {
        player.wants_hop = true;
    }
}

fn stop_player(mut player: Single<&mut Player>) {
    player.velocity = Vec3::ZERO;
    player.wants_hop = false;
}

/// The horizontal velocity the movement keys ask for.
fn wanted_velocity(keys: &ButtonInput<KeyCode>, yaw: f32, multiplier: f32) -> Vec3 {
    let axis = |positive, negative| {
        f32::from(i8::from(keys.pressed(positive)) - i8::from(keys.pressed(negative)))
    };
    let direction = Vec3::new(
        axis(KeyCode::KeyD, KeyCode::KeyA),
        0.0,
        axis(KeyCode::KeyS, KeyCode::KeyW),
    );
    let speed = if keys.any_pressed([KeyCode::ShiftLeft, KeyCode::ShiftRight]) {
        RUN_SPEED
    } else {
        WALK_SPEED
    };
    Quat::from_rotation_y(yaw) * direction.normalize_or_zero() * speed * multiplier
}

fn move_player(
    time: Res<Time>,
    keys: Res<ButtonInput<KeyCode>>,
    walk_speed: Res<WalkSpeed>,
    mover: MoveAndSlide,
    player: Single<(&mut Player, &mut Transform, &BodyShape)>,
) {
    let (mut player, mut transform, shape) = player.into_inner();
    let dt = time.delta_secs();

    let wanted = wanted_velocity(&keys, player.yaw, walk_speed.multiplier);
    let mut velocity = player
        .velocity
        .with_y(0.0)
        .move_towards(wanted, ACCELERATION * dt);
    velocity.y = (player.velocity.y - GRAVITY * dt).max(-MAX_FALL_SPEED);
    if std::mem::take(&mut player.wants_hop) && player.grounded {
        velocity.y = (2.0 * GRAVITY * HOP_HEIGHT).sqrt();
    }

    let to_centre = Vec3::Y * HEIGHT / 2.0;
    let config = MoveAndSlideConfig::default();
    let mut grounded = false;
    let moved = mover.move_and_slide(
        &shape.0,
        transform.translation + to_centre,
        Quat::IDENTITY,
        velocity,
        time.delta(),
        &config,
        &SpatialQueryFilter::DEFAULT,
        |hit| {
            grounded |= hit.normal.y >= MIN_GROUND_NORMAL_Y;
            MoveAndSlideHitResponse::Accept
        },
    );

    grounded |= mover
        .cast_move(
            &shape.0,
            moved.position,
            Quat::IDENTITY,
            Vec3::NEG_Y * GROUND_REACH,
            config.skin_width,
            &SpatialQueryFilter::DEFAULT,
        )
        .is_some_and(|hit| hit.normal1.y >= MIN_GROUND_NORMAL_Y);

    transform.translation = moved.position - to_centre;
    player.velocity = moved.projected_velocity;
    player.grounded = grounded && velocity.y <= 0.0;
    if player.grounded {
        player.velocity.y = 0.0;
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use bevy::time::TimeUpdateStrategy;

    use super::*;

    const FPS: f64 = 64.0;

    /// The player on a large floor, without a window.
    fn world_with_floor(fps: f64) -> App {
        let mut app = App::new();
        app.add_plugins((
            MinimalPlugins,
            TransformPlugin,
            AssetPlugin::default(),
            bevy::state::app::StatesPlugin,
            bevy::world_serialization::WorldSerializationPlugin,
        ))
        .init_asset::<Mesh>()
        .init_asset::<StandardMaterial>()
        .init_resource::<ButtonInput<KeyCode>>()
        .init_resource::<ButtonInput<MouseButton>>()
        .init_resource::<AccumulatedMouseMotion>()
        .add_plugins((
            PhysicsPlugins::default(),
            crate::core::CorePlugin,
            PlayerPlugin,
        ))
        .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_secs_f64(
            1.0 / fps,
        )));
        spawn_block(
            &mut app,
            Vec3::new(0.0, -0.5, 0.0),
            Vec3::new(100.0, 1.0, 100.0),
        );
        app.finish();
        app.cleanup();
        // Settle on the floor.
        run(&mut app, 0.5, fps);
        app
    }

    fn spawn_block(app: &mut App, centre: Vec3, size: Vec3) {
        app.world_mut().spawn((
            RigidBody::Static,
            Collider::cuboid(size.x, size.y, size.z),
            Transform::from_translation(centre),
        ));
    }

    fn run(app: &mut App, seconds: f64, fps: f64) {
        for _ in 0..(seconds * fps).round() as usize {
            app.update();
        }
    }

    fn press(app: &mut App, keys: &[KeyCode]) {
        let mut input = app.world_mut().resource_mut::<ButtonInput<KeyCode>>();
        for key in keys {
            input.press(*key);
        }
    }

    fn player(app: &mut App) -> (Vec3, Player) {
        let mut query = app.world_mut().query::<(&Transform, &Player)>();
        let (transform, player) = query.single(app.world()).unwrap();
        (transform.translation, player.clone())
    }

    #[test]
    fn stands_still_on_the_floor() {
        let mut app = world_with_floor(FPS);
        run(&mut app, 2.0, FPS);
        let (position, player) = player(&mut app);
        assert!(player.grounded);
        assert!(position.distance(START) < 0.03, "at {position}");
    }

    #[test]
    fn speed_is_the_same_at_every_frame_rate() {
        for (run_key, multiplier, speed) in
            [(false, 1.0, 3.0), (true, 1.0, 5.0), (true, 1.45, 7.25)]
        {
            for fps in [20.0, 60.0, 64.0, 144.0, 300.0] {
                let mut app = world_with_floor(fps);
                app.world_mut().resource_mut::<WalkSpeed>().multiplier = multiplier;
                press(&mut app, &[KeyCode::KeyW]);
                if run_key {
                    press(&mut app, &[KeyCode::ShiftLeft]);
                }
                run(&mut app, 1.0, fps);
                let from = player(&mut app).0;
                run(&mut app, 2.0, fps);
                let moved = player(&mut app).0 - from;
                assert!(
                    (moved - Vec3::NEG_Z * speed * 2.0).length() < 0.05,
                    "{moved} at {fps} fps, wanted {speed} m/s"
                );
            }
        }
    }

    #[test]
    fn stays_grounded_while_running() {
        let mut app = world_with_floor(FPS);
        press(&mut app, &[KeyCode::KeyW, KeyCode::ShiftLeft]);
        for _ in 0..200 {
            app.update();
            assert!(player(&mut app).1.grounded);
        }
    }

    #[test]
    fn walking_diagonally_is_not_faster() {
        let mut app = world_with_floor(FPS);
        press(&mut app, &[KeyCode::KeyW, KeyCode::KeyD]);
        run(&mut app, 1.0, FPS);
        let velocity = player(&mut app).1.velocity;
        assert!((velocity.length() - WALK_SPEED).abs() < 0.01);
        assert!(velocity.x > 0.0 && velocity.z < 0.0);
    }

    #[test]
    fn hops_once_and_lands() {
        // At a high frame rate most frames have no fixed step, which must not
        // lose the key press.
        for fps in [30.0, 64.0, 300.0] {
            let mut app = world_with_floor(fps);
            press(&mut app, &[KeyCode::Space]);
            app.update();
            app.world_mut()
                .resource_mut::<ButtonInput<KeyCode>>()
                .clear();
            let mut top = 0.0f32;
            for _ in 0..fps as usize {
                app.update();
                top = top.max(player(&mut app).0.y);
            }
            assert!((0.25..0.4).contains(&top), "{top} m high at {fps} fps");
            let (position, player) = player(&mut app);
            assert!(player.grounded && position.y < 0.03);
        }
    }

    fn move_mouse(app: &mut App, delta: Vec2) {
        app.world_mut()
            .resource_mut::<AccumulatedMouseMotion>()
            .delta = delta;
        app.update();
        app.world_mut()
            .resource_mut::<AccumulatedMouseMotion>()
            .delta = Vec2::ZERO;
    }

    fn view_direction(app: &mut App) -> Vec3 {
        let mut query = app
            .world_mut()
            .query_filtered::<&Transform, With<PlayerCamera>>();
        *query.single(app.world()).unwrap().forward()
    }

    #[test]
    fn walks_where_the_mouse_points() {
        let mut app = world_with_floor(FPS);
        // A quarter turn to the right.
        move_mouse(
            &mut app,
            Vec2::X * std::f32::consts::FRAC_PI_2 / MOUSE_SENSITIVITY,
        );
        assert!(view_direction(&mut app).distance(Vec3::X) < 1e-3);
        press(&mut app, &[KeyCode::KeyW]);
        run(&mut app, 0.5, FPS);
        let velocity = player(&mut app).1.velocity;
        assert!(velocity.distance(Vec3::X * WALK_SPEED) < 0.01, "{velocity}");
    }

    #[test]
    fn looking_up_and_down_stops_before_vertical() {
        let mut app = world_with_floor(FPS);
        move_mouse(&mut app, Vec2::NEG_Y * 1e5);
        let up = view_direction(&mut app);
        assert!((0.99..0.9999).contains(&up.y) && up.z < 0.0, "{up}");
        move_mouse(&mut app, Vec2::Y * 1e5);
        let down = view_direction(&mut app);
        assert!((-0.9999..-0.99).contains(&down.y) && down.z < 0.0);
    }

    #[test]
    fn the_cursor_is_locked_only_while_playing() {
        let mut app = world_with_floor(FPS);
        let window = app
            .world_mut()
            .spawn((Window::default(), PrimaryWindow))
            .id();
        for (state, locked) in [
            (GameState::Playing, true),
            (GameState::Menu, false),
            (GameState::Playing, true),
            (GameState::Shopping, false),
            (GameState::Playing, true),
            (GameState::Paused, false),
            (GameState::Won, false),
        ] {
            app.world_mut()
                .resource_mut::<NextState<GameState>>()
                .set(state);
            app.update();
            let cursor = app.world().get::<CursorOptions>(window).unwrap();
            assert_eq!(cursor.visible, !locked, "{state:?}");
            assert_eq!(cursor.grab_mode == CursorGrabMode::Locked, locked);
        }

        // Switching to another window lets go too.
        app.world_mut()
            .resource_mut::<NextState<GameState>>()
            .set(GameState::Playing);
        app.world_mut().get_mut::<Window>(window).unwrap().focused = false;
        app.update();
        assert!(app.world().get::<CursorOptions>(window).unwrap().visible);
    }

    #[test]
    fn only_moves_while_playing() {
        let mut app = world_with_floor(FPS);
        press(&mut app, &[KeyCode::KeyW]);
        run(&mut app, 0.5, FPS);
        app.world_mut()
            .resource_mut::<NextState<GameState>>()
            .set(GameState::Paused);
        run(&mut app, 0.1, FPS);
        let from = player(&mut app).0;
        run(&mut app, 0.5, FPS);
        move_mouse(&mut app, Vec2::splat(100.0));
        let (position, player) = player(&mut app);
        assert_eq!(position, from);
        assert_eq!((player.yaw, player.pitch), (0.0, 0.0));
    }
}
