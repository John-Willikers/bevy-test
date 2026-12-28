//! The mess: every item, scattered across the floor while the game loads.
//!
//! `--seed 42` on the command line repeats a layout; the seed of every mess is
//! in the log.

mod layout;
mod random;
mod recovery;

use std::{collections::VecDeque, time::Duration};

use avian3d::prelude::*;
use bevy::{prelude::*, time::common_conditions::on_timer};

use crate::{
    core::{BOX_CAPACITY, GameStart, GameState, Item, OpenFloor, Progress},
    models::{ItemAssets, spawn_item},
    player,
};
use layout::{Placement, random_mess};

/// Items that start to fall in each frame.
const BATCH: usize = 48;
/// How much faster time passes while the items settle.
const LOADING_SPEED: f32 = 3.0;
/// Items get this many seconds of game time to settle. Here and there a few
/// in a heap would rock for much longer; those are put to sleep.
const LONGEST_SETTLING: f32 = 6.0;

pub struct SpawningPlugin;

impl Plugin for SpawningPlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(MessSeed(requested_seed(std::env::args())))
            .add_systems(
                OnEnter(GameState::Loading),
                (plan_mess.run_if(resource_equals(GameStart::NewMess)), hurry),
            )
            .add_systems(OnExit(GameState::Loading), stop_hurrying)
            .add_systems(
                Update,
                (drop_items, start_playing)
                    .chain()
                    .run_if(in_state(GameState::Loading))
                    .run_if(resource_exists::<Unspawned>),
            )
            .add_systems(
                FixedUpdate,
                recovery::return_lost_items
                    .run_if(on_timer(Duration::from_secs_f32(recovery::INTERVAL))),
            );
    }
}

/// The seed for the next mess. `None` makes a different one every time.
#[derive(Resource)]
struct MessSeed(Option<u64>);

fn requested_seed(mut args: impl Iterator<Item = String>) -> Option<u64> {
    args.find(|arg| arg == "--seed")?;
    let seed = args.next().and_then(|seed| seed.parse().ok());
    if seed.is_none() {
        eprintln!("--seed needs a whole number; making a random mess");
    }
    seed
}

/// The part of the mess that isn't in the room yet, during loading.
#[derive(Resource)]
struct Unspawned(VecDeque<Placement>);

fn plan_mess(
    mut commands: Commands,
    seed: Res<MessSeed>,
    time: Res<Time<Real>>,
    floor: Res<OpenFloor>,
    mut progress: ResMut<Progress>,
) {
    // Nobody presses Play at the same nanosecond twice.
    let seed = seed.0.unwrap_or(time.elapsed().as_nanos() as u64);
    info!("The seed of this mess is {seed}");
    let mess = random_mess(seed, &floor, player::START.xz());

    *progress = Progress::default();
    for item in &mess {
        progress.department_mut(item.kind.department()).items_total += 1;
    }
    for department in crate::core::Department::ALL {
        let tally = progress.department_mut(department);
        tally.boxes_total = tally.items_total / BOX_CAPACITY;
    }
    commands.insert_resource(Unspawned(mess.into()));
}

fn drop_items(mut commands: Commands, assets: Res<ItemAssets>, mut unspawned: ResMut<Unspawned>) {
    let count = unspawned.0.len().min(BATCH);
    for item in unspawned.0.drain(..count) {
        spawn_item(&mut commands, &assets, item.kind, item.transform);
    }
}

fn start_playing(
    mut commands: Commands,
    time: Res<Time>,
    unspawned: Res<Unspawned>,
    moving: Query<Entity, (With<Item>, Without<Sleeping>)>,
    mut next: ResMut<NextState<GameState>>,
    mut settling: Local<f32>,
) {
    if !unspawned.0.is_empty() {
        *settling = 0.0;
        return;
    }
    *settling += time.delta_secs();
    if moving.is_empty() || *settling >= LONGEST_SETTLING {
        for item in &moving {
            commands.entity(item).insert(Sleeping);
        }
        info!("The mess took {:.1} s to settle", *settling);
        commands.remove_resource::<Unspawned>();
        next.set(GameState::Playing);
    }
}

fn hurry(mut time: ResMut<Time<Virtual>>) {
    time.set_relative_speed(LOADING_SPEED);
}

fn stop_hurrying(mut time: ResMut<Time<Virtual>>) {
    time.set_relative_speed(1.0);
}

#[cfg(test)]
mod tests {
    use std::collections::HashMap;

    use bevy::{ecs::system::RunSystemOnce, time::TimeUpdateStrategy};

    use super::*;
    use crate::{
        core::{
            Carried, CorePlugin, Department, ITEMS_PER_KIND, ItemKind, KINDS_PER_DEPARTMENT, Packed,
        },
        models::ModelsPlugin,
        warehouse::WarehousePlugin,
    };

    const FPS: f64 = 64.0;
    const TOTAL: usize = Department::COUNT * KINDS_PER_DEPARTMENT * ITEMS_PER_KIND;

