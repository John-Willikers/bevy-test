//! The clear lid of a full box, and the tape across it.
//!
//! They follow what is in the [`PackingBox`], and are its children.

use bevy::{light::NotShadowCaster, prelude::*};

use super::{handling::HandleBoxes, motion::HOP_TIME};
use crate::{
    core::*,
    models::{Part, PartShape, build_mesh},
    warehouse::BOX_SIZE,
};

/// Seconds that taping takes.
pub const TAPE_TIME: f32 = 1.0;
/// How many times faster the tape comes off when the player lets go.
const RETRACT: f32 = 4.0;
/// Seconds the lid takes to close or open.
const LID_TIME: f32 = 0.35;
/// How far an open lid is turned.
const OPEN_ANGLE: f32 = 1.9;

const LID_THICKNESS: f32 = 0.006;
/// Width and thickness of the tape, and how far it goes down the ends.
const TAPE: Vec3 = Vec3::new(0.06, 0.003, 0.07);
const ROLL_WIDTH: f32 = 0.08;
/// The parts of the taping spent on each end.
const END: f32 = 0.1;

pub fn plugin(app: &mut App) {
    app.init_resource::<ClosingAssets>()
        .add_systems(Startup, keep_shader_ready)
        .add_systems(
            Update,
            (add_lids, move_lids, move_tape).chain().after(HandleBoxes),
        );
}

/// The lid of a box, as its child. It closes when the box is full and goes
/// away when an item is taken out again.
#[derive(Component)]
pub struct Lid {
    /// From 0, closed, to 1. More than that is time to wait before closing.
    open: f32,
    /// How far the tape is, from 0 to 1.
    tape: f32,
    /// The player pulled the tape in this frame.
    pulled: bool,
}

impl Lid {
    /// Pulls the tape for some seconds, and tells whether it is all there.
    /// Only a closed lid can be taped.
    pub fn pull_tape(&mut self, seconds: f32) -> bool {
        if self.open > 0.0 {
            return false;
        }
        self.pulled = true;
        self.tape = (self.tape + seconds / TAPE_TIME).min(1.0);
        self.tape >= 1.0
    }
}

/// The tape is made of these, as children of the lid.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
enum TapePart {
    /// Down the left end of the box, where the tape starts.
    Start,
    /// Across the lid.
    Strip,
    /// Down the right end.
    End,
    /// What the player pulls the tape from.
    Roll,
}

impl TapePart {
    const ALL: [Self; 4] = [Self::Start, Self::Strip, Self::End, Self::Roll];

    /// Relative to the middle of the box's upper side. `None` if it isn't
    /// there yet, or no longer.
    fn pose(self, progress: f32) -> Option<Transform> {
        const TOP: f32 = LID_THICKNESS + TAPE.y / 2.0;

        let part = |from: f32, to: f32| ((progress - from) / (to - from)).clamp(0.0, 1.0);
        let down = |side: f32, part: f32| {
            let length = TAPE.z * part;
            Transform::from_xyz(
                side * (BOX_SIZE.x + TAPE.y) / 2.0,
                LID_THICKNESS + TAPE.y - length / 2.0,
                0.0,
            )
            .with_scale(Vec3::new(TAPE.y, length, TAPE.x))
        };
        let across = part(END, 1.0 - END);
        let edge = (across - 0.5) * BOX_SIZE.x;
        let (pose, visible) = match self {
            Self::Start => (down(-1.0, 1.0), progress > 0.0),
            Self::Strip => (
                Transform::from_xyz((edge - BOX_SIZE.x / 2.0) / 2.0, TOP, 0.0).with_scale(
                    Vec3::new((edge + BOX_SIZE.x / 2.0).max(1e-3), TAPE.y, TAPE.x),
                ),
                across > 0.0,
            ),
            Self::End => (
                down(1.0, part(1.0 - END, 1.0).max(1e-3)),
                progress > 1.0 - END,
            ),
            Self::Roll => (
                Transform::from_xyz(edge, LID_THICKNESS + ROLL_WIDTH / 2.0, 0.0)
                    .with_rotation(Quat::from_rotation_z(-edge / (ROLL_WIDTH / 2.0))),
                progress > 0.0 && progress < 1.0,
            ),
        };
        visible.then_some(pose)
    }
}

