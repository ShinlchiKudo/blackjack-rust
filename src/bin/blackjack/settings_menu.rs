//! The settings on the screen: the list, the page with the keys, and what the player has
//! changed there. Nothing counts before "Apply".

use loadoutlab_engine::{Screen, Smoothing};

use crate::keys::Command;
use crate::settings::{SPEEDS, Settings, VOLUMES};

/// A row of the list.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Row {
    Language,
    Speed,
    Volume,
    Window,
    Resolution,
    Smoothing,
    /// Only there while the edge smoothing is DLSS.
    DlssQuality,
    Vsync,
    FrameRate,
    Keys,
    /// The button below the list.
    Apply,
}

impl Row {
    /// All of them, from the top down.
    pub const ALL: [Row; 11] = [
        Row::Language,
        Row::Speed,
        Row::Volume,
        Row::Window,
        Row::Resolution,
        Row::Smoothing,
        Row::DlssQuality,
        Row::Vsync,
        Row::FrameRate,
        Row::Keys,
        Row::Apply,
    ];

    /// The name of its text in the language files.
    pub fn text(self) -> &'static str {
        match self {
            Row::Language => "settings-language",
            Row::Speed => "settings-speed",
            Row::Volume => "settings-volume",
            Row::Window => "settings-window",
            Row::Resolution => "settings-resolution",
            Row::Smoothing => "settings-smoothing",
            Row::DlssQuality => "settings-dlss-quality",
            Row::Vsync => "settings-vsync",
            Row::FrameRate => "settings-frame-rate",
            Row::Keys => "settings-keys",
            Row::Apply => "settings-apply",
        }
    }
}

/// A row of the page with the keys.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum KeyRow {
    /// The key of a command.
    Command(Command),
    /// The button that brings back the default keys.
    Defaults,
}

impl KeyRow {
    /// All of them, from the top down.
    pub fn all() -> impl Iterator<Item = KeyRow> {
        Command::ALL
            .into_iter()
            .map(KeyRow::Command)
            .chain([KeyRow::Defaults])
    }
}

/// The settings that count, and what the player does with them on the screen.
pub struct SettingsMenu {
    /// The settings that count now.
    pub current: Settings,
    /// The settings as the player has changed them.
    pub draft: Settings,
    /// True when they were opened from the main menu, not at the table.
    pub from_menu: bool,
    /// The screen of the game; more than it can show can't be chosen.
    pub screen: Option<Screen>,
    /// The kinds of edge smoothing the graphics card can do; others can't be chosen.
    pub smoothings: Vec<Smoothing>,
    /// The chosen row. The mouse and the keys share it.
    pub row: Row,
    /// The chosen row on the page with the keys.
    pub key_row: KeyRow,
    /// True while the chosen row waits for its new letter.
    pub waits_for_letter: bool,
    /// True after a key that can't be used.
    pub refused: bool,
    /// The row whose slider the player drags.
    pub drags: Option<Row>,
}

impl SettingsMenu {
    /// Starts with these settings.
    pub fn new(current: Settings) -> Self {
        Self {
            draft: current.clone(),
            current,
            from_menu: false,
            screen: None,
            smoothings: vec![Smoothing::Off],
            row: Row::Language,
            key_row: KeyRow::Command(Command::Hit),
            waits_for_letter: false,
            refused: false,
            drags: None,
        }
    }

    /// Opens the list. Changes that were never applied are forgotten.
    pub fn open(&mut self, from_menu: bool, screen: Option<Screen>, smoothings: &[Smoothing]) {
        *self = Self {
            from_menu,
            screen,
            smoothings: smoothings.to_vec(),
            ..Self::new(self.current.clone())
        };
    }

    /// Whether this row is there at all: the quality of DLSS comes and goes with DLSS.
    pub fn is_shown(&self, row: Row) -> bool {
        let smoothing = self.draft.smoothing.among(&self.smoothings);
        row != Row::DlssQuality || smoothing == Smoothing::Dlss
    }

    /// False for a row that isn't there, and for the dimmed one: "Apply" needs a change.
    pub fn is_possible(&self, row: Row) -> bool {
        self.is_shown(row) && (row != Row::Apply || self.draft != self.current)
    }

    /// Chooses the next row below (`down`) or above that isn't dimmed. It goes around.
    pub fn move_choice(&mut self, down: bool) {
        let count = Row::ALL.len();
        let step = if down { 1 } else { count - 1 };
        let mut index = self.row as usize;
        // The language can always be changed, so this comes to an end.
        loop {
            index = (index + step) % count;
            if self.is_possible(Row::ALL[index]) {
                self.row = Row::ALL[index];
                return;
            }
        }
    }