    /// The warehouse in the menu, without a window.
    fn warehouse(seed: u64) -> App {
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
        .add_plugins((
            PhysicsPlugins::default(),
            CorePlugin,
            ModelsPlugin,
            WarehousePlugin,
            SpawningPlugin,
        ))
        .insert_resource(MessSeed(Some(seed)))
        .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_secs_f64(
            1.0 / FPS,
        )));
        app.finish();
        app.cleanup();
        app.update();
        app
    }

    fn load(app: &mut App) {
        app.world_mut()
            .resource_mut::<NextState<GameState>>()
            .set(GameState::Loading);
        app.update();
    }

    fn state(app: &App) -> GameState {
        *app.world().resource::<State<GameState>>().get()
    }

    fn count<F: bevy::ecs::query::QueryFilter>(app: &mut App) -> usize {
        app.world_mut()
            .query_filtered::<(), F>()
            .iter(app.world())
            .count()
    }

    #[test]
    fn the_command_line_sets_the_seed() {
        let seed = |args: &str| requested_seed(args.split_whitespace().map(String::from));
        assert_eq!(seed("game"), None);
        assert_eq!(seed("game --seed 42"), Some(42));
        assert_eq!(seed("game --seed soup"), None);
    }

    #[test]
    fn a_saved_game_gets_no_random_mess() {
        let mut app = warehouse(1);
        app.insert_resource(GameStart::SavedGame);
        load(&mut app);
        for _ in 0..30 {
            app.update();
        }
        assert_eq!(count::<With<Item>>(&mut app), 0);
        assert_eq!(app.world().resource::<Progress>().overall().items_total, 0);
        assert_eq!(state(&app), GameState::Loading);
    }

    /// Play starts with everything on the floor, at rest and in the clear.
    #[test]
    fn the_whole_mess_settles_before_the_game_starts() {
        for seed in 0..6 {
            check_mess(seed);
        }
    }

    fn check_mess(seed: u64) {
        let mut app = warehouse(seed);
        assert_eq!(count::<With<Item>>(&mut app), 0);
        load(&mut app);
        while state(&app) == GameState::Loading {
            app.update();
        }
        assert_eq!(
            app.world().resource::<Time<Virtual>>().relative_speed(),
            1.0
        );

        let mut counts: HashMap<ItemKind, usize> = HashMap::new();
        for item in app.world_mut().query::<&Item>().iter(app.world()) {
            *counts.entry(item.kind).or_default() += 1;
        }
        assert_eq!(counts.values().sum::<usize>(), TOTAL);
        assert!(counts.values().all(|count| *count == ITEMS_PER_KIND));
        let overall = app.world().resource::<Progress>().overall();
        assert_eq!((overall.items_total, overall.boxes_total), (TOTAL, 96));

        // It stays that way until someone touches it.
        for _ in 0..(3.0 * FPS) as usize {
            app.update();
        }
        let moving = count::<(With<Item>, Without<Sleeping>)>(&mut app);
        assert_eq!(moving, 0, "some items still move");

        app.world_mut()
            .run_system_once(
                |items: Query<(Entity, &Item, &Position, &Rotation)>,
                 sensors: Query<Entity, With<Sensor>>,
                 space: SpatialQuery| {
                    let furniture = SpatialQueryFilter::from_excluded_entities(
                        items.iter().map(|item| item.0).chain(&sensors),
                    );
                    for (_, item, position, rotation) in &items {
                        let mut shape = item.kind.def().collider();
                        // A heap presses its lowest items a little into the
                        // floor, so only the core has to be clear.
                        shape.set_scale(Vec3::splat(0.5), 8);
                        let hits =
                            space.shape_intersections(&shape, position.0, rotation.0, &furniture);
                        let name = item.kind.name();
                        assert!(hits.is_empty(), "{name} is stuck at {}", position.0);
                        assert!(
                            (0.0..1.0).contains(&position.y),
                            "{name} is at {}",
                            position.0
                        );
                    }
                },
            )
            .unwrap();
    }

    #[test]
    fn items_that_leave_the_room_come_back() {
        let mut app = warehouse(1);
        let mut spawn = |at: Vec3| {
            app.world_mut()
                .run_system_once(move |mut commands: Commands, assets: Res<ItemAssets>| {
                    let at = Transform::from_translation(at);
                    spawn_item(&mut commands, &assets, ItemKind(0), at)
                })
                .unwrap()
        };
        let lost = [
            Vec3::new(3.0, -4.0, 2.0),
            Vec3::new(25.0, 1.0, 0.0),
            Vec3::new(0.0, 9.0, -8.0),
            Vec3::new(0.0, 2.0, 15.5),
        ]
        .map(&mut spawn);
        let inside = Vec3::new(5.0, 0.07, 8.0);
        let (kept, asleep) = (spawn(inside), spawn(Vec3::new(-21.0, 0.5, 0.0)));
        let held = [Vec3::NEG_Y * 5.0, Vec3::NEG_Y * 6.0].map(&mut spawn);
        app.world_mut().entity_mut(asleep).insert(Sleeping);
        // The same as in the basket and in a box.
        app.world_mut()
            .entity_mut(held[0])
            .insert((Carried, RigidBodyDisabled));
        app.world_mut().entity_mut(held[1]).insert((
            Packed {
                packing_box: Entity::PLACEHOLDER,
            },
            RigidBodyDisabled,
        ));

        for _ in 0..(6.0 * FPS) as usize {
            app.update();
        }
        let at = |entity| app.world().get::<Transform>(entity).unwrap().translation;
        let floor = app.world().resource::<OpenFloor>();
        for item in lost.into_iter().chain([asleep]) {
            let at = at(item);
            // It may roll a little after its fall.
            let near = floor
                .areas
                .iter()
                .any(|area| area.inflate(0.5).contains(at.xz()));
            assert!(near && (0.0..0.3).contains(&at.y), "an item is at {at}");
        }
        assert!(at(kept).distance(inside) < 0.1);
        assert_eq!(held.map(|item| at(item).y), [-5.0, -6.0]);
    }
}