#[derive(Resource)]
struct ClosingAssets {
    lid: Handle<Mesh>,
    clear: Handle<StandardMaterial>,
    tape: Handle<Mesh>,
    roll: Handle<Mesh>,
    /// By [`Department::index`].
    tape_colors: [Handle<StandardMaterial>; Department::COUNT],
}

impl FromWorld for ClosingAssets {
    fn from_world(world: &mut World) -> Self {
        let mut meshes = world.resource_mut::<Assets<Mesh>>();
        // Its origin is the hinge, along the upper edge of the back.
        let lid = meshes.add(
            Mesh::from(Cuboid::new(BOX_SIZE.x, LID_THICKNESS, BOX_SIZE.z))
                .translated_by(Vec3::new(0.0, LID_THICKNESS / 2.0, BOX_SIZE.z / 2.0)),
        );
        let tape = meshes.add(Cuboid::from_length(1.0));
        let cylinder = |width: f32, depth: f32, color| {
            Part::new(PartShape::Cylinder, Vec3::new(width, depth, width), color)
                .rotated(Quat::from_rotation_x(std::f32::consts::FRAC_PI_2))
        };
        let roll = meshes.add(build_mesh(&[
            cylinder(ROLL_WIDTH, TAPE.x, Color::WHITE),
            cylinder(0.5 * ROLL_WIDTH, TAPE.x + 0.004, Color::srgb(0.8, 0.7, 0.6)),
        ]));

        let mut materials = world.resource_mut::<Assets<StandardMaterial>>();
        let clear = materials.add(StandardMaterial {
            base_color: Color::srgba(0.86, 0.95, 1.0, 0.2),
            alpha_mode: AlphaMode::Blend,
            perceptual_roughness: 0.15,
            ..default()
        });
        let tape_colors = Department::ALL.map(|department| {
            materials.add(StandardMaterial {
                base_color: department.color(),
                perceptual_roughness: 0.5,
                ..default()
            })
        });
        Self {
            lid,
            clear,
            tape,
            roll,
            tape_colors,
        }
    }
}

/// Draws a speck of the lid's look under the floor. Otherwise the GPU starts
/// preparing it when the first box is full, and that lid appears too late.
fn keep_shader_ready(mut commands: Commands, assets: Res<ClosingAssets>) {
    commands.spawn((
        Name::new("Lid shader warm-up"),
        Mesh3d(assets.lid.clone()),
        MeshMaterial3d(assets.clear.clone()),
        Transform::from_xyz(0.0, -5.0, 0.0).with_scale(Vec3::splat(0.001)),
        bevy::camera::visibility::NoFrustumCulling,
        NotShadowCaster,
    ));
}

fn hinge() -> Vec3 {
    Vec3::new(0.0, BOX_SIZE.y, -BOX_SIZE.z / 2.0)
}

fn lid_pose(open: f32) -> Transform {
    let open = EaseFunction::SineInOut.sample_clamped(open);
    Transform::from_translation(hinge()).with_rotation(Quat::from_rotation_x(-OPEN_ANGLE * open))
}

fn add_lids(
    mut commands: Commands,
    assets: Res<ClosingAssets>,
    boxes: Query<(Entity, Ref<PackingBox>), Changed<PackingBox>>,
    lids: Query<&ChildOf, With<Lid>>,
) {
    for (entity, packing_box) in &boxes {
        let Some(department) = packing_box.department() else {
            continue;
        };
        if !packing_box.is_full() || lids.iter().any(|lid| lid.parent() == entity) {
            continue;
        }
        // A box that was full from the start, as when loading, is closed.
        let is_new = packing_box.is_added();
        let lid = Lid {
            open: if is_new {
                0.0
            } else {
                1.0 + HOP_TIME / LID_TIME
            },
            tape: if packing_box.taped { 1.0 } else { 0.0 },
            pulled: false,
        };
        let color = &assets.tape_colors[department.index()];
        commands.spawn((
            Name::new("Box Lid"),
            Mesh3d(assets.lid.clone()),
            MeshMaterial3d(assets.clear.clone()),
            lid_pose(lid.open),
            lid,
            NotShadowCaster,
            ChildOf(entity),
            Children::spawn(SpawnIter(
                TapePart::ALL
                    .map(|part| {
                        let mesh = match part {
                            TapePart::Roll => &assets.roll,
                            _ => &assets.tape,
                        };
                        (
                            Name::new("Tape"),
                            part,
                            Mesh3d(mesh.clone()),
                            MeshMaterial3d(color.clone()),
                            Transform::default(),
                            Visibility::Hidden,
                        )
                    })
                    .into_iter(),
            )),
        ));
    }
}

