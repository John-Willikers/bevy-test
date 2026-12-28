//! Shows the carried items at the bottom of the view.
//!
//! The view hangs so close to the camera that it doesn't reach into walls and
//! shelves. Sizes in it are in units of half the height of the screen.

use bevy::{
    camera::visibility::{NoFrustumCulling, VisibilitySystems},
    light::NotShadowCaster,
    prelude::*,
};

use crate::{
    core::*,
    models::{Part, PartShape, build_mesh},
};

/// Metres from the camera to the front of the basket; everything scales with
/// it. The far side has to stay within the 0.3 m that the player keeps from
/// walls, and the near side beyond the camera's near plane at 0.1 m.
const DISTANCE: f32 = 0.18;
/// How far the basket's front is below the middle of the screen, in view units.
const DROP: f32 = 0.97;
/// How far the basket leans towards the player.
const TILT: f32 = 0.45;
/// The width the items may take up, in view units. Leaves room for the panel in
/// the corner of the screen.
const WIDTH: f32 = 1.52;
/// The widest an item's place gets.
const MAX_CELL: f32 = 0.24;
/// How far the selected item is lifted, relative to its place.
const SELECTED_LIFT: f32 = 0.6;
const SELECTED_SCALE: f32 = 1.2;
/// Seconds an item takes to reach the basket.
const FLIGHT_TIME: f32 = 0.35;
/// How high the flight curves above a straight line, in metres.
const FLIGHT_ARC: f32 = 0.25;
/// How fast items move to their places in the basket.
const SETTLE_RATE: f32 = 14.0;

/// Seconds a shake lasts, how far it goes in view units, and its speed.
const SHAKE_TIME: f32 = 0.35;
const SHAKE_WIDTH: f32 = 0.05;
const SHAKE_SPEED: f32 = 45.0;

/// The small shake of a basket that is full.
#[derive(Resource, Default)]
pub struct BasketShake {
    remaining: f32,
}

impl BasketShake {
    pub fn start(&mut self) {
        self.remaining = SHAKE_TIME;
    }

    #[cfg(test)]
    pub fn is_shaking(&self) -> bool {
        self.remaining > 0.0
    }

    /// Moves it on, and returns how far the basket is to the side.
    fn advance(&mut self, seconds: f32) -> f32 {
        self.remaining = (self.remaining - seconds).max(0.0);
        let strength = self.remaining / SHAKE_TIME;
        SHAKE_WIDTH * strength * (SHAKE_SPEED * self.remaining).sin()
    }
}

pub struct BasketViewPlugin;

