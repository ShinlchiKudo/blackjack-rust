//! Where the game finds its files: the card images, the font and the texts.

use std::env;
use std::path::PathBuf;

/// The path of a file in the `assets` folder, for example `path("lang/en.ftl")`.
pub fn path(name: &str) -> PathBuf {
    folder().join(name)
}

/// The `assets` folder: next to the program in the downloaded game, otherwise (with
/// `cargo run`) the one in this repo.
fn folder() -> PathBuf {
    if let Ok(program) = env::current_exe() {
        let next_to_it = program.with_file_name("assets");
        if next_to_it.is_dir() {
            return next_to_it;
        }
    }
    PathBuf::from(concat!(env!("CARGO_MANIFEST_DIR"), "/assets"))
}
