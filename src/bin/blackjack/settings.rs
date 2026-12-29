//! The settings of the graphic version. They belong to the computer, not to a saved game, and
//! lie in `settings.toml` next to the save.

use std::io;
use std::path::PathBuf;

use blackjack::save;
use loadoutlab_engine::{
    DlssQuality, Screen, SettingValue, SettingsFile, Smoothing, WindowMode, system_language,
};

use crate::keys::{Command, Keys};

/// The file, in the folder of the save.
const FILE: &str = "settings.toml";

/// The values a slider can have, in percent.
#[derive(Debug, Clone, Copy)]
pub struct Scale {
    /// Its left and its right end.
    pub lowest: u32,
    pub highest: u32,
    /// How far one press of an arrow key moves it.
    step: u32,
}

/// The speeds of the game.
pub const SPEEDS: Scale = Scale {
    lowest: 50,
    highest: 300,
    step: 10,
};

/// How loud the game can be.
pub const VOLUMES: Scale = Scale {
    lowest: 0,
    highest: 100,
    step: 5,
};

impl Scale {
    /// The next value up or down, or None at the end.
    pub fn next(self, value: u32, up: bool) -> Option<u32> {
        // A value between two steps, typed into the file, goes to the next step.
        let next = if up {
            value / self.step * self.step + self.step
        } else {
            value.checked_sub(1)? / self.step * self.step
        };
        self.contains(next).then_some(next)
    }

    /// The value for a place on the slider: 0 is its left end, 1 the right one.
    pub fn at(self, part: f32) -> u32 {
        let (lowest, highest) = (self.lowest as f32, self.highest as f32);
        let value = lowest + (highest - lowest) * part.clamp(0.0, 1.0);
        (value / self.step as f32).round() as u32 * self.step
    }

    /// The place on the slider for this value.
    pub fn part(self, value: u32) -> f32 {
        (value - self.lowest) as f32 / (self.highest - self.lowest) as f32
    }

    /// True for a value between the two ends.
    fn contains(self, value: u32) -> bool {
        (self.lowest..=self.highest).contains(&value)
    }

    /// The value from the file, if it makes sense.
    fn read(self, value: Option<i64>) -> Option<u32> {
        let value = u32::try_from(value?).ok()?;
        self.contains(value).then_some(value)
    }
}

/// The usual resolutions in the shape of a wide screen (16:9), from small to big (4K).
const RESOLUTIONS: [(u32, u32); 7] = [
    (1280, 720),
    (1366, 768),
    (1600, 900),
    (1920, 1080),
    (2560, 1440),
    (3200, 1800),
    (3840, 2160),
];

/// Stands in the file instead of a resolution: the one of the screen.
const OF_THE_SCREEN: &str = "screen";

/// The limits for the frames per second. After the last one comes no limit at all.
const FRAME_RATES: [u32; 4] = [30, 60, 120, 240];

/// Stands in the file instead of a frame rate: as many frames as possible.
const UNLIMITED: &str = "unlimited";

/// The kinds of edge smoothing and how they stand in the file.
const SMOOTHINGS: [(Smoothing, &str); 7] = [
    (Smoothing::Off, "off"),
    (Smoothing::Msaa2, "msaa2"),
    (Smoothing::Msaa4, "msaa4"),
    (Smoothing::Msaa8, "msaa8"),
    (Smoothing::Taa, "taa"),
    (Smoothing::Dlaa, "dlaa"),
    (Smoothing::Dlss, "dlss"),
];

/// The qualities of DLSS and how they stand in the file.
const DLSS_QUALITIES: [(DlssQuality, &str); 3] = [
    (DlssQuality::Performance, "performance"),
    (DlssQuality::Balanced, "balanced"),
    (DlssQuality::Quality, "quality"),
];

/// A language of the game.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Language {
    English,
    German,
}

impl Language {
    /// All of them, in the order of the settings.
    pub const ALL: [Language; 2] = [Language::English, Language::German];

