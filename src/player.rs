//! First-person movement and looking around.

use avian3d::prelude::*;
use bevy::{
    ecs::system::SystemParam,
    input::mouse::AccumulatedMouseMotion,
    prelude::*,
    window::{CursorGrabMode, CursorOptions, PrimaryWindow},
};

use crate::core::{GameState, PlayerCamera, WalkSpeed};

/// Where the player stands at the start, looking towards -Z: in front of the
/// middle of the room.
pub const START: Vec3 = Vec3::new(0.0, 0.0, 5.0);
const EYE_HEIGHT: f32 = 1.6;
const HEIGHT: f32 = 1.75;
const RADIUS: f32 = 0.3;
const FIELD_OF_VIEW: f32 = 65.0;

/// Radians per pixel of mouse movement.
const MOUSE_SENSITIVITY: f32 = 0.002;
/// How far the player can look up and down. Short of straight up, where
/// turning would spin the view.
pub const MAX_PITCH: f32 = 85.0 * std::f32::consts::PI / 180.0;

/// Turn off for a perfectly steady view.
const HEAD_BOB: bool = true;
/// How far the view moves down with each step and sideways every other step,
/// in metres at running speed.
const BOB_SIZE: Vec2 = Vec2::new(0.012, 0.022);
/// Metres per step. Longer than real steps, to stay calm at high speed.
const BOB_STEP: f32 = 1.5;
/// How quickly the bob starts and stops; higher is quicker.
const BOB_EASING: f32 = 8.0;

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

/// Loose items closer to the player's axis than this are pushed aside.
const PUSH_RADIUS: f32 = 0.4;
/// The fastest a loose item is pushed, in m/s. A faster player walks over
/// the items that don't get away in time.
const MAX_PUSH_SPEED: f32 = 2.0;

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
                (move_player, push_loose_items)
                    .chain()
                    .run_if(in_state(GameState::Playing)),
            )
            .add_systems(OnExit(GameState::Playing), stop_player)
            .add_systems(Update, (place_camera, lock_cursor));
    }
}

/// The player's body. Its `Transform` is where the feet are and never rotates;
/// the view direction is in `yaw` and `pitch`, which turn the child camera.
///
/// It deliberately has no `Collider` of its own, so rays cast from the camera
/// can't hit it: [`move_player`] sweeps a [`BodyShape`] through the world.
/// Walls and other fixed things stop it. Loose things never do;
/// [`push_loose_items`] moves them out of the way instead, because real
/// contacts would block the player or squeeze small items until they shoot off.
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
            HeadBob::default(),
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

fn place_camera(
    time: Res<Time>,
    player: Single<&Player>,
    camera: Single<(&mut Transform, &mut HeadBob), With<PlayerCamera>>,
) {
    let (mut transform, mut bob) = camera.into_inner();
    let turn = Quat::from_rotation_y(player.yaw);
    let mut eyes = Vec3::Y * EYE_HEIGHT;
    if HEAD_BOB {
        let speed = if player.grounded {
            player.velocity.xz().length()
        } else {
            0.0
        };
        eyes += turn * bob.advance(speed, time.delta_secs()).extend(0.0);
    }
    transform.set_if_neq(
        Transform::from_translation(eyes).with_rotation(turn * Quat::from_rotation_x(player.pitch)),
    );
}

/// The gentle sway of the view while walking.
#[derive(Component, Debug, Default)]
struct HeadBob {
    /// Steps taken, modulo 2: one left, one right.
    steps: f32,
    /// 0 at rest, 1 at running speed.
    strength: f32,
}