    /// The settings after one step to the right or left in this row, or None when there is
    /// nothing in that direction.
    fn after_step(&self, row: Row, right: bool) -> Option<Settings> {
        let mut settings = self.draft.clone();
        match row {
            // There are only two of them, so both directions lead to the other one.
            Row::Language => settings.language = settings.language.other(),
            Row::Window => settings.fullscreen = !settings.fullscreen,
            Row::Vsync => settings.vsync = !settings.vsync,
            Row::Speed => settings.speed = SPEEDS.next(settings.speed, right)?,
            Row::Volume => settings.volume = VOLUMES.next(settings.volume, right)?,
            Row::Resolution => settings = settings.with_next_resolution(right, self.screen)?,
            Row::Smoothing => {
                settings.smoothing = settings.next_smoothing(right, &self.smoothings)?;
            }
            Row::DlssQuality => settings.dlss_quality = settings.next_dlss_quality(right)?,
            Row::FrameRate => settings.frame_rate = settings.next_frame_rate(right)?,
            Row::Keys | Row::Apply => return None,
        }
        Some(settings)
    }

    /// True when the arrow of this row works.
    pub fn can_step(&self, row: Row, right: bool) -> bool {
        self.after_step(row, right).is_some()
    }

    /// Changes the value of this row by one step.
    pub fn step(&mut self, row: Row, right: bool) {
        self.row = row;
        if let Some(settings) = self.after_step(row, right) {
            self.draft = settings;
        }
    }

    /// Where the handle of this row's slider is, from 0 at the left end to 1 at the right one. `None`
    /// for a row without a slider.
    pub fn slider(&self, row: Row) -> Option<f32> {
        match row {
            Row::Speed => Some(SPEEDS.part(self.draft.speed)),
            Row::Volume => Some(VOLUMES.part(self.draft.volume)),
            _ => None,
        }
    }

    /// Moves the handle of this row's slider to such a place.
    pub fn slide(&mut self, row: Row, part: f32) {
        match row {
            Row::Speed => self.draft.speed = SPEEDS.at(part),
            Row::Volume => self.draft.volume = VOLUMES.at(part),
            _ => {}
        }
    }

    /// The changes count from now on. Returns the settings from before.
    pub fn apply(&mut self) -> Settings {
        // "Apply" is dimmed now.
        self.row = Row::Language;
        std::mem::replace(&mut self.current, self.draft.clone())
    }

    /// Chooses the next row of the page with the keys. It goes around.
    pub fn move_key_choice(&mut self, down: bool) {
        let rows: Vec<KeyRow> = KeyRow::all().collect();
        let step = if down { 1 } else { rows.len() - 1 };
        let index = rows.iter().position(|&row| row == self.key_row);
        self.key_row = rows[(index.unwrap_or(0) + step) % rows.len()];
        self.refused = false;
    }

    /// Presses a row of the page with the keys: it waits for a letter, or the default keys
    /// come back.
    pub fn press_key_row(&mut self, row: KeyRow) {
        self.key_row = row;
        self.refused = false;
        self.waits_for_letter = matches!(row, KeyRow::Command(_));
        if row == KeyRow::Defaults {
            self.draft.keys = Default::default();
        }
    }

    /// The key the chosen row was waiting for. After one that can't be used it still waits.
    pub fn take_letter(&mut self, letter: char) {
        if let KeyRow::Command(command) = self.key_row {
            self.refused = !self.draft.keys.set(command, letter);
            self.waits_for_letter = self.refused;
        }
    }

