//! Saving and loading the game state as a small JSON file in the user's Documents folder:
//! Windows: C:\Users\<name>\Documents\Blackjack\save.json
//! Linux:   ~/Documents/Blackjack/save.json (or the localized folder, e.g. ~/Dokumente)

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

const FOLDER: &str = "Blackjack";
const FILE: &str = "save.json";

/// Version of the save format. Raise it when the format changes,
/// so a newer game can still read (and convert) older saves.
pub const VERSION: u32 = 1;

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
}

/// Where the save file lives. Falls back to the home folder, then to the current folder.
pub fn path() -> PathBuf {
    let documents = dirs::document_dir()
        .or_else(|| dirs::home_dir().map(|home| home.join("Documents")))
        .unwrap_or_else(|| PathBuf::from("."));
    documents.join(FOLDER).join(FILE)
}

/// Loads the save, or None when there is none or it can't be read.
pub fn load() -> Option<SaveData> {
    load_from(&path())
}

/// Writes the save; the folder is created when needed.
pub fn store(data: &SaveData) -> io::Result<()> {
    store_to(&path(), data)
}

/// Deletes the save (game over). A missing file is fine.
pub fn delete() {
    let _ = fs::remove_file(path());
}

fn load_from(path: &Path) -> Option<SaveData> {
    let text = fs::read_to_string(path).ok()?;
    let data: SaveData = serde_json::from_str(&text).ok()?;
    // A save without chips is no game to continue.
    if data.chips == 0 {
        return None;
    }
    Some(data)
}

fn store_to(path: &Path, data: &SaveData) -> io::Result<()> {
    if let Some(folder) = path.parent() {
        fs::create_dir_all(folder)?;
    }
    let text = serde_json::to_string_pretty(data).map_err(io::Error::other)?;
    // Write to a temporary file first and then rename it, so closing the window
    // in the middle of saving never leaves a broken save behind.
    let temp = path.with_extension("json.tmp");
    fs::write(&temp, text)?;
    fs::rename(&temp, path)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A fresh folder in the system's temp folder for one test.
    fn temp_path(test: &str) -> PathBuf {
        let folder = std::env::temp_dir().join(format!("blackjack-test-{}-{}", test, std::process::id()));
        let _ = fs::remove_dir_all(&folder);
        folder.join(FILE)
    }

    fn sample() -> SaveData {
        SaveData {
            version: VERSION,
            name: "Flo".to_string(),
            chips: 2340,
            table: 2,
            highest_table: 2,
        }
    }

    #[test]
    fn store_and_load_again() {
        let path = temp_path("roundtrip");
        store_to(&path, &sample()).unwrap();
        assert_eq!(load_from(&path), Some(sample()));
        fs::remove_dir_all(path.parent().unwrap()).unwrap();
    }

    #[test]
    fn missing_or_broken_file_is_no_save() {
        let path = temp_path("broken");
        assert_eq!(load_from(&path), None);

        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(&path, "this is not json").unwrap();
        assert_eq!(load_from(&path), None);
        fs::remove_dir_all(path.parent().unwrap()).unwrap();
    }

    #[test]
    fn old_save_without_version_still_loads() {
        let path = temp_path("oldformat");
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(&path, r#"{"name":"Flo","chips":2340,"table":2,"highest_table":2}"#).unwrap();
        let data = load_from(&path).unwrap();
        assert_eq!(data.version, 0);
        assert_eq!(data.chips, 2340);
        fs::remove_dir_all(path.parent().unwrap()).unwrap();
    }

    #[test]
    fn save_without_chips_is_no_save() {
        let path = temp_path("nochips");
        let mut data = sample();
        data.chips = 0;
        store_to(&path, &data).unwrap();
        assert_eq!(load_from(&path), None);
        fs::remove_dir_all(path.parent().unwrap()).unwrap();
    }
}
