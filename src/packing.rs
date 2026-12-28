//! Packing items into boxes at the station and taping them up.

// Systems ask for everything they need as parameters.
#![allow(clippy::too_many_arguments, clippy::type_complexity)]

mod rules;
mod supply;

use bevy::prelude::*;

pub struct PackingPlugin;

impl Plugin for PackingPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins(supply::plugin);
    }
}

#[cfg(test)]
mod test_support {
    use bevy::prelude::*;

    pub use crate::carry::test_support::*;
    use crate::{
        packing::{PackingPlugin, supply::BoxSupply},
        warehouse::WarehousePlugin,
    };

    /// Frames in a second.
    pub const SECOND: usize = 64;

    /// The basket, the warehouse and packing, without rendering.
    pub fn packing_app() -> App {
        test_app_with(|app| {
            app.add_plugins((WarehousePlugin, PackingPlugin));
        })
    }

    pub fn packing_app_without_boxes() -> App {
        test_app_with(|app| {
            app.add_plugins((WarehousePlugin, PackingPlugin))
                .insert_resource(BoxSupply::paused());
        })
    }
}
