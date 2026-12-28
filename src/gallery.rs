//! A debug view of one department's items, for judging their models:
//! `cargo run -- --gallery bakery`. It replaces the game, so nothing else
//! gets in the picture. Only in debug builds.

use avian3d::prelude::*;
use bevy::prelude::*;

use crate::{
    core::{Department, ItemKind, KINDS_PER_DEPARTMENT},
    dev_tools,
    models::{ItemAssets, ModelsPlugin, spawn_item},
};

const COLUMNS: usize = KINDS_PER_DEPARTMENT / 2;
const COLUMN_SPACING: f32 = 0.42;
const ROW_SPACING: f32 = 0.95;
const LABEL_WIDTH: f32 = 200.0;

/// What the gallery shows. Any change lays the items out again.
#[derive(Resource)]
struct Gallery {
    department: Department,
    /// Items fall with a tilt instead of standing still, to see how they rest.
    dropped: bool,
    /// Turns every standing item, in steps of 45 degrees.
    turn: u8,
}

/// A label, and the point on the floor it is shown at.
#[derive(Component)]
struct Label(Vec3);

#[derive(Component)]
struct Exhibit;

#[derive(Component)]
struct Title;

/// The department after `--gallery` on the command line, by the start of its
/// name; Produce if there is none. `None` without `--gallery`.
pub fn requested(mut args: impl Iterator<Item = String>) -> Option<Department> {
    args.find(|arg| arg == "--gallery")?;
    let wanted = args.next().unwrap_or_default().to_lowercase();
    let found = Department::ALL
        .into_iter()
        .find(|department| department.name().to_lowercase().starts_with(&wanted));
    if found.is_none() {
        eprintln!("There is no department called {wanted}; showing Produce");
    }
    Some(found.unwrap_or(Department::Produce))
}

pub fn run(department: Department) -> AppExit {
    App::new()
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                title: "Item gallery".into(),
                ..default()
            }),
            ..default()
        }))
        .add_plugins((
            PhysicsPlugins::default(),
            dev_tools::DevToolsPlugin,
            ModelsPlugin,
        ))
        .insert_resource(Gallery {
            department,
            dropped: false,
            turn: 0,
        })
        .add_systems(Startup, spawn_room)
        .add_systems(
            Update,
            (
                handle_keys,
                show_items.run_if(resource_changed::<Gallery>),
                place_labels,
            )
                .chain(),
        )
        .run()
}

fn spawn_room(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let size = Vec3::new(20.0, 0.5, 20.0);
    commands.spawn((
        Name::new("Floor"),
        Mesh3d(meshes.add(Cuboid::from_size(size))),
        MeshMaterial3d(materials.add(Color::srgb(0.80, 0.77, 0.72))),
        Transform::from_xyz(0.0, -size.y / 2.0, 0.0),
        RigidBody::Static,
        Collider::cuboid(size.x, size.y, size.z),
    ));
    commands.spawn((
        Name::new("Light"),
        DirectionalLight {
            illuminance: light_consts::lux::OVERCAST_DAY * 6.0,
            shadow_maps_enabled: true,
            ..default()
        },
        Transform::from_xyz(-2.0, 5.0, 4.0).looking_at(Vec3::ZERO, Vec3::Y),
    ));
    commands.insert_resource(GlobalAmbientLight {
        brightness: 500.0,
        ..default()
    });
    commands.spawn((
        Name::new("Gallery Camera"),
        Camera3d::default(),
        Projection::Perspective(PerspectiveProjection {
            fov: 0.38,
            ..default()
        }),
        Transform::from_xyz(0.0, 2.05, 3.5).looking_at(Vec3::new(0.0, 0.06, 0.0), Vec3::Y),
    ));
    commands.spawn((
        Title,
        Text::default(),
        TextColor(Color::BLACK),
        Node {
            position_type: PositionType::Absolute,
            left: px(12),
            top: px(8),
            ..default()
        },
    ));
}

