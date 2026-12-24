//! The graphic version of Blackjack on the Loadout Lab Engine. The rules live in the
//! library (`src/lib.rs`); this program shows them on the table.

// The finished game opens only its own window on Windows, without a black console window
// behind it. With `cargo run` the console stays, so messages can still be read there.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod assets;
mod cards;
mod chips;
mod hud;
mod layout;
mod playback;
mod preview;
mod table_cards;

use std::{env, fs, panic};

use blackjack::rules::{Action, ActionError, Blackjack, Phase};
use blackjack::save::SaveData;
use blackjack::stats::Stats;
use blackjack::{save, table};
use loadoutlab_engine::glam::Vec2;
use loadoutlab_engine::{Engine, Game, Key, Object, Texts};

use cards::Cards;
use chips::Chips;
use playback::Playback;

/// The font of all texts, in the `assets` folder.
const FONT: &str = "fonts/Fredoka-Medium.ttf";

/// All texts in English, in the `assets` folder.
const LANGUAGE: &str = "lang/en.ftl";

/// How long a result stays on the table before the next round starts by itself, in seconds.
const RESULT_TIME: f32 = 0.5;

/// The longest name the player can type, in characters.
const NAME_LENGTH: usize = 16;

fn main() {
    note_crashes();
    if env::args_os().skip(1).any(|arg| arg == "--preview-chips") {
        return loadoutlab_engine::run::<preview::Preview>("Blackjack");
    }
    loadoutlab_engine::run::<BlackjackGame>("Blackjack");
}

/// Leaves a file `error.txt` next to the program when the game crashes. The finished game has
/// no console window, so otherwise nobody could see what went wrong.
fn note_crashes() {
    let print = panic::take_hook();
    panic::set_hook(Box::new(move |crash| {
        print(crash);
        if cfg!(not(debug_assertions))
            && let Ok(program) = env::current_exe()
        {
            let version = env!("CARGO_PKG_VERSION");
            let note = format!("Blackjack {version} on {}\n{crash}\n", env::consts::OS);
            // If even this fails there is nothing left to try.
            let _ = fs::write(program.with_file_name("error.txt"), note);
        }
    }));
}

/// What the player looks at, and so what the keys do. At the table the rules' phase decides
/// the rest.
enum Screen {
    /// The game found a save: "Welcome back Flo! You have 2340 chips."
    WelcomeBack,
    /// The player types their name; `name` is what is typed so far.
    NameEntry { name: String },
    /// The table: bets, cards and the questions of the rules.
    Table,
    /// The opened tables to choose from (T in the bet menu).
    TableChoice,
    /// Both statistics side by side (I in the bet menu, or Statistics in the settings).
    /// Back leads to the settings when they were opened from there, otherwise to the table.
    Statistics { from_settings: bool },
    /// The settings (Esc or the button at the top right). For now they only lead to the
    /// statistics; the rest of the settings comes later.
    Settings,
    /// "Leave the table?": to the main menu (the welcome back screen for now) or to the
    /// desktop.
    QuitQuestion,
}

/// The graphic game: the rules and everything needed to show them.
struct BlackjackGame {
    /// The whole game: chips, tables, cards and what it waits for (the `blackjack` library).
    /// Before a name is typed it is an empty game that is neither shown nor saved.
    rules: Blackjack,
    /// What the player looks at.
    screen: Screen,
    /// True when the game started with a save; then Esc leads from the name entry back to it.
    has_save: bool,
    /// Everything the game says.
    texts: Texts,
    /// The card images and the shape of a card.
    cards: Cards,
    /// The shared shape and five betting textures.
    chips: Chips,
    /// The table whose bets stand on the chips; it doesn't change during a round.
    chip_table: u32,
    /// The table top, the shoe and the discard pile; they never move.
    furniture: Vec<Object>,
    /// What the player has seen so far, and the events still to come.
    playback: Playback,
    /// How long the result has been on the table, in seconds.
    result_time: f32,
    /// What went wrong when the game was last saved.
    save_error: Option<String>,
    /// The buttons on the screen right now; `show` puts them there.
    buttons: Vec<hud::Button>,
}

impl Game for BlackjackGame {
    /// Sets the camera, loads the font, the texts and the card images, and greets the player:
    /// with their save, or with the name entry.
    fn start(engine: &mut Engine) -> Self {
        engine.set_camera(layout::CAMERA_EYE, layout::CAMERA_TARGET);
        engine
            .load_font(assets::path(FONT))
            .unwrap_or_else(|error| panic!("could not load {FONT}: {error}"));
        let texts = Texts::load(assets::path(LANGUAGE))
            .unwrap_or_else(|error| panic!("could not load {LANGUAGE}: {error}"));
        let cards = Cards::load(engine);
        let chips = Chips::load(engine);
        let furniture = layout::furniture(engine, &cards);
        // The same save as the console version.
        let (rules, screen) = resume(save::load(), save::load_all_time());
        let has_save = matches!(screen, Screen::WelcomeBack);
        let playback = Playback::new(&rules);
        BlackjackGame {
            rules,
            screen,
            has_save,
            texts,
            cards,
            chips,
            chip_table: 1,
            furniture,
            playback,
            result_time: 0.0,
            save_error: None,
            buttons: Vec::new(),
        }
    }