impl Plugin for BasketViewPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<BasketShake>()
            .add_systems(Startup, spawn_basket)
            .add_systems(
                PostUpdate,
                (fit_basket_to_capacity, move_view, show_or_hide)
                    .chain()
                    .before(TransformSystems::Propagate)
                    .before(VisibilitySystems::VisibilityPropagate),
            )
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
        .try_remove::<(Held, NotShadowCaster)>()
        .try_insert(Visibility::Inherited);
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
    fn of(basket: &Basket) -> Self {
        Self::new(basket.capacity.max(basket.items.len()))
    }

    fn new(capacity: usize) -> Self {
        let rows = if capacity <= 12 { 2 } else { 3 };
        let columns = capacity.div_ceil(rows).max(1);
        Self {
            columns,
            rows,
            cell: (WIDTH / columns as f32).min(MAX_CELL),
        }
    }

    /// The middle of the basket's floor. The front is always at 0, so a deeper
    /// basket reaches further away instead of off the screen.
    fn middle(&self) -> Vec3 {
        Vec3::NEG_Z * (self.rows as f32 * self.cell / 2.0)
    }

    /// The middle of the bottom of a place.
    fn position(&self, index: usize) -> Vec3 {
        let column = (index % self.columns) as f32 - (self.columns - 1) as f32 / 2.0;
        let row = (index / self.columns) as f32 - (self.rows - 1) as f32 / 2.0;
        Vec3::new(column, 0.0, -row) * self.cell + self.middle()
    }

    /// The item stands in its place, sized to fill it. The selected one is
    /// lifted out a little.
    fn place(&self, index: usize, item: ItemKind, selected: bool) -> Transform {
        let size = item.def().size;
        let scale = (0.86 / size.x.max(size.z)).min(1.15 / size.y) * self.cell;
        let mut place = self.position(index) + Vec3::Y * size.y * scale / 2.0;
        if selected {
            place += Vec3::new(0.0, SELECTED_LIFT, SELECTED_LIFT / 2.0) * self.cell;
        }
        Transform::from_translation(place).with_scale(Vec3::splat(if selected {
            scale * SELECTED_SCALE
        } else {
            scale
        }))
    }

    /// A woven basket around the places, with its floor at height 0.
    fn basket_mesh(&self) -> Mesh {
        const RAILS: usize = 3;
        let wicker = Color::srgb(0.80, 0.60, 0.38);
        let dark_wicker = Color::srgb(0.66, 0.46, 0.28);
        let rim = Color::srgb(0.95, 0.66, 0.55);

        let thickness = 0.022;
        let width = self.columns as f32 * self.cell + 0.06;
        let depth = self.rows as f32 * self.cell + 0.06;
        let height = 0.5 * self.cell;
        let bar = |size: Vec3, color, x, y, z| {
            let radius = 0.4 * size.min_element();
            Part::new(PartShape::RoundedCuboid { radius }, size, color).at(x, y, z)
        };

        let mut parts = vec![bar(
            Vec3::new(width, thickness, depth),
            dark_wicker,
            0.0,
            -thickness / 2.0,
            0.0,
        )];
        for side in [-0.5, 0.5] {
            // Rails around, with a thick coloured one at the top.
            for rail in 0..=RAILS {
                let top = rail == RAILS;
                let thickness = if top { 1.6 * thickness } else { thickness };
                let rail_height = if top {
                    thickness
                } else {
                    0.75 * height / RAILS as f32
                };
                let color = if top { rim } else { wicker };
                let y = height * (rail as f32 + 0.5) / RAILS as f32;
                parts.push(bar(
                    Vec3::new(width + thickness, rail_height, thickness),
                    color,
                    0.0,
                    y,
                    side * depth,
                ));
                parts.push(bar(
                    Vec3::new(thickness, rail_height, depth + thickness),
                    color,
                    side * width,
                    y,
                    0.0,
                ));
            }
            // Posts, one between each two places.
            let post = Vec3::new(1.4 * thickness, height, 1.4 * thickness);
            for column in 0..=self.columns {
                let x = (column as f32 / self.columns as f32 - 0.5) * width;
                parts.push(bar(post, dark_wicker, x, height / 2.0, side * depth));
            }
            for row in 1..self.rows {
                let z = (row as f32 / self.rows as f32 - 0.5) * depth;
                parts.push(bar(post, dark_wicker, side * width, height / 2.0, z));
            }
            // A handle on the short side.
            parts.push(
                Part::new(
                    PartShape::Torus,
                    Vec3::new(0.5 * depth, 0.04, 0.4 * depth),
                    rim,
                )
                .at(side * (width + 0.02), height, 0.0)
                .rotated(
                    Quat::from_rotation_z(std::f32::consts::FRAC_PI_2)
                        * Quat::from_rotation_y(std::f32::consts::FRAC_PI_2),
                ),
            );
        }
        build_mesh(&parts).translated_by(self.middle())
    }
}

/// The basket itself, without the items.
#[derive(Component)]
struct BasketModel;

fn spawn_basket(mut commands: Commands, mut materials: ResMut<Assets<StandardMaterial>>) {
    commands.spawn((
        Name::new("Basket"),
        BasketModel,
        Mesh3d::default(),
        MeshMaterial3d(materials.add(StandardMaterial {
            perceptual_roughness: 0.9,
            ..default()
        })),
        Transform::default(),
        Visibility::default(),
        NotShadowCaster,
        NoFrustumCulling,
    ));
}

