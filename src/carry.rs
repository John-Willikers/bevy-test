//! Picking up items and carrying them in the basket.

mod targeting;

use bevy::prelude::*;

pub struct CarryPlugin;

impl Plugin for CarryPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins(targeting::TargetingPlugin);
    }
}

#[cfg(test)]
mod test_support {
    use std::time::Duration;

    use avian3d::prelude::*;
    use bevy::{input::mouse::AccumulatedMouseScroll, prelude::*, time::TimeUpdateStrategy};

    use super::CarryPlugin;
    use crate::{
        core::{CorePlugin, ItemKind, PlayerCamera},
        models::{ItemAssets, ModelsPlugin, spawn_item},
    };

    pub const EYE_HEIGHT: f32 = 1.6;

    /// The basket and physics without rendering: a floor, and a camera that
    /// looks along -Z. Tests set the input resources themselves.
    pub fn test_app() -> App {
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
        .init_resource::<AccumulatedMouseScroll>()
        .add_plugins((
            PhysicsPlugins::default(),
            CorePlugin,
            ModelsPlugin,
            CarryPlugin,
        ))
        .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_secs_f64(
            1.0 / 64.0,
        )));
        app.finish();
        app.cleanup();

        app.world_mut().spawn((
            RigidBody::Static,
            Collider::cuboid(100.0, 1.0, 100.0),
            Transform::from_xyz(0.0, -0.5, 0.0),
        ));
        app.world_mut().spawn((
            PlayerCamera,
            Projection::default(),
            Transform::from_xyz(0.0, EYE_HEIGHT, 0.0),
        ));
        app.update();
        app
    }

    pub fn spawn_test_item(app: &mut App, kind: u8, transform: Transform) -> Entity {
        let world = app.world_mut();
        let item = world.resource_scope(|world, assets: Mut<ItemAssets>| {
            spawn_item(&mut world.commands(), &assets, ItemKind(kind), transform)
        });
        world.flush();
        item
    }

    /// An item that hangs in the air.
    pub fn spawn_still_item(app: &mut App, kind: u8, transform: Transform) -> Entity {
        let item = spawn_test_item(app, kind, transform);
        app.world_mut().entity_mut(item).insert(GravityScale(0.0));
        item
    }
}