    /// Turns a key into what it means on the screen the player looks at.
    fn key_pressed(&mut self, key: Key, engine: &mut Engine) {
        if self.can_select_chip() {
            match key {
                Key::ArrowLeft | Key::ArrowRight => {
                    self.chips.selection.cycle(key == Key::ArrowRight);
                    return;
                }
                Key::Enter | Key::Char(' ') => {
                    if let Some(number) = self.chips.selection.confirmed() {
                        self.act(Action::Bet(number));
                    }
                    return;
                }
                _ => {}
            }
        }
        // Arrow keys must never answer a prompt or leave a menu.
        if matches!(key, Key::ArrowLeft | Key::ArrowRight) {
            return;
        }
        match self.screen {
            Screen::WelcomeBack => self.welcome_back(key),
            Screen::NameEntry { .. } => self.type_name(key),
            Screen::Table => self.at_table(key, engine),
            Screen::TableChoice => self.choose_table(key),
            // Any key goes back to where the statistics were opened.
            Screen::Statistics { from_settings } => {
                self.screen = if from_settings {
                    Screen::Settings
                } else {
                    Screen::Table
                };
            }
            Screen::Settings => self.settings(key),
            Screen::QuitQuestion => self.quit_question(key, engine),
        }
    }

    /// Screen buttons take priority over objects on the table.
    /// Only while things move at the table, any click shows the rest at once, like any key.
    fn clicked(&mut self, position: Vec2, engine: &mut Engine) {
        if self.is_playing() {
            self.playback.finish(&self.rules, &self.texts);
            self.chips.selection.finish();
            return;
        }
        if self.can_select_chip()
            && let Some(target) = self.chips.selection.target_at(engine, position)
        {
            if let Some(number) = self.chips.selection.click(target) {
                self.act(Action::Bet(number));
            }
            return;
        }
        if let Some(key) = self.button_at(engine, position).map(|button| button.key) {
            self.key_pressed(key, engine);
        }
    }

    /// Plays the next events, goes on where the game needs no key, and shows the screen.
    fn update(&mut self, seconds: f32, engine: &mut Engine) {
        self.playback.update(seconds, &self.rules, &self.texts);
        // Only at the table the game goes on by itself, never behind the start or a menu.
        if matches!(self.screen, Screen::Table) && !self.playback.is_running() {
            match self.rules.phase() {
                // The result stays for a moment, then the next round starts.
                Phase::RoundOver => {
                    self.result_time += seconds;
                    if self.result_time >= RESULT_TIME {
                        self.act(Action::NextRound);
                    }
                }
                // Not even enough chips for the smallest bet: all-in, there is no choice.
                Phase::Betting if self.rules.is_last_chance() => self.act(Action::LastChance),
                _ => {}
            }
        }
        self.show(engine, seconds);
    }
}

impl BlackjackGame {
    fn can_select_chip(&self) -> bool {
        matches!(self.screen, Screen::Table)
            && self.rules.phase() == Phase::Betting
            && !self.rules.is_last_chance()
            && !self.is_playing()
    }

    /// A key on the welcome back screen: N starts a new game, any other key continues.
    fn welcome_back(&mut self, key: Key) {
        if letter(key) == 'N' {
            self.screen = Screen::NameEntry {
                name: String::new(),
            };
        } else {
            // Saved once at the start, as in the console version.
            self.save();
            self.chips.selection.clear();
            self.screen = Screen::Table;
        }
    }

    /// A key in the name entry: letters type, Backspace deletes, Enter starts the game.
    fn type_name(&mut self, key: Key) {
        let Screen::NameEntry { name } = &mut self.screen else {
            return;
        };
        match key {
            Key::Char(c) if !c.is_control() && name.chars().count() < NAME_LENGTH => name.push(c),
            Key::Char(_) | Key::ArrowLeft | Key::ArrowRight => {}
            Key::Backspace => {
                name.pop();
            }
            Key::Enter => {
                // Spaces at the ends don't count; without a name nothing happens.
                let name = name.trim().to_string();
                if !name.is_empty() {
                    self.new_game(name);
                }
            }
            // Back to the save, so a slip on N costs nothing; it stays until a name is in.
            Key::Escape if self.has_save => self.screen = Screen::WelcomeBack,
            Key::Escape => {}
        }
    }