    /// The row doesn't wait for a letter anymore.
    pub fn stop_waiting(&mut self) {
        self.waits_for_letter = false;
        self.refused = false;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::settings::Language;
    use loadoutlab_engine::DlssQuality;

    /// The open settings of a first start on a Full HD screen.
    fn menu() -> SettingsMenu {
        let full_hd = Screen {
            pixels: (1920, 1080),
            points: (1920, 1080),
        };
        let mut menu = SettingsMenu::new(Settings::first(Some("en")));
        menu.open(false, Some(full_hd), &[Smoothing::Off, Smoothing::Msaa4]);
        menu
    }

    /// All rows the Down key reaches, one after the other, until it is back.
    fn way(menu: &mut SettingsMenu) -> Vec<Row> {
        let first = menu.row;
        let mut way = vec![first];
        loop {
            menu.move_choice(true);
            if menu.row == first {
                return way;
            }
            way.push(menu.row);
        }
    }

    #[test]
    fn apply_needs_a_change_and_ends_it() {
        let mut menu = menu();
        assert!(!menu.is_possible(Row::Apply));
        menu.step(Row::Speed, true);
        assert!(menu.is_possible(Row::Apply));
        // Back to where it was: there is nothing to apply.
        menu.step(Row::Speed, false);
        assert!(!menu.is_possible(Row::Apply));
        menu.step(Row::Language, true);
        let before = menu.apply();
        assert_eq!(before.language, Language::English);
        assert_eq!(menu.draft.language, Language::German);
        assert!(!menu.is_possible(Row::Apply) && menu.is_possible(menu.row));
        // Without it the change is gone the next time.
        menu.step(Row::Speed, true);
        menu.open(true, None, &[]);
        assert_eq!(menu.draft, menu.current);
        assert_eq!(menu.current.language, Language::German);
    }

    #[test]
    fn the_arrow_keys_skip_dimmed_rows_and_go_around() {
        let mut menu = menu();
        let possible = Row::ALL.map(|row| menu.is_possible(row).then_some(row));
        let possible: Vec<Row> = possible.into_iter().flatten().collect();
        assert!(!possible.contains(&Row::Apply));
        assert_eq!(way(&mut menu), possible);
        menu.step(Row::Window, true);
        // Now there is something to apply.
        assert!(way(&mut menu).contains(&Row::Apply));
        menu.row = Row::Language;
        menu.move_choice(false);
        assert_eq!(menu.row, Row::Apply);
        for (index, row) in Row::ALL.into_iter().enumerate() {
            assert_eq!(row as usize, index);
        }
    }

    #[test]
    fn the_arrows_stop_where_a_value_ends() {
        let mut menu = menu();
        let resolution = |menu: &SettingsMenu| menu.draft.resolution(menu.screen);
        assert!(!menu.can_step(Row::Resolution, false));
        menu.step(Row::Resolution, true);
        menu.step(Row::Resolution, true);
        assert_eq!(resolution(&menu), (1600, 900));
        // The next one is as big as the screen: too much for a window.
        assert!(!menu.can_step(Row::Resolution, true));
        menu.step(Row::Resolution, true);
        assert_eq!(resolution(&menu), (1600, 900));
        // In fullscreen that is the biggest, and the first choice.
        menu.step(Row::Window, false);
        assert_eq!(resolution(&menu), (1920, 1080));
        assert!(menu.can_step(Row::Resolution, false) && !menu.can_step(Row::Resolution, true));
        assert!(!menu.can_step(Row::Keys, true));
        // 60 frames are the first choice, and no limit for them comes last.
        for limit in [Some(60), Some(120), Some(240)] {
            assert_eq!(menu.draft.frame_rate, limit);
            assert!(menu.can_step(Row::FrameRate, true));
            menu.step(Row::FrameRate, true);
        }
        assert_eq!(menu.draft.frame_rate, None);
        assert!(!menu.can_step(Row::FrameRate, true));
        // The card of this test can do two kinds of edge smoothing.
        assert!(!menu.can_step(Row::Smoothing, true));
        menu.step(Row::Smoothing, false);
        assert_eq!(menu.draft.smoothing, Smoothing::Off);
        assert!(menu.can_step(Row::Smoothing, true) && !menu.can_step(Row::Smoothing, false));
    }

    #[test]
    fn every_slider_moves_its_own_value() {
        let mut menu = menu();
        menu.slide(Row::Volume, 1.0);
        assert_eq!((menu.draft.speed, menu.draft.volume), (100, 100));
        menu.slide(Row::Speed, 0.0);
        assert_eq!((menu.draft.speed, menu.draft.volume), (50, 100));
        assert_eq!(menu.slider(Row::Speed), Some(0.0));
        assert_eq!(menu.slider(Row::Volume), Some(1.0));
        assert_eq!(menu.slider(Row::Window), None);
        assert!(!menu.can_step(Row::Volume, true));
        menu.step(Row::Volume, false);
        assert_eq!(menu.draft.volume, 95);
    }

    #[test]
    fn the_dlss_quality_is_only_there_with_dlss() {
        let mut menu = menu();
        menu.smoothings = Smoothing::ALL.to_vec();
        menu.draft.smoothing = Smoothing::Dlaa;
        assert!(!menu.is_shown(Row::DlssQuality) && !way(&mut menu).contains(&Row::DlssQuality));
        // It is there at once, before the change is applied.
        menu.step(Row::Smoothing, true);
        assert_eq!(menu.draft.smoothing, Smoothing::Dlss);
        assert!(menu.is_shown(Row::DlssQuality) && way(&mut menu).contains(&Row::DlssQuality));
        assert!(!menu.can_step(Row::DlssQuality, true));
        menu.step(Row::DlssQuality, false);
        assert_eq!(menu.draft.dlss_quality, DlssQuality::Balanced);
        // Saved on a computer with a better card: here DLSS is TAA, so there is no quality.
        menu.smoothings = vec![Smoothing::Off, Smoothing::Msaa4, Smoothing::Taa];
        assert!(!menu.is_shown(Row::DlssQuality) && !menu.is_possible(Row::DlssQuality));
    }

    #[test]
    fn a_row_waits_until_it_gets_a_letter_it_can_use() {
        let mut menu = menu();
        menu.press_key_row(KeyRow::Command(Command::Stand));
        menu.take_letter('7');
        assert!(menu.waits_for_letter && menu.refused);
        menu.take_letter('h');
        assert!(!menu.waits_for_letter && !menu.refused);
        assert_eq!(menu.draft.keys.letter(Command::Stand), 'H');
        assert_eq!(menu.draft.keys.letter(Command::Hit), 'S');
        assert!(menu.is_possible(Row::Apply));
        menu.press_key_row(KeyRow::Defaults);
        assert!(!menu.waits_for_letter && !menu.is_possible(Row::Apply));
    }

    #[test]
    fn the_page_with_the_keys_goes_around() {
        let mut menu = menu();
        menu.move_key_choice(false);
        assert_eq!(menu.key_row, KeyRow::Defaults);
        menu.move_key_choice(true);
        assert_eq!(menu.key_row, KeyRow::Command(Command::Hit));
        assert_eq!(KeyRow::all().count(), 10);
    }
}