impl HeadBob {
    /// Follows a player who walks at `speed`, and returns how far the view is
    /// off to the right and up.
    fn advance(&mut self, speed: f32, dt: f32) -> Vec2 {
        self.steps = (self.steps + speed * dt / BOB_STEP) % 2.0;
        let wanted = (speed / RUN_SPEED).min(1.0);
        self.strength.smooth_nudge(&wanted, BOB_EASING, dt);
        let angle = self.steps * std::f32::consts::PI;
        // Two dips for each sway, so the head traces a flat figure of eight.
        Vec2::new(angle.sin(), -angle.sin().powi(2)) * BOB_SIZE * self.strength
    }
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
    loose: LooseBodies,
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
    let start = transform.translation + to_centre;
    let config = MoveAndSlideConfig::default();
    let solid = SpatialQueryFilter::from_excluded_entities(loose.near(
        &mover.spatial_query,
        &shape.0,
        start,
    ));
    let mut grounded = false;
    let moved = mover.move_and_slide(
        &shape.0,
        start,
        Quat::IDENTITY,
        velocity,
        time.delta(),
        &config,
        &solid,
        |hit| {
            if hit.normal.y >= MIN_GROUND_NORMAL_Y {
                grounded = true;
            } else if hit.normal.y > 0.0 && velocity.y <= 0.0 {
                // The round end of the capsule would slide up the edge of a
                // low obstacle. Unless hopping, treat it as a wall.
                let slide = hit.velocity.reject_from(**hit.normal);
                if slide.y > 0.0
                    && let Ok(wall) = Dir3::new(hit.normal.with_y(0.0))
                {
                    *hit.normal = wall;
                }
            }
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
            &solid,
        )
        .is_some_and(|hit| hit.normal1.y >= MIN_GROUND_NORMAL_Y);

    transform.translation = moved.position - to_centre;
    player.velocity = moved.projected_velocity;
    player.grounded = grounded && velocity.y <= 0.0;
    if player.grounded {
        player.velocity.y = 0.0;
        // Rounding in the slide leaves a trace of speed that would keep
        // nudging items awake.
        if player.velocity.length() < 0.01 {
            player.velocity = Vec3::ZERO;
        }
    }
}

/// Finds the colliders of dynamic bodies.
#[derive(SystemParam)]
struct LooseBodies<'w, 's> {
    colliders: Query<'w, 's, &'static ColliderOf>,
    bodies: Query<'w, 's, &'static RigidBody>,
}

impl LooseBodies<'_, '_> {
    /// Those within reach of one fixed step from `position`.
    fn near(&self, space: &SpatialQuery, shape: &Collider, position: Vec3) -> Vec<Entity> {
        const MARGIN: f32 = 0.5;
        let mut found =
            space.aabb_intersections_with_aabb(shape.aabb(position, Quat::IDENTITY, MARGIN));
        found.retain(|collider| self.body(*collider).is_some());
        found
    }

