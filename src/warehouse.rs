//! The room, its shelves, the packing station and the shop counter.
//!
//! Every slot and spot is a root entity whose [`Transform`] is where a box
//! goes: the middle of the box's underside, with its front towards +Z.

mod layout;
mod lettering;
mod packing_box;
mod props;
mod room;
mod shelves;
mod shop_counter;
mod station;

use bevy::prelude::*;

use crate::core::{OpenFloor, PackingStation};

// For the packing and shelving areas.
#[allow(unused_imports)]
pub use layout::BOX_SIZE;
#[allow(unused_imports)]
pub use packing_box::{
    COMPARTMENT_SIZE, PackingBoxAssets, compartment_position, spawn_packing_box,
};

pub struct WarehousePlugin;

impl Plugin for WarehousePlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<props::PropMaterials>()
            .init_resource::<PackingBoxAssets>()
            .insert_resource(OpenFloor {
                areas: layout::open_areas(),
            })
            .add_systems(
                Startup,
                (
                    room::spawn_room,
                    station::spawn_station,
                    station::spawn_pallet,
                    shop_counter::spawn_shop_counter,
                    shelves::spawn_shelves,
                ),
            )
            .add_systems(
                Update,
                station::resize_station.run_if(resource_changed::<PackingStation>),
            );
    }
}