fn fit_basket_to_capacity(
    basket: Res<Basket>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut model: Single<&mut Mesh3d, With<BasketModel>>,
    mut shown: Local<Option<Layout>>,
) {
    let layout = Layout::of(&basket);
    if *shown != Some(layout) {
        *shown = Some(layout);
        model.0 = meshes.add(layout.basket_mesh());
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
    mut shake: ResMut<BasketShake>,
    camera: Single<(Entity, &Projection), With<PlayerCamera>>,
    mut transforms: ParamSet<(
        TransformHelper,
        Query<(&Item, &mut Held, &mut Transform), With<Carried>>,
        Single<&mut Transform, With<BasketModel>>,
    )>,
) {
    let (camera, projection) = *camera;
    // The camera has moved since its global transform was last updated.
    let Ok(eye) = transforms.p0().compute_global_transform(camera) else {
        return;
    };
    let shift = Transform::from_xyz(shake.advance(time.delta_secs()), 0.0, 0.0);
    let view = view_transform(&eye, projection) * shift;
    let layout = Layout::of(&basket);
    let settle = 1.0 - (-SETTLE_RATE * time.delta_secs()).exp();

    **transforms.p2() = view;
    let mut held = transforms.p1();
    for (index, &entity) in basket.items.iter().enumerate() {
        let Ok((item, mut held, mut transform)) = held.get_mut(entity) else {
            continue;
        };
        let goal = layout.place(index, item.kind, index == basket.selected);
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

/// The basket is out of sight in the menu and while a box is carried.
fn show_or_hide(
    state: Res<State<GameState>>,
    carried_box: Res<CarriedBox>,
    mut shown: Query<&mut Visibility, Or<(With<BasketModel>, With<Carried>)>>,
) {
    let hidden = *state.get() == GameState::Menu || carried_box.0.is_some();
    for mut visibility in &mut shown {
        visibility.set_if_neq(if hidden {
            Visibility::Hidden
        } else {
            Visibility::Inherited
        });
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn items_have_a_place_of_their_own_at_any_capacity() {
        for capacity in STARTING_BASKET_CAPACITY..=24 {
            let layout = Layout::new(capacity);
            assert!(layout.columns as f32 * layout.cell <= WIDTH + 1e-4);
            for index in 0..capacity {
                let position = layout.position(index);
                for other in 0..index {
                    let gap = position.distance(layout.position(other));
                    assert!(gap > 0.99 * layout.cell, "{index} is on {other}");
                }
                for kind in ItemKind::all() {
                    let place = layout.place(index, kind, false);
                    let size = kind.def().size * place.scale;
                    assert!(size.x.max(size.z) < layout.cell, "{}", kind.name());
                    // On the floor of the basket.
                    assert!((place.translation.y - size.y / 2.0).abs() < 1e-4);
                }
            }
        }
    }

    /// At the player's field of view, on a wide and a narrow window.
    #[test]
    fn the_view_fits_between_the_near_plane_and_a_wall() {
        for aspect_ratio in [16.0 / 9.0, 1.0] {
            let projection = Projection::Perspective(PerspectiveProjection {
                fov: 65f32.to_radians(),
                aspect_ratio,
                ..default()
            });
            let view = view_transform(&GlobalTransform::IDENTITY, &projection);
            for capacity in [12, 18, 24] {
                let layout = Layout::new(capacity);
                let depth = layout.rows as f32 * layout.cell + 0.1;
                // From the outside of the front to the back, and as high as
                // the selected item reaches.
                for (y, z) in [(0.0, 0.05), (2.0, 0.05), (0.0, -depth), (2.0, -depth)] {
                    let corner = view * Vec3::new(0.0, y * layout.cell, z);
                    assert!((-0.29..-0.11).contains(&corner.z), "{corner}");
                }
            }
        }
    }
}
