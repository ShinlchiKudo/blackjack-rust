//! The credits: what they say, and where every line is at which moment. They run from the bottom
//! to the top, as in a film. `hud::credits_view` draws them.

const SPEED: f32 = 95.0;            // How many units they run up in a second.
const REST: f32 = 3.0;              // How long the last line stays in the middle, in seconds.
const FADE: f32 = 0.6;              // How long the table takes to get dark, and bright again.
const ROOM: f32 = 80.0;             // The first line starts this far below the window.

/// How a line looks.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Style {
    Title,      // The name of the game, big and golden.
    Maker,      // Who made it, right below.
    Heading,    // What the names below it did.
    Name,
    Text,       // Smaller than a name.
    Goodbye,    // The last line. It stays in the middle.
}

/// What a line says.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Words {
    Same(&'static str),         // The same in every language, like a name.
    Translated(&'static str),   // The name of a text in the language files.
}

/// One line of the credits.
#[derive(Debug, Clone, Copy)]
pub struct Line {
    pub style: Style,
    pub words: Words,
}

const fn heading(text: &'static str) -> Line {
    translated(Style::Heading, text)
}

const fn name(name: &'static str) -> Line {
    same(Style::Name, name)
}

const fn text(text: &'static str) -> Line {
    translated(Style::Text, text)
}

const fn same(style: Style, text: &'static str) -> Line {
    let words = Words::Same(text);
    Line { style, words }
}

const fn translated(style: Style, text: &'static str) -> Line {
    let words = Words::Translated(text);
    Line { style, words }
}

/// What everybody sees.
const LINES: [Line; 22] = [
    same(Style::Title, "BlackJack"),
    translated(Style::Maker, "credits-game-by"),
    heading("credits-design"),
    name("ShinlchiKudo"),
    heading("credits-pictures"),
    name("ChatGPT"),
    name("Nano Banana 3"),
    name("Imagegen"),
    text("credits-made-with-ai"),
    heading("credits-cloth"),
    name("Floral Jacquard · Poly Haven"),
    text("credits-cloth-by"),
    heading("credits-fonts"),
    name("Fredoka"),
    name("Noto Serif Display"),
    text("credits-fonts-by"),
    heading("credits-technology"),
    name("Loadout Lab Engine"),
    name("Rust · wgpu · winit · kira"),
    text("credits-libraries"),
    text("credits-licenses"),
    translated(Style::Goodbye, "credits-goodbye"),
];

/// What NVIDIA wants to read in a game with DLSS. It stands before the last line. The logo belongs
/// above it, once it is there (see CONCEPT.md).
const NVIDIA: [Line; 4] = [
    heading("credits-smoothing"),
    name("NVIDIA DLSS"),
    same(
        Style::Text,
        "NVIDIA and the NVIDIA logo are trademarks and/or registered trademarks",
    ),
    same(
        Style::Text,
        "of NVIDIA Corporation in the U.S. and other countries.",
    ),
];

/// The credits while they run.
#[derive(Debug, Clone, Copy, Default)]
pub struct Credits {
    time: f32,      // How long they have been running, in seconds.
}

impl Credits {
    /// Lets time pass in a window with this height. Returns false once they are over.
    pub fn update(&mut self, seconds: f32, height: f32) -> bool {
        self.time += seconds;
        self.time < length(height)
    }

    /// Every line, and how far its middle is below the middle of the window right now.
    pub fn lines(&self, height: f32) -> impl Iterator<Item = (Line, f32)> {
        // The last line stops in the middle.
        let way = (self.time * SPEED - start(height)).min(last_place());
        places().map(move |(line, place)| (line, place - way))
    }

    /// How dark the table behind them is: 0 is as usual, 1 is as dark as it gets.
    pub fn darkness(&self, height: f32) -> f32 {
        let left = length(height) - self.time;
        (self.time.min(left) / FADE).clamp(0.0, 1.0)
    }
}

/// All lines of this game, and how far each of them lies below the first one.
fn places() -> impl Iterator<Item = (Line, f32)> {
    let nvidia: &[Line] = if cfg!(feature = "dlss") { &NVIDIA } else { &[] };
    let (last, others) = LINES.split_last().expect("there are lines");
    let lines = others.iter().chain(nvidia).chain([last]);
    lines.scan(0.0, |place, line| {
        *place += match line.style {
            Style::Title => 0.0,
            Style::Maker => 130.0,
            Style::Heading => 150.0,
            Style::Name => 58.0,
            Style::Text => 64.0,
            // By then everything else has left a usual window.
            Style::Goodbye => 700.0,
        };
        Some((*line, *place))
    })
}

/// How far the last line lies below the first one.
fn last_place() -> f32 {
    places().last().map_or(0.0, |(_, place)| place)
}

/// How far below the middle of the window the first line starts.
fn start(height: f32) -> f32 {
    height / 2.0 + ROOM
}

/// How long the credits run in a window with this height, in seconds.
fn length(height: f32) -> f32 {
    (start(height) + last_place()) / SPEED + REST
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::keys::Keys;
    use crate::settings::Language;
    use crate::texts::Texts;

    /// A usual window, and one that is nearly square.
    const HEIGHTS: [f32; 2] = [1080.0, 1440.0];

    #[test]
    fn they_come_from_below_and_the_last_line_rests_in_the_middle() {
        for height in HEIGHTS {
            let mut credits = Credits::default();
            assert!(credits.lines(height).all(|(_, down)| down > height / 2.0));
            assert_eq!(credits.darkness(height), 0.0);
            let mut before = credits;
            let mut frames = 0;
            while credits.update(1.0 / 60.0, height) {
                before = credits;
                frames += 1;
            }
            // Long enough to read them, and short enough to stay until the end.
            assert!((25 * 60..45 * 60).contains(&frames), "{frames}");
            let places: Vec<f32> = before.lines(height).map(|(_, down)| down).collect();
            let (last, others) = places.split_last().unwrap();
            assert_eq!(*last, 0.0);
            assert!(others.iter().all(|down| *down < -height / 4.0));
            // The table is bright again, so nothing jumps.
            assert!(before.darkness(height) < 0.05);
        }
    }

    #[test]
    fn every_line_has_room_below_the_one_before() {
        let places: Vec<f32> = places().map(|(_, place)| place).collect();
        assert!(places.windows(2).all(|pair| pair[1] - pair[0] > 50.0));
    }

    #[test]
    fn every_language_has_all_texts() {
        for language in Language::ALL {
            let texts = Texts::load(language, &Keys::default());
            for line in LINES.iter().chain(&NVIDIA) {
                if let Words::Translated(name) = line.words {
                    assert_ne!(texts.get(name), name);
                }
            }
        }
    }
}