fn move_lids(
    mut commands: Commands,
    time: Res<Time>,
    boxes: Query<&PackingBox>,
    mut lids: Query<(Entity, &mut Lid, &ChildOf, &mut Transform)>,
) {
    for (entity, mut lid, parent, mut transform) in &mut lids {
        let Ok(packing_box) = boxes.get(parent.parent()) else {
            continue;
        };
        if packing_box.taped && lid.open == 0.0 && lid.tape == 1.0 {
            continue;
        }
        let delta = time.delta_secs();
        if packing_box.is_full() {
            lid.open = (lid.open - delta / LID_TIME).max(0.0);
        } else {
            lid.open = lid.open.min(1.0) + delta / LID_TIME;
            if lid.open >= 1.0 {
                commands.entity(entity).despawn();
                continue;
            }
        }
        if packing_box.taped {
            lid.tape = 1.0;
        } else if !std::mem::take(&mut lid.pulled) {
            lid.tape = (lid.tape - delta * RETRACT / TAPE_TIME).max(0.0);
        }
        transform.set_if_neq(lid_pose(lid.open));
    }
}

fn move_tape(
    lids: Query<(&Lid, &Children), Changed<Lid>>,
    mut parts: Query<(&TapePart, &mut Transform, &mut Visibility)>,
) {
    for (lid, children) in &lids {
        for &child in children {
            let Ok((part, mut transform, mut visibility)) = parts.get_mut(child) else {
                continue;
            };
            let pose = part.pose(lid.tape);
            visibility.set_if_neq(match pose {
                Some(_) => Visibility::Inherited,
                None => Visibility::Hidden,
            });
            if let Some(mut pose) = pose {
                // From the middle of the lid to its hinge.
                pose.translation.z += BOX_SIZE.z / 2.0;
                transform.set_if_neq(pose);
            }
        }
    }
}

