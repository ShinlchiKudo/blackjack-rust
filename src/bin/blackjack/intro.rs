//! What comes before the main menu: NVIDIA's part, but only in a game with DLAA and DLSS, and then
//! the Loadout Lab intro. Every key and every click leads on to the next part.

use loadoutlab_engine::glam::Vec2;
use loadoutlab_engine::{Engine, Picture, TextureId};

use crate::assets;

/// The files, in the `assets` folder. NVIDIA's logo comes later (see CONCEPT.md); until then the
/// background is alone.
const BACKGROUND: &str = "intro/nvidia-background.png";
const VIDEO: &str = "intro/loadout-lab.webm";

/// The size of the background in pixels; only its shape counts.
const BACKGROUND_SIZE: Vec2 = Vec2::new(1672.0, 941.0);

/// How long NVIDIA's part takes, and how long it fades in and out of that, in seconds.
const NVIDIA_TIME: f32 = 2.0;
const NVIDIA_FADE: f32 = 0.5;

/// How long the main menu needs to come out of the black after the intro, in seconds.
const MENU_FADE: f32 = 0.6;

/// The way to the main menu, and which part of it is on.
pub enum Intro {
    /// NVIDIA's part with its background, and how long it has been on, in seconds.
    Nvidia { background: TextureId, time: f32 },
    /// The Loadout Lab intro. The engine plays it.
    Video,
    /// Nothing is left.
    Over,
}

impl Intro {
    /// Starts with the first part this game has.
    pub fn start(engine: &mut Engine) -> Intro {
        // Only a game with NVIDIA's technology says so.
        if cfg!(feature = "dlss")
            && let Ok(background) = engine.load_texture(assets::path(BACKGROUND))
        {
            engine.blackout = 1.0;
            return Intro::Nvidia {
                background,
                time: 0.0,
            };
        }
        Intro::play_video(engine)
    }

    /// Starts the video. If that doesn't work, the game does without it.
    fn play_video(engine: &mut Engine) -> Intro {
        engine.blackout = 0.0;
        match engine.play_video(assets::path(VIDEO)) {
            Ok(()) => Intro::Video,
            Err(error) => {
                eprintln!("could not play {VIDEO}: {error}");
                Intro::Over
            }
        }
    }

    /// Lets time pass. Returns true as long as something is on; after that the window is black.
    pub fn update(&mut self, seconds: f32, engine: &mut Engine) -> bool {
        engine.pictures.clear();
        if let Intro::Nvidia { background, time } = self {
            *time += seconds;
            if *time < NVIDIA_TIME {
                engine.blackout = nvidia_blackout(*time);
                engine.pictures.push(filling(engine, *background));
            } else {
                self.skip(engine);
            }
        }
        if matches!(self, Intro::Video) && !engine.video_plays() {
            *self = Intro::Over;
        }
        if matches!(self, Intro::Over) {
            engine.blackout = 1.0;
            return false;
        }
        true
    }

    /// Leads on to the next part.
    pub fn skip(&mut self, engine: &mut Engine) {
        *self = match self {
            Intro::Nvidia { .. } => Intro::play_video(engine),
            Intro::Video | Intro::Over => {
                engine.stop_video();
                Intro::Over
            }
        };
    }
}

/// Lets the main menu come out of the black. Once it is there, this changes nothing anymore.
pub fn fade_in(seconds: f32, engine: &mut Engine) {
    engine.blackout = (engine.blackout - seconds / MENU_FADE).max(0.0);
}

/// How black NVIDIA's part is after this time: it comes out of the black and goes back into it.
fn nvidia_blackout(time: f32) -> f32 {
    let from_the_ends = time.min(NVIDIA_TIME - time);
    (1.0 - from_the_ends / NVIDIA_FADE).clamp(0.0, 1.0)
}

/// The background over the whole window, whatever its shape: what doesn't fit is cut off.
fn filling(engine: &Engine, texture: TextureId) -> Picture {
    let (top_left, bottom_right) = engine.window_corners();
    let window = bottom_right - top_left;
    Picture {
        texture,
        center: (top_left + bottom_right) / 2.0,
        size: BACKGROUND_SIZE * (window / BACKGROUND_SIZE).max_element(),
        color: [1.0; 4],
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_nvidia_part_begins_and_ends_in_black() {
        assert_eq!(nvidia_blackout(0.0), 1.0);
        assert_eq!(nvidia_blackout(NVIDIA_FADE), 0.0);
        assert_eq!(nvidia_blackout(NVIDIA_TIME / 2.0), 0.0);
        assert_eq!(nvidia_blackout(NVIDIA_TIME - NVIDIA_FADE), 0.0);
        assert_eq!(nvidia_blackout(NVIDIA_TIME), 1.0);
        let part = nvidia_blackout(NVIDIA_FADE / 2.0);
        assert!(part > 0.0 && part < 1.0);
    }

    #[test]
    fn the_files_of_the_intro_are_there() {
        for name in [BACKGROUND, VIDEO] {
            assert!(assets::path(name).is_file(), "{name}");
        }
        let file = std::fs::read(assets::path(BACKGROUND)).expect("the background");
        // Width and height stand at a fixed place in every PNG file.
        let number = |at: usize| u32::from_be_bytes(file[at..at + 4].try_into().unwrap());
        let size = Vec2::new(number(16) as f32, number(20) as f32);
        assert_eq!(BACKGROUND_SIZE, size);
    }
}