    /// The dynamic body the collider belongs to.
    fn body(&self, collider: Entity) -> Option<Entity> {
        let body = self.colliders.get(collider).ok()?.body;
        self.bodies.get(body).ok()?.is_dynamic().then_some(body)
    }
}

/// Gives loose bodies in the player's way a limited speed out of it. Standing
/// still pushes nothing, so items around the player can come to rest.
fn push_loose_items(
    player: Single<(&Player, &Transform)>,
    space: SpatialQuery,
    loose: LooseBodies,
    mut bodies: Query<(&Position, &mut LinearVelocity)>,
) {
    let (player, transform) = *player;
    let Ok((ahead, speed)) = Dir3::new_and_length(player.velocity.with_y(0.0)) else {
        return;
    };
    let speed = speed.min(MAX_PUSH_SPEED);

    let reach = Collider::cylinder(PUSH_RADIUS, HEIGHT);
    let centre = transform.translation + Vec3::Y * HEIGHT / 2.0;
    let touched =
        space.shape_intersections(&reach, centre, Quat::IDENTITY, &SpatialQueryFilter::DEFAULT);
    for body in touched.into_iter().filter_map(|hit| loose.body(hit)) {
        let Ok((position, mut velocity)) = bodies.get_mut(body) else {
            continue;
        };
        let offset = (position.0 - transform.translation).with_y(0.0);
        if offset.dot(*ahead) < 0.0 {
            // Already behind the player.
            continue;
        }
        let direction = push_direction(offset, *ahead);
        let missing = speed - velocity.dot(direction);
        if missing > 0.0 {
            velocity.0 += direction * missing;
        }
    }
}

/// Outwards and to the side, so that things ahead make way instead of being
/// shoved along in front of the player.
fn push_direction(offset: Vec3, ahead: Vec3) -> Vec3 {
    let right = ahead.cross(Vec3::Y);
    let side = if offset.dot(right) >= 0.0 {
        right
    } else {
        -right
    };
    (offset.normalize_or_zero() + side).normalize()
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use bevy::time::TimeUpdateStrategy;

    use super::*;
    use crate::{
        core::{Item, ItemKind},
        models::{ItemAssets, ModelsPlugin, spawn_item},
    };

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
            ModelsPlugin,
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
        app.world_mut()
            .resource_mut::<NextState<GameState>>()
            .set(GameState::Playing);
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
    fn head_bob_is_subtle_and_settles() {
        let mut app = world_with_floor(FPS);
        let eyes = |app: &mut App| {
            let mut query = app
                .world_mut()
                .query_filtered::<&Transform, With<PlayerCamera>>();
            query.single(app.world()).unwrap().translation
        };
        let level = Vec3::Y * EYE_HEIGHT;
        assert_eq!(eyes(&mut app), level);

        run_at_top_speed(&mut app);
        let mut largest = 0.0f32;
        for _ in 0..200 {
            let from = eyes(&mut app);
            app.update();
            let to = eyes(&mut app);
            largest = largest.max(to.distance(level));
            assert!(to.distance(from) < 0.01, "jumped from {from} to {to}");
        }
        assert!(largest <= BOB_SIZE.length());
        assert_eq!(largest > 0.0, HEAD_BOB);

        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .reset_all();
        run(&mut app, 2.0, FPS);
        assert!(eyes(&mut app).distance(level) < 1e-4);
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

    fn face(app: &mut App, yaw: f32) {
        let mut query = app.world_mut().query::<&mut Player>();
        query.single_mut(app.world_mut()).unwrap().yaw = yaw;
    }

    fn run_at_top_speed(app: &mut App) {
        app.world_mut().resource_mut::<WalkSpeed>().multiplier = 1.45;
        press(app, &[KeyCode::KeyW, KeyCode::ShiftLeft]);
    }

    #[test]
    fn walls_stop_the_fastest_player_from_every_side() {
        let mut app = world_with_floor(FPS);
        // A closed room with thin walls, and a post in it.
        for side in [-1.0, 1.0] {
            let along_x = Vec3::new(8.05, 3.0, 0.05);
            spawn_block(&mut app, Vec3::new(0.0, 1.5, 5.0 + 4.0 * side), along_x);
            let along_z = Vec3::new(0.05, 3.0, 8.05);
            spawn_block(&mut app, Vec3::new(4.0 * side, 1.5, 5.0), along_z);
        }
        spawn_block(&mut app, Vec3::new(1.0, 1.0, 4.0), Vec3::new(0.1, 2.0, 0.1));
        app.update();
        run_at_top_speed(&mut app);
        for step in 0..40 {
            face(&mut app, step as f32 * 2.4);
            for _ in 0..50 {
                app.update();
                let at = player(&mut app).0 - START;
                assert!(
                    at.x.abs().max(at.z.abs()) < 4.0 - RADIUS && at.y.abs() < 0.05,
                    "escaped to {at}"
                );
                assert!(
                    at.xz().distance(Vec2::new(1.0, -1.0)) > RADIUS,
                    "inside the post at {at}"
                );
            }
        }
    }

    #[test]
    fn slides_along_a_wall() {
        let mut app = world_with_floor(FPS);
        spawn_block(
            &mut app,
            Vec3::new(0.0, 1.5, 4.0),
            Vec3::new(60.0, 3.0, 0.2),
        );
        app.update();
        // 45 degrees into the wall, to the right.
        face(&mut app, -std::f32::consts::FRAC_PI_4);
        press(&mut app, &[KeyCode::KeyW]);
        run(&mut app, 1.0, FPS);
        let from = player(&mut app).0;
        run(&mut app, 1.0, FPS);
        let moved = player(&mut app).0 - from;
        assert!(moved.x > 1.8 && moved.z.abs() < 0.02, "{moved}");
    }

    #[test]
    fn low_edges_block_walking_but_can_be_hopped_on() {
        let mut app = world_with_floor(FPS);
        let top = 0.15;
        spawn_block(
            &mut app,
            Vec3::new(0.0, top / 2.0, 1.0),
            Vec3::new(4.0, top, 4.0),
        );
        app.update();
        press(&mut app, &[KeyCode::KeyW]);
        run(&mut app, 1.5, FPS);
        let position = player(&mut app).0;
        assert!(position.y < 0.05 && position.z > 3.0, "at {position}");

        press(&mut app, &[KeyCode::Space]);
        app.update();
        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .clear();
        run(&mut app, 0.8, FPS);
        let (position, player) = player(&mut app);
        assert!(player.grounded && (position.y - top).abs() < 0.05);
    }

    /// A pile of 192 items, 1.6 m wide, across the way to -Z.
    fn spawn_pile(app: &mut App) {
        app.world_mut()
            .run_system_cached(|mut commands: Commands, assets: Res<ItemAssets>| {
                for index in 0..192u16 {
                    let cell = Vec3::new(
                        f32::from(index % 8) - 3.5,
                        f32::from(index / 64) + 0.7,
                        f32::from(index / 8 % 8) - 3.5,
                    );
                    let transform = Transform::from_translation(cell * 0.2)
                        .with_rotation(Quat::from_rotation_y(f32::from(index)));
                    let kind = ItemKind((index % 96) as u8);
                    spawn_item(&mut commands, &assets, kind, transform);
                }
            })
            .unwrap();
    }

    fn items_in_the_way(app: &mut App) -> usize {
        let mut query = app.world_mut().query_filtered::<&Position, With<Item>>();
        query
            .iter(app.world())
            .filter(|at| at.x.abs() < 0.2 && at.z.abs() < 0.8)
            .count()
    }

    #[test]
    fn a_pile_makes_way_without_slowing_the_player_or_being_launched() {
        for (keys, multiplier, speed) in [
            (&[KeyCode::KeyW][..], 1.0, 3.0),
            (&[KeyCode::KeyW, KeyCode::ShiftLeft], 1.45, 7.25),
        ] {
            let mut app = world_with_floor(FPS);
            app.world_mut().resource_mut::<WalkSpeed>().multiplier = multiplier;
            spawn_pile(&mut app);
            run(&mut app, 8.0, FPS);
            let before = items_in_the_way(&mut app);

            press(&mut app, keys);
            let mut fastest = 0.0f32;
            let mut highest = 0.0f32;
            let mut steps = 0;
            while player(&mut app).0.z > -3.0 {
                app.update();
                steps += 1;
                assert!(steps < 400, "stuck at {}", player(&mut app).0);
                if steps > 20 {
                    let velocity = player(&mut app).1.velocity;
                    assert!((velocity.length() - speed).abs() < 0.01, "{velocity}");
                }
                let mut items = app
                    .world_mut()
                    .query_filtered::<(&Position, &LinearVelocity), With<Item>>();
                for (position, velocity) in items.iter(app.world()) {
                    fastest = fastest.max(velocity.length());
                    highest = highest.max(position.y);
                    assert!(position.y > 0.0, "pushed through the floor");
                }
            }
            app.world_mut()
                .resource_mut::<ButtonInput<KeyCode>>()
                .reset_all();
            run(&mut app, 8.0, FPS);
            let after = items_in_the_way(&mut app);
            println!("{speed} m/s: {before} -> {after} in the way, {fastest} m/s, {highest} m");
            assert!(after * 2 < before, "{after} of {before} still in the way");
            assert!(fastest < 4.5, "launched at {fastest} m/s");
            assert!(highest < 1.0, "launched {highest} m up");
        }
    }

    #[test]
    fn items_against_a_wall_do_not_block_or_shoot_off() {
        let mut app = world_with_floor(FPS);
        spawn_pile(&mut app);
        spawn_block(
            &mut app,
            Vec3::new(0.0, 1.5, -1.0),
            Vec3::new(20.0, 3.0, 0.2),
        );
        run(&mut app, 6.0, FPS);
        run_at_top_speed(&mut app);
        for _ in 0..200 {
            app.update();
            let mut items = app
                .world_mut()
                .query_filtered::<(&Position, &LinearVelocity), With<Item>>();
            for (position, velocity) in items.iter(app.world()) {
                // A squeezed item may sink in for a moment, but never through.
                assert!(
                    position.z > -0.95 && position.y > -0.05,
                    "at {}",
                    position.0
                );
                assert!(velocity.length() < 4.5, "{} m/s", velocity.length());
            }
        }
        assert!((player(&mut app).0.z + 0.9 - RADIUS).abs() < 0.05);

        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .reset_all();
        run(&mut app, 2.0, FPS);
        let mut items = app.world_mut().query_filtered::<&Position, With<Item>>();
        for position in items.iter(app.world()) {
            assert!(
                position.z > -0.9 && position.y > 0.0,
                "ended at {}",
                position.0
            );
        }
    }

    #[test]
    fn standing_still_lets_items_sleep() {
        let mut app = world_with_floor(FPS);
        app.world_mut()
            .run_system_cached(|mut commands: Commands, assets: Res<ItemAssets>| {
                let at = Transform::from_translation(START + Vec3::new(0.1, 0.3, 0.0));
                spawn_item(&mut commands, &assets, ItemKind(0), at);
            })
            .unwrap();
        run(&mut app, 15.0, FPS);
        let mut asleep = app
            .world_mut()
            .query_filtered::<(), (With<Item>, With<Sleeping>)>();
        assert_eq!(asleep.iter(app.world()).count(), 1);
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