fn handle_keys(keys: Res<ButtonInput<KeyCode>>, mut gallery: ResMut<Gallery>) {
    let step = if keys.just_pressed(KeyCode::ArrowRight) {
        1
    } else if keys.just_pressed(KeyCode::ArrowLeft) {
        Department::COUNT - 1
    } else {
        0
    };
    if step > 0 {
        let index = (gallery.department.index() + step) % Department::COUNT;
        gallery.department = Department::ALL[index];
    }
    if keys.just_pressed(KeyCode::Space) {
        gallery.dropped = !gallery.dropped;
    }
    if keys.just_pressed(KeyCode::KeyR) {
        gallery.turn = (gallery.turn + 1) % 8;
    }
}

fn show_items(
    mut commands: Commands,
    gallery: Res<Gallery>,
    assets: Res<ItemAssets>,
    meshes: Res<Assets<Mesh>>,
    exhibits: Query<Entity, With<Exhibit>>,
    mut title: Single<&mut Text, With<Title>>,
) {
    for entity in &exhibits {
        commands.entity(entity).despawn();
    }
    title.0 = format!(
        "{}\nLeft/Right: department   Space: drop or stand   R: turn",
        gallery.department.name()
    );

    let kinds = ItemKind::all().filter(|kind| kind.department() == gallery.department);
    for (index, kind) in kinds.enumerate() {
        let column = (index % COLUMNS) as f32 - (COLUMNS - 1) as f32 / 2.0;
        let row = (index / COLUMNS) as f32 - 0.5;
        let place = Vec3::new(column * COLUMN_SPACING, 0.0, row * ROW_SPACING);

        let transform = if gallery.dropped {
            Transform::from_translation(place + Vec3::Y * 0.5).with_rotation(Quat::from_euler(
                EulerRot::XYZ,
                0.3,
                index as f32,
                0.2,
            ))
        } else {
            Transform::from_translation(place + Vec3::Y * kind.def().size.y / 2.0).with_rotation(
                Quat::from_rotation_y(f32::from(gallery.turn) * std::f32::consts::FRAC_PI_4),
            )
        };
        let item = spawn_item(&mut commands, &assets, kind, transform);
        commands.entity(item).insert(Exhibit);
        if !gallery.dropped {
            commands.entity(item).insert(RigidBody::Static);
        }

        let triangles = meshes
            .get(&assets.mesh(kind))
            .and_then(Mesh::indices)
            .map_or(0, |indices| indices.len() / 3);
        commands.spawn((
            Exhibit,
            Label(place + Vec3::Z * 0.2),
            Text::new(format!("{}\n{triangles} triangles", kind.name())),
            TextFont {
                font_size: FontSize::Px(15.0),
                ..default()
            },
            TextColor(Color::BLACK),
            TextLayout::justify(Justify::Center),
            Node {
                position_type: PositionType::Absolute,
                width: px(LABEL_WIDTH),
                ..default()
            },
        ));
    }
}

fn place_labels(
    camera: Single<(&Camera, &GlobalTransform)>,
    mut labels: Query<(&Label, &mut Node)>,
) {
    let (camera, camera_transform) = *camera;
    for (label, mut node) in &mut labels {
        // Fails only until the camera is ready.
        if let Ok(position) = camera.world_to_viewport(camera_transform, label.0) {
            node.left = px(position.x - LABEL_WIDTH / 2.0);
            node.top = px(position.y);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn department(args: &str) -> Option<Department> {
        requested(args.split_whitespace().map(String::from))
    }

    #[test]
    fn the_command_line_picks_the_department() {
        assert_eq!(department("game"), None);
        assert_eq!(department("game --gallery"), Some(Department::Produce));
        assert_eq!(
            department("game --gallery bathroom"),
            Some(Department::BathroomCleaning)
        );
        assert_eq!(department("game --gallery Toys"), Some(Department::Toys));
        assert_eq!(department("game --gallery x"), Some(Department::Produce));
    }
}
