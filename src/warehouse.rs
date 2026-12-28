//! The room, its shelves, the packing station and the shop counter.

mod layout;
mod props;
mod room;

use bevy::prelude::*;

pub struct WarehousePlugin;

impl Plugin for WarehousePlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<props::PropMaterials>()
            .add_systems(Startup, room::spawn_room);
    }
}