    /// True while the table still shows events: then any key or click shows the rest at once.
    fn is_playing(&self) -> bool {
        matches!(self.screen, Screen::Table) && self.playback.is_running()
    }

    /// The button at this point of the screen, if there is one.
    fn button_at(&self, engine: &Engine, position: Vec2) -> Option<&hud::Button> {
        let label = engine.label_at(position)?;
        self.buttons.iter().find(|button| button.label == label)
    }

    /// Starts a new game for this player; it replaces the old save.
    fn new_game(&mut self, name: String) {
        let all_time = self.rules.all_time_stats().clone();
        self.chips.selection.clear();
        self.rules = Blackjack::new(&name, all_time);
        self.playback = Playback::new(&self.rules);
        self.screen = Screen::Table;
        self.save();
        let greeting = self.texts.with("greeting", &[("name", name.into())]);
        self.playback.say(greeting);
    }

    /// A key at the table; what it does depends on what the rules are waiting for.
    fn at_table(&mut self, key: Key, engine: &mut Engine) {
        // While events are still playing, any key just shows the rest of them at once.
        if self.playback.is_running() {
            self.playback.finish(&self.rules, &self.texts);
            self.chips.selection.finish();
            return;
        }
        // Esc and Q work whatever the rules wait for: the settings, and leaving the table.
        // At game over Q is "any key" and quits, as the keys at the bottom say.
        if key == Key::Escape {
            self.screen = Screen::Settings;
            return;
        }
        let key = letter(key);
        if key == 'Q' && self.rules.phase() != Phase::GameOver {
            self.screen = Screen::QuitQuestion;
            return;
        }
        match self.rules.phase() {
            Phase::Betting => self.bet(key),
            Phase::MoveDownOffer { .. } => self.act(Action::MoveDown(key == 'Y')),
            Phase::Insurance { .. } => self.act(Action::Insurance(key == 'Y')),
            Phase::PlayerTurn { .. } => self.turn(key),
            Phase::RoundOver => self.act(Action::NextRound),
            Phase::GameOver if key == 'N' => self.act(Action::NewGame),
            Phase::GameOver => engine.close(),
        }
    }

    /// A key while the player bets: 1 to 5 picks a bet, T changes the table, I shows the
    /// statistics.
    fn bet(&mut self, key: char) {
        match key {
            'T' => self.screen = Screen::TableChoice,
            'I' => {
                self.screen = Screen::Statistics {
                    from_settings: false,
                };
            }
            _ => match key.to_digit(10) {
                Some(bet @ 1..=5) => self.act(Action::Bet(bet as usize)),
                _ => self.playback.say(self.texts.get("wrong-bet-key")),
            },
        }
    }

    /// A key in the table choice: a table's key sits down there, any other key keeps the table.
    fn choose_table(&mut self, key: Key) {
        self.screen = Screen::Table;
        if let Some(table) = table::from_key(letter(key)) {
            self.act(Action::ChangeTable(table));
        }
    }

    /// A key in the settings: I shows the statistics, any other key goes back to the table.
    fn settings(&mut self, key: Key) {
        self.screen = if letter(key) == 'I' {
            Screen::Statistics {
                from_settings: true,
            }
        } else {
            Screen::Table
        };
    }

    /// A key in the quit question: M leads to the main menu, D to the desktop, any other key
    /// back to the table.
    fn quit_question(&mut self, key: Key, engine: &mut Engine) {
        match letter(key) {
            'M' => self.leave_for_main_menu(),
            'D' => {
                // Everything is saved already; once more costs nothing.
                self.save();
                engine.close();
            }
            _ => self.screen = Screen::Table,
        }
    }

    /// Leaves the table for the main menu (the welcome back screen until the main menu comes).
    /// It is like closing the window and starting again: the game goes on from the save, so
    /// a bet in the middle of a round is lost.
    fn leave_for_main_menu(&mut self) {
        self.save();
        // As when the save is loaded: without chips there is nothing to go on with.
        let data = Some(self.rules.save_data()).filter(|data| data.chips > 0);
        let all_time = self.rules.all_time_stats().clone();
        self.chips.selection.clear();
        (self.rules, self.screen) = resume(data, all_time);
        self.has_save = matches!(self.screen, Screen::WelcomeBack);
        self.playback = Playback::new(&self.rules);
        self.result_time = 0.0;
    }

    /// A key in the player's turn.
    fn turn(&mut self, key: char) {
        match key {
            'H' => self.act(Action::Hit),
            'S' => self.act(Action::Stand),
            'D' => self.act(Action::Double),
            'R' => self.act(Action::Surrender),
            'P' => self.act(Action::Split),
            _ => self.playback.say(self.texts.get("wrong-turn-key")),
        }
    }