/// How far the box's lid is open, and how far its tape is.
#[cfg(test)]
pub fn lid_state(app: &mut App, packing_box: Entity) -> Option<(f32, f32)> {
    let mut lids = app.world_mut().query::<(&Lid, &ChildOf)>();
    lids.iter(app.world())
        .find(|(_, parent)| parent.parent() == packing_box)
        .map(|(lid, _)| (lid.open, lid.tape))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        packing::{motion::packed_place, restore_packing_box, test_support::*},
        warehouse::PackingBoxAssets,
    };

    #[test]
    fn the_tape_goes_from_one_end_to_the_other_in_the_end() {
        for part in TapePart::ALL {
            assert_eq!(part.pose(0.0), None);
        }
        assert!(TapePart::Roll.pose(0.5).is_some());
        assert_eq!(TapePart::Roll.pose(1.0), None);
        let strip = TapePart::Strip.pose(1.0).unwrap();
        assert!((strip.scale.x - BOX_SIZE.x).abs() < 1e-5);
        assert!(strip.translation.x.abs() < 1e-5);
        assert!(TapePart::End.pose(1.0).is_some());
    }

    fn taped_messages(app: &App) -> usize {
        app.world().resource::<Messages<BoxTaped>>().len()
    }

    /// Looks at a full box, with a closed lid.
    fn full_box(app: &mut App) -> Entity {
        let packing_box = station_boxes(app)[0];
        fill_basket(app, &[3; 12]);
        look_at_box(app, packing_box);
        press(app, MouseButton::Right);
        step(app, 3 * SECOND);
        release(app, MouseButton::Right);
        packing_box
    }

    #[test]
    fn one_hold_tapes_a_full_box_for_good() {
        let mut app = packing_app();
        let packing_box = full_box(&mut app);
        // The hold that packed the last item didn't go on to tape it.
        assert_eq!(lid_state(&mut app, packing_box), Some((0.0, 0.0)));
        assert!(!contents(&app, packing_box).taped);

        press(&mut app, MouseButton::Right);
        step(&mut app, SECOND / 2);
        assert!(!contents(&app, packing_box).taped);
        let mut messages = 0;
        let mut taped = app.world().resource::<Messages<BoxTaped>>().get_cursor();
        for _ in 0..2 * SECOND {
            step(&mut app, 1);
            messages += taped
                .read(app.world().resource::<Messages<BoxTaped>>())
                .count();
        }
        assert_eq!(messages, 1);
        assert!(contents(&app, packing_box).taped);
        release(&mut app, MouseButton::Right);

        click(&mut app, MouseButton::Left);
        click(&mut app, MouseButton::Right);
        step(&mut app, SECOND);
        assert_eq!(contents(&app, packing_box).items.len(), 12);
        assert_eq!(lid_state(&mut app, packing_box), Some((0.0, 1.0)));
    }

    #[test]
    fn a_short_hold_or_looking_away_tapes_nothing() {
        let mut app = packing_app();
        let packing_box = full_box(&mut app);
        let other = station_boxes(&mut app)[1];
        press(&mut app, MouseButton::Right);
        step(&mut app, SECOND / 2);
        release(&mut app, MouseButton::Right);
        step(&mut app, SECOND);
        assert_eq!(lid_state(&mut app, packing_box), Some((0.0, 0.0)));

        press(&mut app, MouseButton::Right);
        step(&mut app, SECOND / 2);
        look_at_box(&mut app, other);
        step(&mut app, 2 * SECOND);
        assert!(!contents(&app, packing_box).taped);
        assert_eq!(taped_messages(&app), 0);
    }

    #[test]
    fn a_partly_filled_box_cannot_be_taped() {
        let mut app = packing_app();
        let packing_box = station_boxes(&mut app)[0];
        fill_basket(&mut app, &[3; 11]);
        look_at_box(&mut app, packing_box);
        for _ in 0..2 {
            press(&mut app, MouseButton::Right);
            step(&mut app, 3 * SECOND);
            release(&mut app, MouseButton::Right);
        }
        assert_eq!(contents(&app, packing_box).items.len(), 11);
        assert!(!contents(&app, packing_box).taped);
        assert_eq!(lid_state(&mut app, packing_box), None);
    }

    #[test]
    fn the_lid_opens_for_an_item_that_is_taken_out() {
        let mut app = packing_app();
        let packing_box = full_box(&mut app);
        click(&mut app, MouseButton::Left);
        step(&mut app, SECOND);
        assert_eq!(contents(&app, packing_box).items.len(), 11);
        assert_eq!(lid_state(&mut app, packing_box), None);

        click(&mut app, MouseButton::Right);
        step(&mut app, 2 * SECOND);
        assert!(contents(&app, packing_box).is_full());
        assert_eq!(lid_state(&mut app, packing_box), Some((0.0, 0.0)));
    }

    #[test]
    fn a_box_that_returns_from_a_save_is_as_it_was() {
        let mut app = packing_app_without_boxes();
        let mut restore = |count: usize, taped| {
            let items: Vec<Entity> = (0..count)
                .map(|_| spawn_test_item(&mut app, 3, Transform::default()))
                .collect();
            let world = app.world_mut();
            let packing_box = world.resource_scope(|world, assets: Mut<PackingBoxAssets>| {
                let at = Transform::from_xyz(3.0 * count as f32, 1.0, 5.0);
                let kind = Some(ItemKind(3));
                restore_packing_box(&mut world.commands(), &assets, at, kind, &items, taped)
            });
            world.flush();
            (packing_box, items)
        };
        let (empty, _) = restore(0, false);
        let (partial, some_items) = restore(5, false);
        let (full, _) = restore(12, false);
        let (taped, items) = restore(12, true);
        let mut packed = app.world().resource::<Messages<ItemPacked>>().get_cursor();
        step(&mut app, 1);

        assert_eq!(contents(&app, empty).kind, None);
        assert_eq!(contents(&app, partial).items, some_items);
        assert_eq!(contents(&app, partial).kind, Some(ItemKind(3)));
        assert_eq!(lid_state(&mut app, partial), None);
        assert_eq!(lid_state(&mut app, full), Some((0.0, 0.0)));
        assert_eq!(lid_state(&mut app, taped), Some((0.0, 1.0)));
        assert!(contents(&app, taped).taped);
        assert_eq!(packed_count(&app), 29);
        for (index, &item) in items.iter().enumerate() {
            let place = *app.world().get::<Transform>(item).unwrap();
            let goal = packed_place(ItemKind(3), index);
            assert!(place.translation.distance(goal.translation) < 1e-4);
            assert_eq!(app.world().get::<Packed>(item).unwrap().packing_box, taped);
        }
        step(&mut app, 2 * SECOND);
        assert_eq!(taped_messages(&app), 0);
        assert_eq!(
            packed
                .read(app.world().resource::<Messages<ItemPacked>>())
                .count(),
            0
        );
    }
}