    /// The short name: in the settings file, and of the file with the texts.
    pub fn code(self) -> &'static str {
        match self {
            Language::English => "en",
            Language::German => "de",
        }
    }

    /// Its name in the language itself, so everybody finds their own.
    pub fn name(self) -> &'static str {
        match self {
            Language::English => "English",
            Language::German => "Deutsch",
        }
    }

    /// The other one.
    pub fn other(self) -> Language {
        match self {
            Language::English => Language::German,
            Language::German => Language::English,
        }
    }

    /// The language with this short name.
    fn from_code(code: &str) -> Option<Language> {
        Language::ALL
            .into_iter()
            .find(|language| language.code() == code)
    }
}

/// Everything the player can set.
#[derive(Debug, Clone, PartialEq)]
pub struct Settings {
    pub language: Language,
    /// How fast cards and chips move and how short the pauses are, in percent of normal.
    pub speed: u32,
    /// How loud everything is, in percent.
    pub volume: u32,
    pub fullscreen: bool,
    /// The size of the window; it doesn't count in fullscreen.
    size: (u32, u32),
    /// The resolution in fullscreen; `None` is the one of the screen.
    resolution: Option<(u32, u32)>,
    /// How the edges of cards and chips are smoothed. The graphics card may only be able to do a
    /// weaker kind; then that one counts.
    pub smoothing: Smoothing,
    /// How small Dlss draws the table. It only counts while DLSS is chosen.
    pub dlss_quality: DlssQuality,
    /// Every frame waits for the screen.
    pub vsync: bool,
    /// The most frames per second; `None` is no limit.
    pub frame_rate: Option<u32>,
    pub keys: Keys,
}

impl Settings {
    /// The settings on this computer. Whatever isn't set, or makes no sense, is the default.
    pub fn load() -> Settings {
        let system = system_language();
        Settings::from_file(&SettingsFile::load(path()), system.as_deref())
    }

    /// The settings of a first start on a computer with this language.
    #[cfg(test)]
    pub fn first(system: Option<&str>) -> Settings {
        Settings::from_file(&SettingsFile::default(), system)
    }

    /// Writes them for the next start.
    pub fn store(&self) -> io::Result<()> {
        // What this version doesn't know stays in the file.
        let mut file = SettingsFile::load(path());
        self.write(&mut file);
        file.store(path())
    }

    /// How the window should be.
    pub fn window(&self) -> WindowMode {
        let (width, height) = self.size;
        if self.fullscreen {
            WindowMode::Fullscreen {
                resolution: self.resolution,
            }
        } else {
            WindowMode::Window { width, height }
        }
    }

    /// The speed as a number to multiply the time with: 1.0 is normal.
    pub fn pace(&self) -> f32 {
        self.speed as f32 / 100.0
    }

    /// The volume as the engine wants it: from 0 to 1.
    pub fn loudness(&self) -> f32 {
        self.volume as f32 / 100.0
    }

    /// The next higher or lower limit for the frames per second, or None at the end. No limit
    /// (the inner `None`) comes after the highest one.
    pub fn next_frame_rate(&self, higher: bool) -> Option<Option<u32>> {
        let limits = FRAME_RATES.map(Some).into_iter().chain([None]);
        let limits: Vec<Option<u32>> = limits.collect();
        let now = limits.iter().position(|&limit| limit == self.frame_rate)?;
        let next = if higher { now + 1 } else { now.checked_sub(1)? };
        limits.get(next).copied()
    }

    /// The next stronger or weaker edge smoothing, or None at the end. `possible` are the kinds
    /// this graphics card can do.
    pub fn next_smoothing(&self, stronger: bool, possible: &[Smoothing]) -> Option<Smoothing> {
        let now = self.smoothing.among(possible);
        let mut kinds = possible.iter().copied();
        if stronger {
            kinds.find(|&kind| kind > now)
        } else {
            kinds.rfind(|&kind| kind < now)
        }
    }

    /// The next better or weaker quality of DLSS, or None at the end.
    pub fn next_dlss_quality(&self, better: bool) -> Option<DlssQuality> {
        let all = DlssQuality::ALL;
        let now = all.iter().position(|&quality| quality == self.dlss_quality)?;
        let next = if better { now + 1 } else { now.checked_sub(1)? };
        all.get(next).copied()
    }

