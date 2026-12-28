//! Saving the game and continuing it later.
//!
//! The game is saved every minute, on pause, after a purchase and on exit, to
//! one file in the user's data folder. The environment variable
//! `WAREHOUSE_SAVE_FOLDER` chooses another folder.

// Systems ask for everything they need as parameters.
#![allow(clippy::too_many_arguments, clippy::type_complexity)]

mod format;
mod loading;
mod saving;
mod storage;
#[cfg(test)]
mod tests;

use std::path::PathBuf;

use bevy::prelude::*;

use crate::core::SaveStatus;
use format::SavedGame;
use storage::SaveFile;

const FOLDER_VARIABLE: &str = "WAREHOUSE_SAVE_FOLDER";
const FOLDER_NAME: &str = "Warehouse Tidy-Up";

pub struct SavePlugin {
    /// `None` if the system has no place for user data, as on the web. The
    /// game isn't saved then.
    folder: Option<PathBuf>,
}

impl Default for SavePlugin {
    fn default() -> Self {
        let chosen = std::env::var_os(FOLDER_VARIABLE).filter(|it| !it.is_empty());
        let folder = chosen.map(PathBuf::from).or_else(|| {
            bevy::platform::dirs::preferences_dir().map(|folder| folder.join(FOLDER_NAME))
        });
        Self { folder }
    }
}

impl Plugin for SavePlugin {
    fn build(&self, app: &mut App) {
        let mut file = SaveFile::new(self.folder.clone());
        // The main menu needs to know right from the first frame.
        let status = match file.read() {
            Ok(None) => SaveStatus::None,
            Ok(Some(saved)) => {
                app.insert_resource(LoadedGame(saved));
                SaveStatus::Ready
            }
            Err(error) => {
                error!("The saved game can't be used: {error}");
                file.set_aside();
                SaveStatus::Damaged
            }
        };
        app.insert_resource(status)
            .insert_resource(file)
            .add_plugins((saving::plugin, loading::plugin));
    }
}

/// A place out of the room for lost items. The spawning area finds everything
/// that leaves the room and puts it back on the floor.
const LOST: Vec3 = Vec3::new(0.0, -4.0, 0.0);

/// The game from the save file, until it is continued.
#[derive(Resource)]
struct LoadedGame(SavedGame);

/// The player has closed the win screen. Until then, it returns.
#[derive(Resource, Default)]
struct Celebrated(bool);
