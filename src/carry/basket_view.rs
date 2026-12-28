//! Shows the carried items at the bottom of the view.
//!
//! The view hangs close in front of the camera, so it doesn't reach into walls
//! and shelves. Sizes in it are in units of half the height of the screen.

use bevy::{light::NotShadowCaster, prelude::*};

use crate::core::*;

/// Metres from the camera.
const DISTANCE: f32 = 0.4;
/// How far below the middle of the screen, in view units.
const DROP: f32 = 0.86;
/// How far the basket leans towards the player.
const TILT: f32 = 0.45;
/// The width the items may take up, in view units.
const WIDTH: f32 = 1.7;
/// The widest an item's place gets.
const MAX_CELL: f32 = 0.24;
/// Seconds an item takes to reach the basket.
const FLIGHT_TIME: f32 = 0.35;
/// How high the flight curves above a straight line, in metres.
const FLIGHT_ARC: f32 = 0.25;
/// How fast items move to their places in the basket.
const SETTLE_RATE: f32 = 14.0;

pub struct BasketViewPlugin;

impl Plugin for BasketViewPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(PostUpdate, move_view.before(TransformSystems::Propagate))
            .add_observer(enter_view)
            .add_observer(leave_view);
    }
}

/// Where a carried item is in the view.
#[derive(Component)]
struct Held {
    /// Where it was picked up, in the world.
    start: Transform,
    /// From 0, when picked up, to 1, in the basket.
    flight: f32,
    /// In the view. `None` until it has a place.
    place: Option<Transform>,
}

fn enter_view(
    carried: On<Add<Carried>>,
    transforms: Query<&GlobalTransform>,
    mut commands: Commands,
) {
    let start = transforms.get(carried.entity).copied().unwrap_or_default();
    commands.entity(carried.entity).insert((
        Held {
            start: start.compute_transform(),
            flight: 0.0,
            place: None,
        },
        NotShadowCaster,
    ));
}

fn leave_view(carried: On<Remove<Carried>>, mut commands: Commands) {
    commands
        .entity(carried.entity)
        .try_remove::<(Held, NotShadowCaster)>();
}

/// The grid of places for a capacity, filled from the front left.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Layout {
    columns: usize,
    rows: usize,
    /// Width and depth of a place, in view units.
    cell: f32,
}

impl Layout {
    fn new(capacity: usize) -> Self {
        let rows = if capacity <= 12 { 2 } else { 3 };
        let columns = capacity.div_ceil(rows).max(1);
        Self {
            columns,
            rows,
            cell: (WIDTH / columns as f32).min(MAX_CELL),
        }
    }

    /// The middle of the bottom of a place.
    fn position(&self, index: usize) -> Vec3 {
        let column = (index % self.columns) as f32 - (self.columns - 1) as f32 / 2.0;
        let row = (index / self.columns) as f32 - (self.rows - 1) as f32 / 2.0;
        Vec3::new(column, 0.0, -row) * self.cell
    }

    /// The item stands in its place, sized to fill it.
    fn place(&self, index: usize, item: ItemKind) -> Transform {
        let size = item.def().size;
        let scale = (0.86 / size.x.max(size.z)).min(1.15 / size.y) * self.cell;
        Transform::from_translation(self.position(index) + Vec3::Y * size.y * scale / 2.0)
            .with_scale(Vec3::splat(scale))
    }
}

/// From view units to the world, for a camera at `eye`.
fn view_transform(eye: &GlobalTransform, projection: &Projection) -> Transform {
    let (fov, aspect) = match projection {
        Projection::Perspective(perspective) => (perspective.fov, perspective.aspect_ratio),
        _ => (std::f32::consts::FRAC_PI_4, 16.0 / 9.0),
    };
    let half_height = DISTANCE * (fov / 2.0).tan();
    // Shrink it on narrow windows, so it stays within the sides.
    let scale = half_height * (aspect / (WIDTH / 2.0 + 0.25)).min(1.0);
    eye.compute_transform()
        * Transform::from_xyz(0.0, -DROP * half_height, -DISTANCE)
            .with_rotation(Quat::from_rotation_x(TILT))
            .with_scale(Vec3::splat(scale))
}

fn move_view(
    time: Res<Time>,
    basket: Res<Basket>,
    camera: Single<(Entity, &Projection), With<PlayerCamera>>,
    mut transforms: ParamSet<(
        TransformHelper,
        Query<(&Item, &mut Held, &mut Transform), With<Carried>>,
    )>,
) {
    let (camera, projection) = *camera;
    // The camera has moved since its global transform was last updated.
    let Ok(eye) = transforms.p0().compute_global_transform(camera) else {
        return;
    };
    let view = view_transform(&eye, projection);
    let layout = Layout::new(basket.capacity.max(basket.items.len()));
    let settle = 1.0 - (-SETTLE_RATE * time.delta_secs()).exp();

    let mut held = transforms.p1();
    for (index, &entity) in basket.items.iter().enumerate() {
        let Ok((item, mut held, mut transform)) = held.get_mut(entity) else {
            continue;
        };
        let goal = layout.place(index, item.kind);
        let place = match held.place {
            Some(place) => mix(&place, &goal, settle),
            None => goal,
        };
        held.place = Some(place);
        let in_basket = view * place;

        held.flight = (held.flight + time.delta_secs() / FLIGHT_TIME).min(1.0);
        *transform = if held.flight < 1.0 {
            let t = EaseFunction::SineInOut.sample_clamped(held.flight);
            let mut on_the_way = mix(&held.start, &in_basket, t);
            on_the_way.translation.y += FLIGHT_ARC * 4.0 * t * (1.0 - t);
            on_the_way
        } else {
            in_basket
        };
    }
}

fn mix(from: &Transform, to: &Transform, t: f32) -> Transform {
    Transform {
        translation: from.translation.lerp(to.translation, t),
        rotation: from.rotation.slerp(to.rotation, t),
        // By ratio, because an item in the world is much larger.
        scale: Vec3::splat(from.scale.x.powf(1.0 - t) * to.scale.x.powf(t)),
    }
}
