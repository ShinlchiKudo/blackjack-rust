//! The loading screen: a small window with a golden bar while the cards and chips are loaded.

use loadoutlab_engine::glam::Vec2;
use loadoutlab_engine::{Bar, LoadingScreen};

use crate::assets;

/// The picture, in the `assets` folder.
const PICTURE: &str = "intro/loading.png";

/// How many textures the game makes until it can start: cards, chips, furniture, room, dealer,
/// sign, buttons, titles, and the background of NVIDIA's part. The bar counts them. With a wrong number the game
/// still works, but the bar jumps at the end or is full too early.
const TEXTURES: u32 = if cfg!(feature = "dlss") { 150 } else { 149 };

/// The bar on the leather at the lower edge of the picture.
const BAR: Bar = Bar {
    center: Vec2::new(960.0, 1016.0),
    size: Vec2::new(1080.0, 26.0),
    rim: 3.0,
    rim_color: [176, 128, 52],
    empty: [22, 14, 9],
    full: [[255, 224, 138], [190, 128, 38]],
};

/// What the player sees until the game is loaded.
pub fn screen() -> LoadingScreen {
    LoadingScreen {
        picture: assets::path(PICTURE),
        bar: BAR,
        textures: TEXTURES,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_picture_is_there_and_has_the_shape_of_the_window() {
        let file = std::fs::read(assets::path(PICTURE)).expect("the picture");
        // Width and height stand at a fixed place in every PNG file.
        let number = |at: usize| u32::from_be_bytes(file[at..at + 4].try_into().unwrap());
        assert_eq!(number(16) * 9, number(20) * 16);
    }
}