    /// The resolution that counts on this screen: the size of the window, or the resolution in
    /// fullscreen.
    pub fn resolution(&self, screen: Option<Screen>) -> (u32, u32) {
        if !self.fullscreen {
            return self.size;
        }
        let possible = self.resolutions(screen);
        self.resolution
            .filter(|chosen| possible.contains(chosen))
            // Otherwise it is the one of the screen: the biggest.
            .or_else(|| possible.last().copied())
            .unwrap_or(RESOLUTIONS[0])
    }

    /// The settings with the next bigger or smaller resolution, or None when this screen has
    /// no other one in that direction.
    pub fn with_next_resolution(&self, bigger: bool, screen: Option<Screen>) -> Option<Settings> {
        let now = self.resolution(screen);
        let mut possible = self.resolutions(screen).into_iter();
        let next = if bigger {
            possible.find(|&other| other > now)?
        } else {
            possible.rfind(|&other| other < now)?
        };
        let mut settings = self.clone();
        if self.fullscreen {
            // The full resolution stays the full one, even if the next screen is another one.
            let full = screen.map(|screen| screen.pixels);
            settings.resolution = (Some(next) != full).then_some(next);
        } else {
            settings.size = next;
        }
        Some(settings)
    }

    /// The resolutions the player can choose from on this screen, from small to big.
    fn resolutions(&self, screen: Option<Screen>) -> Vec<(u32, u32)> {
        let Some(screen) = screen else {
            return RESOLUTIONS.to_vec();
        };
        let smallest = RESOLUTIONS[0];
        let biggest = RESOLUTIONS[RESOLUTIONS.len() - 1];
        let mut possible = RESOLUTIONS.to_vec();
        if self.fullscreen {
            let (width, height) = screen.pixels;
            possible.retain(|size| size.0 <= width && size.1 <= height);
            // A screen of another shape has a resolution of its own.
            if width <= biggest.0 && height <= biggest.1 && !possible.contains(&screen.pixels) {
                possible.push(screen.pixels);
            }
        } else {
            // The title bar needs some room, too, so a window has to be smaller than the screen.
            let (width, height) = screen.points;
            possible.retain(|&size| size == smallest || size.0 < width && size.1 < height);
        }
        possible
    }

    /// Reads the settings from the file; `system` is the language of the computer.
    fn from_file(file: &SettingsFile, system: Option<&str>) -> Settings {
        let language = file.text("general", "language");
        let speed = file.number("general", "speed");
        let volume = file.number("sound", "volume");
        let frame_rate = file.number("window", "frame_rate");
        let smoothing = file.text("window", "smoothing");
        let dlss_quality = file.text("window", "dlss_quality");
        // Only what the game knows itself; None for everything else.
        let resolution = |name| {
            let text = file.text("window", name)?;
            RESOLUTIONS
                .into_iter()
                .find(|&known| size_text(known) == text)
        };
        let mut keys = Keys::default();
        for command in Command::ALL {
            let mut letters = file
                .text("keys", command.name())
                .unwrap_or_default()
                .chars();
            if let (Some(letter), None) = (letters.next(), letters.next()) {
                keys.set(command, letter);
            }
        }
        Settings {
            language: language
                .and_then(Language::from_code)
                .or_else(|| Language::from_code(system?))
                .unwrap_or(Language::English),
            speed: SPEEDS.read(speed).unwrap_or(100),
            // The intro is loud, so nobody should get all of it at the first start.
            volume: VOLUMES.read(volume).unwrap_or(50),
            fullscreen: file.flag("window", "fullscreen").unwrap_or(false),
            size: resolution("size").unwrap_or(RESOLUTIONS[0]),
            resolution: resolution("resolution"),
            smoothing: SMOOTHINGS
                .into_iter()
                .find(|&(_, name)| Some(name) == smoothing)
                .map_or(Smoothing::Msaa4, |(kind, _)| kind),
                dlss_quality: DLSS_QUALITIES
                    .into_iter()
                    .find(|&(_, name)| Some(name) == dlss_quality)
                    .map_or(DlssQuality::Quality, |(quality, _)| quality),
            vsync: file.flag("window", "vsync").unwrap_or(true),
            // Without a limit a strong graphics card works as hard as it can and may hum. So that
            // only counts when the player chose it.
            frame_rate: match file.text("window", "frame_rate") {
                Some(UNLIMITED) => None,
                _ => frame_rate
                    .and_then(|rate| u32::try_from(rate).ok())
                    .filter(|rate| FRAME_RATES.contains(rate))
                    .or(Some(60)),
            },
            keys,
        }
    }

