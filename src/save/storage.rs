//! The save file on disk.

use std::{
    fs::{self, File},
    io::{self, ErrorKind, Write},
    path::{Path, PathBuf},
};

use bevy::prelude::*;

use super::format::SavedGame;

pub const FILE_NAME: &str = "save.json";
const TEMPORARY_NAME: &str = "save.json.tmp";

#[derive(Resource)]
pub struct SaveFile {
    /// `None` where games can't be saved.
    folder: Option<PathBuf>,
    /// The file couldn't be read, and is still in the way of a new one.
    is_damaged: bool,
}

impl SaveFile {
    pub fn new(folder: Option<PathBuf>) -> Self {
        Self {
            folder,
            is_damaged: false,
        }
    }

    /// `None` if nothing was saved yet.
    pub fn read(&mut self) -> Result<Option<SavedGame>, String> {
        let Some(folder) = &self.folder else {
            return Ok(None);
        };
        let saved = match fs::read(folder.join(FILE_NAME)) {
            Ok(json) => SavedGame::from_json(&json),
            Err(error) if error.kind() == ErrorKind::NotFound => return Ok(None),
            Err(error) => Err(error.to_string()),
        };
        self.is_damaged = saved.is_err();
        saved.map(Some)
    }

    /// Renames a damaged file, so that a new game doesn't replace it.
    pub fn set_aside(&mut self) {
        let Some(folder) = self.folder.as_ref().filter(|_| self.is_damaged) else {
            return;
        };
        let backup = free_backup_path(folder);
        match fs::rename(folder.join(FILE_NAME), &backup) {
            Ok(()) => {
                warn!("The damaged save is kept as {}", backup.display());
                self.is_damaged = false;
            }
            Err(error) if error.kind() == ErrorKind::NotFound => self.is_damaged = false,
            Err(error) => error!("The damaged save couldn't be renamed: {error}"),
        }
    }

    /// Replaces the file. If anything goes wrong on the way, the old one is
    /// still there.
    pub fn write(&mut self, saved: &SavedGame) -> Result<(), String> {
        // Perhaps it was only in use the first time.
        self.set_aside();
        let Some(folder) = &self.folder else {
            return Ok(());
        };
        if self.is_damaged {
            return Err("the damaged save is still in the way".into());
        }
        let json = saved.to_json()?;
        replace(folder, json.as_bytes()).map_err(|error| error.to_string())
    }
}

fn replace(folder: &Path, content: &[u8]) -> io::Result<()> {
    fs::create_dir_all(folder)?;
    let temporary = folder.join(TEMPORARY_NAME);
    let mut file = File::create(&temporary)?;
    file.write_all(content)?;
    // Otherwise the new name could reach the disk before the content does.
    file.sync_all()?;
    drop(file);
    fs::rename(temporary, folder.join(FILE_NAME))
}

fn free_backup_path(folder: &Path) -> PathBuf {
    (1..)
        .map(|number: u32| folder.join(format!("save-damaged-{number}.json")))
        .find(|path| !path.exists())
        .expect("there are enough numbers")
}
