//! Saving and loading as small JSON files in the user's Documents folder:
//! Windows: C:\Users\<name>\Documents\Blackjack\
//! Linux:   ~/Documents/Blackjack/ (or the localized folder, e.g. ~/Dokumente)
//!
//! - `save.json`: the running game (deleted at game over)
//! - `stats.json`: the all-time statistics (never deleted)

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};

use crate::stats::Stats;

const FOLDER: &str = "Blackjack";
const SAVE_FILE: &str = "save.json";
const STATS_FILE: &str = "stats.json";

/// Version of the file formats. Raise it when a format changes,
/// so a newer game can still read (and convert) older files.
/// 1: name, chips, tables. 2: + statistics of the running game.
pub const VERSION: u32 = 2;

/// Everything the game keeps between two starts.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SaveData {
    /// Format version; saves from before this field load as 0.
    #[serde(default)]
    pub version: u32,
    pub name: String,
    pub chips: u32,
    /// The table the player sits at.
    pub table: u32,
    /// The highest opened table.
    pub highest_table: u32,
    /// Statistics of this game; older saves start with empty ones.
    #[serde(default)]
    pub stats: Stats,
}

/// The all-time statistics file.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
struct AllTimeFile {
    #[serde(default)]
    version: u32,
    #[serde(default)]
    stats: Stats,
}

/// The game's folder. Falls back to the home folder, then to the current folder.
fn folder() -> PathBuf {
    let documents = dirs::document_dir()
        .or_else(|| dirs::home_dir().map(|home| home.join("Documents")))
        .unwrap_or_else(|| PathBuf::from("."));
    documents.join(FOLDER)
}

/// Where the save file lives.
pub fn path() -> PathBuf {
    folder().join(SAVE_FILE)
}

/// Loads the save, or None when there is none or it can't be read.
pub fn load() -> Option<SaveData> {
    load_save_from(&path())
}

/// Writes the save; the folder is created when needed.
pub fn store(data: &SaveData) -> io::Result<()> {
    write_json(&path(), data)
}

/// Deletes the save (game over). A missing file is fine. The all-time statistics stay.
pub fn delete() {
    let _ = fs::remove_file(path());
}

/// Loads the all-time statistics; empty ones when there are none yet or the file is broken.
pub fn load_all_time() -> Stats {
    read_json::<AllTimeFile>(&folder().join(STATS_FILE))
        .map(|file| file.stats)
        .unwrap_or_default()
}

/// Writes the all-time statistics.
pub fn store_all_time(stats: &Stats) -> io::Result<()> {
    let file = AllTimeFile {
        version: VERSION,
        stats: stats.clone(),
    };
    write_json(&folder().join(STATS_FILE), &file)
}

fn load_save_from(path: &Path) -> Option<SaveData> {
    let data: SaveData = read_json(path)?;
    // A save without chips is no game to continue.
    if data.chips == 0 {
        return None;
    }
    Some(data)
}

fn read_json<T: DeserializeOwned>(path: &Path) -> Option<T> {
    let text = fs::read_to_string(path).ok()?;
    serde_json::from_str(&text).ok()
}

fn write_json<T: Serialize>(path: &Path, value: &T) -> io::Result<()> {
    if let Some(folder) = path.parent() {
        fs::create_dir_all(folder)?;
    }
    let text = serde_json::to_string_pretty(value).map_err(io::Error::other)?;
    // Write to a temporary file first and then rename it, so closing the window
    // in the middle of saving never leaves a broken file behind.
    let temp = path.with_extension("json.tmp");
    fs::write(&temp, text)?;
    fs::rename(&temp, path)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A fresh folder in the system's temp folder for one test.
    fn temp_path(test: &str, file: &str) -> PathBuf {
        let folder = std::env::temp_dir().join(format!("blackjack-test-{}-{}", test, std::process::id()));
        let _ = fs::remove_dir_all(&folder);
        folder.join(file)
    }

    fn sample() -> SaveData {
        let mut stats = Stats::starting(1000, 1);
        stats.record_round(100);
        SaveData {
            version: VERSION,
            name: "Flo".to_string(),
            chips: 2340,
            table: 2,
            highest_table: 2,
            stats,
        }
    }

    #[test]
    fn store_and_load_again() {
        let path = temp_path("roundtrip", SAVE_FILE);
        write_json(&path, &sample()).unwrap();
        assert_eq!(load_save_from(&path), Some(sample()));
        fs::remove_dir_all(path.parent().unwrap()).unwrap();
    }

    #[test]
    fn missing_or_broken_file_is_no_save() {
        let path = temp_path("broken", SAVE_FILE);
        assert_eq!(load_save_from(&path), None);

        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(&path, "this is not json").unwrap();
        assert_eq!(load_save_from(&path), None);
        fs::remove_dir_all(path.parent().unwrap()).unwrap();
    }

    #[test]
    fn old_saves_still_load() {
        let path = temp_path("oldformat", SAVE_FILE);
        fs::create_dir_all(path.parent().unwrap()).unwrap();

        // Version 0: no version field
        fs::write(&path, r#"{"name":"Flo","chips":2340,"table":2,"highest_table":2}"#).unwrap();
        let data = load_save_from(&path).unwrap();
        assert_eq!((data.version, data.chips), (0, 2340));

        // Version 1: no statistics yet
        fs::write(&path, r#"{"version":1,"name":"Flo","chips":500,"table":1,"highest_table":2}"#).unwrap();
        let data = load_save_from(&path).unwrap();
        assert_eq!((data.version, data.stats.rounds), (1, 0));
        fs::remove_dir_all(path.parent().unwrap()).unwrap();
    }

    #[test]
    fn save_without_chips_is_no_save() {
        let path = temp_path("nochips", SAVE_FILE);
        let mut data = sample();
        data.chips = 0;
        write_json(&path, &data).unwrap();
        assert_eq!(load_save_from(&path), None);
        fs::remove_dir_all(path.parent().unwrap()).unwrap();
    }

    #[test]
    fn all_time_file_store_and_load() {
        let path = temp_path("alltime", STATS_FILE);
        let file = AllTimeFile {
            version: VERSION,
            stats: sample().stats,
        };
        write_json(&path, &file).unwrap();
        assert_eq!(read_json::<AllTimeFile>(&path), Some(file));
        fs::remove_dir_all(path.parent().unwrap()).unwrap();
    }
}
