//! The room, its shelves, the packing station and the shop counter.
//!
//! Every slot and spot is a root entity whose [`Transform`] is where a box
//! goes: the middle of the box's underside, with its front towards +Z.

mod layout;
mod lettering;
mod props;
mod room;
mod shop_counter;
mod station;

use bevy::prelude::*;

use crate::core::PackingStation;

pub struct WarehousePlugin;

impl Plugin for WarehousePlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<props::PropMaterials>()
            .add_systems(
                Startup,
                (
                    room::spawn_room,
                    station::spawn_station,
                    station::spawn_pallet,
                    shop_counter::spawn_shop_counter,
                ),
            )
            .add_systems(
                Update,
                station::resize_station.run_if(resource_changed::<PackingStation>),
            );
    }
}