    /// Puts all settings into the file.
    fn write(&self, file: &mut SettingsFile) {
        file.set("general", "language", self.language.code().into());
        file.set("general", "speed", self.speed.into());
        file.set("sound", "volume", self.volume.into());
        file.set("window", "fullscreen", self.fullscreen.into());
        file.set("window", "size", size_text(self.size).into());
        let resolution = self.resolution.map(size_text);
        let resolution = resolution.unwrap_or_else(|| OF_THE_SCREEN.to_string());
        file.set("window", "resolution", resolution.into());
        for (kind, name) in SMOOTHINGS {
            if kind == self.smoothing {
                file.set("window", "smoothing", name.into());
            }
        }
        for (quality, name) in DLSS_QUALITIES {
            if quality == self.dlss_quality {
                file.set("window", "dlss_quality", name.into());
            }
        }
        file.set("window", "vsync", self.vsync.into());
        let frame_rate = self.frame_rate.map(SettingValue::from);
        let frame_rate = frame_rate.unwrap_or_else(|| UNLIMITED.into());
        file.set("window", "frame_rate", frame_rate);
        for command in Command::ALL {
            let letter = self.keys.letter(command).to_string();
            file.set("keys", command.name(), letter.into());
        }
    }
}

/// A size as it stands in the file: "1280x720".
fn size_text((width, height): (u32, u32)) -> String {
    format!("{width}x{height}")
}