    /// Sends an action to the rules, saves, and plays what happened. A refused action changes
    /// nothing; the player is told why.
    fn act(&mut self, action: Action) {
        let previous_table = self.rules.table();
        match self.rules.apply(action) {
            Ok(events) => {
                let table = self.rules.table();
                // The rules can also move the player at the end of a round. The bet is still on
                // the table then, so only a move the player chose starts with new chips.
                let moved = previous_table != table
                    && matches!(action, Action::ChangeTable(_) | Action::MoveDown(_));
                if moved || matches!(action, Action::NewGame | Action::LastChance) {
                    self.chips.selection.clear();
                } else if let Action::Bet(number) = action
                    && events
                        .iter()
                        .any(|event| matches!(event, blackjack::rules::Event::BetPlaced { .. }))
                {
                    self.chips.selection.place(number);
                } else if matches!(action, Action::NextRound | Action::MoveDown(_)) {
                    self.chips.selection.preselect(table, self.rules.chips());
                }

                // All-in is not one of the five bets, so their chips stay away.
                if action == Action::LastChance || self.rules.is_last_chance() {
                    self.chips.selection.sit_out();
                }

                // Saving comes first, so closing the window during the pauses loses nothing.
                self.save();
                self.result_time = 0.0;
                self.playback.play(events);
            }
            Err(error) => {
                let message = match (error, action) {
                    (ActionError::Invalid, Action::ChangeTable(table)) => self
                        .texts
                        .with("table-not-open", &[("table", table.into())]),
                    (ActionError::NotEnoughChips, _) => self.texts.get("not-enough-chips"),
                    (ActionError::CantDouble, _) => self.texts.get("cant-double"),
                    (ActionError::CantSurrender, _) => self.texts.get("cant-surrender"),
                    (ActionError::CantSplit, _) => self.texts.get("cant-split"),
                    // The keys only send actions that fit the phase, so these never come.
                    (ActionError::WrongPhase | ActionError::Invalid, _) => return,
                };
                self.playback.say(message);
            }
        }
    }

    /// Writes the save file and the all-time statistics. If that fails the game goes on, but
    /// the player sees it.
    fn save(&mut self) {
        let result = save::store(&self.rules.save_data())
            .and_then(|()| save::store_all_time(self.rules.all_time_stats()));
        self.save_error = result.err().map(|error| {
            let values = [("error", error.to_string().into())];
            self.texts.with("save-failed", &values)
        });
        // Game over ends the saved game; the all-time statistics stay.
        if self.rules.phase() == Phase::GameOver {
            save::delete();
        }
    }

    /// Puts on the table what the player should see now: the furniture, every card, the texts
    /// and the buttons; the button under the mouse lights up.
    fn show(&mut self, engine: &mut Engine, seconds: f32) {
        engine.objects.clear();
        engine.objects.extend_from_slice(&self.furniture);
        // Every card where it is right now, on its place or on its way.
        let cards = self.playback.table_cards.objects(&self.cards);
        engine.objects.extend(cards);
        let view = hud::View {
            screen: &self.screen,
            has_save: self.has_save,
            rules: &self.rules,
            playback: &self.playback,
            texts: &self.texts,
        };
        let hud = hud::hud(engine, &view);
        engine.labels = hud.labels;
        engine
            .labels
            .extend(self.save_error.as_deref().map(hud::warning));
        self.buttons = hud.buttons;
        if !self.chips.selection.in_round {
            self.chip_table = self.rules.table();
        }
        // The start screens show an empty table. In the menus the chips stay where they are.
        if !matches!(self.screen, Screen::WelcomeBack | Screen::NameEntry { .. }) {
            let reacts = self.can_select_chip();
            self.chips.update(engine, seconds, reacts);
            self.chips.draw(engine, table::bets(self.chip_table));
        }
        // Only where a click would press it: dimmed buttons and moving cards stay dark.
        if !self.is_playing()
            && let Some(mouse) = engine.mouse()
            && let Some(button) = self.button_at(engine, mouse)
            && button.possible
        {
            engine.labels[button.label].plate = hud::HOVER_PLATE;
        }
    }
}

/// The game from a save, on the welcome back screen. Without one, an empty game that is
/// neither shown nor saved, and the name entry; the real game starts once the name is typed.
fn resume(data: Option<SaveData>, all_time: Stats) -> (Blackjack, Screen) {
    match data {
        Some(data) => (Blackjack::from_save(data, all_time), Screen::WelcomeBack),
        None => (
            Blackjack::new("", all_time),
            Screen::NameEntry {
                name: String::new(),
            },
        ),
    }
}

/// A key as an upper-case letter, so h and H are the same. Enter, Escape and Backspace have
/// no letter; they count as "any other key".
fn letter(key: Key) -> char {
    match key {
        Key::Char(c) => c.to_ascii_uppercase(),
        _ => ' ',
    }
}