/// Where the settings live: next to the save.
fn path() -> PathBuf {
    save::path().with_file_name(FILE)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A screen with this resolution on which everything is shown at this part of its size.
    fn screen(width: u32, height: u32, percent: u32) -> Option<Screen> {
        Some(Screen {
            pixels: (width, height),
            points: (width * 100 / percent, height * 100 / percent),
        })
    }

    /// All resolutions the arrow to the right reaches, starting with the smallest.
    fn way(mut settings: Settings, screen: Option<Screen>) -> Vec<(u32, u32)> {
        while let Some(smaller) = settings.with_next_resolution(false, screen) {
            settings = smaller;
        }
        let mut way = vec![settings.resolution(screen)];
        while let Some(bigger) = settings.with_next_resolution(true, screen) {
            settings = bigger;
            way.push(settings.resolution(screen));
        }
        way
    }

    #[test]
    fn the_first_start_speaks_the_language_of_the_computer() {
        for (system, language) in [
            (Some("de"), Language::German),
            (Some("en"), Language::English),
            (Some("fr"), Language::English),
            (None, Language::English),
        ] {
            assert_eq!(Settings::first(system).language, language);
        }
        // Once it is set, the computer doesn't matter anymore.
        let mut file = SettingsFile::default();
        file.set("general", "language", "en".into());
        let settings = Settings::from_file(&file, Some("de"));
        assert_eq!(settings.language, Language::English);
    }

    #[test]
    fn everything_comes_back_from_the_file() {
        let mut settings = Settings {
            language: Language::German,
            speed: 170,
            volume: 35,
            fullscreen: true,
            size: (1920, 1080),
            resolution: Some((3200, 1800)),
            smoothing: Smoothing::Msaa8,
            dlss_quality: DlssQuality::Balanced,
            vsync: false,
            frame_rate: Some(120),
            keys: Keys::default(),
        };
        settings.keys.set(Command::Hit, 'S');
        settings.keys.set(Command::Quit, 'x');
        let mut file = SettingsFile::default();
        settings.write(&mut file);
        assert_eq!(Settings::from_file(&file, None), settings);
        settings.resolution = None;
        settings.frame_rate = None;
        settings.write(&mut file);
        assert_eq!(Settings::from_file(&file, None), settings);
    }

    #[test]
    fn every_edge_smoothing_comes_back_from_the_file() {
        assert_eq!(SMOOTHINGS.map(|(kind, _)| kind), Smoothing::ALL);
        for smoothing in Smoothing::ALL {
            let settings = Settings {
                smoothing,
                ..Settings::first(None)
            };
            let mut file = SettingsFile::default();
            settings.write(&mut file);
            assert_eq!(Settings::from_file(&file, None).smoothing, smoothing);
        }
    }

    #[test]
    fn every_dlss_quality_comes_back_from_the_file() {
        assert_eq!(DLSS_QUALITIES.map(|(quality, _)| quality), DlssQuality::ALL);
        for dlss_quality in DlssQuality::ALL {
            let settings = Settings {
                dlss_quality,
                ..Settings::first(None)
            };
            let mut file = SettingsFile::default();
            settings.write(&mut file);
            assert_eq!(Settings::from_file(&file, None).dlss_quality, dlss_quality);
        }
    }

    #[test]
    fn a_value_that_makes_no_sense_is_the_default() {
        let mut file = SettingsFile::default();
        file.set("general", "language", "klingon".into());
        file.set("general", "speed", 9000.into());
        file.set("sound", "volume", 101.into());
        file.set("window", "size", "1x1".into());
        file.set("window", "resolution", "huge".into());
        file.set("window", "smoothing", "msaa3".into());
        file.set("window", "dlss_quality", "ultra".into());
        file.set("window", "vsync", 1.into());
        file.set("window", "frame_rate", 75.into());
        file.set("keys", "hit", "HH".into());
        file.set("keys", "stand", 7.into());
        assert_eq!(Settings::from_file(&file, None), Settings::first(None));
        file.set("general", "speed", (-50).into());
        assert_eq!(Settings::from_file(&file, None).speed, 100);
        // The same letter twice: both commands still get one of their own.
        file.set("keys", "hit", "X".into());
        file.set("keys", "stand", "X".into());
        let keys = Settings::from_file(&file, None).keys;
        assert_eq!(keys.letter(Command::Stand), 'X');
        assert_eq!(keys.letter(Command::Hit), 'S');
    }

    #[test]
    fn the_speed_goes_in_steps_from_end_to_end() {
        let mut settings = Settings::first(None);
        settings.speed = SPEEDS.lowest;
        assert_eq!(SPEEDS.next(settings.speed, false), None);
        let mut steps = 0;
        while let Some(speed) = SPEEDS.next(settings.speed, true) {
            settings.speed = speed;
            steps += 1;
        }
        assert_eq!((settings.speed, steps), (SPEEDS.highest, 25));
        assert_eq!(SPEEDS.next(105, true), Some(110));
        assert_eq!(SPEEDS.next(105, false), Some(100));
        for (part, speed) in [(-1.0, 50), (0.0, 50), (0.2, 100), (0.21, 100), (2.0, 300)] {
            assert_eq!(SPEEDS.at(part), speed);
        }
    }

    #[test]
    fn the_volume_goes_down_to_silence() {
        let mut settings = Settings::first(None);
        assert_eq!((settings.volume, settings.loudness()), (50, 0.5));
        while let Some(quieter) = VOLUMES.next(settings.volume, false) {
            settings.volume = quieter;
        }
        assert_eq!((settings.volume, settings.loudness()), (0, 0.0));
        assert_eq!(VOLUMES.next(0, true), Some(5));
        assert_eq!(VOLUMES.next(100, true), None);
        // Silence is a choice like any other, so it comes back from the file.
        let mut file = SettingsFile::default();
        settings.write(&mut file);
        assert_eq!(Settings::from_file(&file, None).volume, 0);
    }

    #[test]
    fn the_frame_rate_ends_without_a_limit() {
        let mut settings = Settings::first(None);
        // It starts with a limit that no graphics card has to work hard for.
        assert!(settings.vsync);
        assert_eq!(settings.frame_rate, Some(60));
        let mut way = Vec::new();
        while let Some(higher) = settings.next_frame_rate(true) {
            settings.frame_rate = higher;
            way.push(higher);
        }
        assert_eq!(way, [Some(120), Some(240), None]);
        way.clear();
        while let Some(lower) = settings.next_frame_rate(false) {
            settings.frame_rate = lower;
            way.push(lower);
        }
        assert_eq!(way, [Some(240), Some(120), Some(60), Some(30)]);
        assert_eq!(settings.next_frame_rate(true), Some(Some(60)));
    }

    #[test]
    fn the_edge_smoothing_offers_only_what_the_card_can_do() {
        let mut settings = Settings::first(None);
        assert_eq!(settings.smoothing, Smoothing::Msaa4);
        let next = |settings: &Settings, stronger| {
            settings.next_smoothing(stronger, &[Smoothing::Off, Smoothing::Msaa4])
        };
        assert_eq!(next(&settings, true), None);
        assert_eq!(next(&settings, false), Some(Smoothing::Off));
        // Chosen with a better card: here it counts as the strongest one there is.
        settings.smoothing = Smoothing::Msaa8;
        assert_eq!(next(&settings, true), None);
        assert_eq!(next(&settings, false), Some(Smoothing::Off));
        settings.smoothing = Smoothing::Off;
        assert_eq!(next(&settings, true), Some(Smoothing::Msaa4));
        assert_eq!(next(&settings, false), None);
    }

    #[test]
    fn the_dlss_quality_ends_on_both_sides() {
        let mut settings = Settings::first(None);
        // It starts with the best one.
        assert_eq!(settings.dlss_quality, DlssQuality::Quality);
        assert_eq!(settings.next_dlss_quality(true), None);
        let mut way = Vec::new();
        while let Some(weaker) = settings.next_dlss_quality(false) {
            settings.dlss_quality = weaker;
            way.push(weaker);
        }
        assert_eq!(way, [DlssQuality::Balanced, DlssQuality::Performance]);
        assert_eq!(
            settings.next_dlss_quality(true),
            Some(DlssQuality::Balanced)
        );
    }

    #[test]
    fn fullscreen_has_every_resolution_up_to_the_one_of_the_screen() {
        let mut settings = Settings::first(None);
        settings.fullscreen = true;
        let ways = |width, height| way(settings.clone(), screen(width, height, 100));
        assert_eq!(ways(2560, 1440), RESOLUTIONS[..5]);
        assert_eq!(ways(3840, 2160), RESOLUTIONS);
        assert_eq!(ways(1920, 1080), RESOLUTIONS[..4]);
        // Screens of another shape: their own resolution comes last.
        assert_eq!(ways(1920, 1200)[3..], [(1920, 1080), (1920, 1200)]);
        assert_eq!(ways(3440, 1440)[4..], [(2560, 1440), (3440, 1440)]);
        assert_eq!(ways(1024, 768), [(1024, 768)]);
        // How big the system shows everything doesn't matter for the pixels of a 4K screen.
        assert_eq!(way(settings, screen(3840, 2160, 200)), RESOLUTIONS);
    }

    #[test]
    fn the_first_fullscreen_has_the_full_resolution_of_the_screen() {
        let mut settings = Settings::first(None);
        settings.fullscreen = true;
        let screen = screen(2560, 1440, 100);
        assert_eq!(settings.resolution(screen), (2560, 1440));
        let smaller = settings.with_next_resolution(false, screen).unwrap();
        assert_eq!(smaller.resolution, Some((1920, 1080)));
        // Back again it isn't a number but "the one of the screen", so nothing has changed.
        let back = smaller.with_next_resolution(true, screen).unwrap();
        assert_eq!(back, settings);
        // Chosen on a bigger screen, it is too much for this one.
        settings.resolution = Some((3840, 2160));
        assert_eq!(settings.resolution(screen), (2560, 1440));
    }

    #[test]
    fn a_window_has_to_be_smaller_than_the_screen() {
        let settings = Settings::first(None);
        let ways = |width, percent| {
            let screen = screen(width, width * 9 / 16, percent);
            way(settings.clone(), screen)
        };
        assert_eq!(ways(1920, 100), RESOLUTIONS[..3]);
        assert_eq!(ways(2560, 100), RESOLUTIONS[..4]);
        assert_eq!(ways(2560, 200), RESOLUTIONS[..1]);
        // The window and the fullscreen each keep their own choice.
        let bigger = settings.with_next_resolution(true, None).unwrap();
        assert_eq!((bigger.size, bigger.resolution), ((1366, 768), None));
    }
}
