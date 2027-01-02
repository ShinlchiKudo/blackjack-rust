//! The graphic version of Blackjack on the Loadout Lab Engine. The rules live in the
//! library (`src/lib.rs`); this program shows them on the table.

// The finished game opens only its own window on Windows, without a black console window
// behind it. With `cargo run` the console stays, so messages can still be read there.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod assets;
mod camera;
mod cards;
mod chip_tray;
mod chips;
mod credits;
mod dealer;
mod dealing_shoe;
mod furniture;
mod hud;
mod intro;
mod keys;
mod layout;
mod light;
mod loading;
mod menu;
mod playback;
mod preview;
mod room;
mod settings;
mod settings_menu;
mod shuffling;
mod sign;
mod table_cards;
mod texts;

use std::{env, fs, panic};

use blackjack::rules::{Action, ActionError, Blackjack, Phase};
use blackjack::save::SaveData;
use blackjack::stats::Stats;
use blackjack::{save, table};
use loadoutlab_engine::glam::Vec2;
use loadoutlab_engine::{Engine, Game, Key, LoadingScreen, Object, WindowMode};

use camera::Camera;
use cards::Cards;
use chip_tray::ChipTray;
use chips::special::Ready;
use chips::{Chips, Target};
use credits::Credits;
use dealer::Dealer;
use dealing_shoe::DealingShoe;
use hud::{Click, Hud, Look, Place};
use intro::Intro;
use keys::{Command, YES, upper_case};
use menu::{MenuItem, TableItem};
use playback::Playback;
use settings::Settings;
use settings_menu::{KeyRow, Row, SettingsMenu};
use sign::BetSign;
use texts::Texts;

/// The font of all texts, in the `assets` folder.
const FONT: &str = "fonts/Fredoka-Medium.ttf";

/// How long a result stays on the table before the next round starts by itself, in seconds at
/// normal speed. After a push it can take longer (see `Playback::words_are_read`).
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
    /// What comes before the main menu. Every key and every click leads on.
    Intro(Intro),
    /// The main menu: the table seen from the outside, and the buttons beside it.
    MainMenu,
    /// The player types their name; `name` is what is typed so far.
    NameEntry { name: String },
    /// The table: bets, cards and the questions of the rules.
    Table,
    /// The menu at the table (Esc): resume, settings, statistics, quit.
    TableMenu,
    /// The opened tables to choose from.
    TableChoice,
    /// Both statistics side by side. Any key leads back to where they were opened.
    Statistics { from: Origin },
    /// The settings, from the menu at the table or from Options in the main menu.
    Settings,
    /// The page of the settings with the keys.
    Keys,
    /// The credits, from the main menu. They lead back there by themselves.
    Credits(Credits),
    /// "Leave the table?": to the main menu or to the desktop. Any other key leads back.
    QuitQuestion { from: Origin },
}

/// Where the statistics or the quit question were opened.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Origin {
    /// At the table, with their key.
    Table,
    /// In the menu at the table.
    TableMenu,
    /// In the main menu.
    MainMenu,
}

impl Origin {
    /// The screen to go back to.
    fn screen(self) -> Screen {
        match self {
            Origin::Table => Screen::Table,
            Origin::TableMenu => Screen::TableMenu,
            Origin::MainMenu => Screen::MainMenu,
        }
    }
}

/// The graphic game: the rules and everything needed to show them.
struct BlackjackGame {
    /// The whole game: chips, tables, cards and what it waits for (the `blackjack` library).
    /// Without a save it is an empty game in the main menu that is neither shown nor saved.
    rules: Blackjack,
    /// What the player looks at.
    screen: Screen,
    /// Where the player sees the table from.
    camera: Camera,
    /// True when the main menu has a save to continue.
    has_save: bool,
    /// The chosen button of the main menu. The mouse and the keys share it.
    menu_choice: MenuItem,
    /// The chosen button of the menu at the table.
    table_menu_choice: TableItem,
    /// Where the mouse was in the last frame: a mouse that rests chooses nothing.
    last_mouse: Option<Vec2>,
    /// The settings, and what the player changes in them.
    settings: SettingsMenu,
    /// Everything the game says.
    texts: Texts,
    /// The card images and the shape of a card.
    cards: Cards,
    /// The shared shape and five betting textures.
    chips: Chips,
    /// The table whose bets stand on the chips; it doesn't change during a round.
    chip_table: u32,
    /// The table and the oval on it; they never change.
    furniture: Vec<Object>,
    /// The lady behind the table.
    dealer: Dealer,
    /// The shoe and the holder for the used cards.
    dealing_shoe: DealingShoe,
    /// The dealer's chips.
    chip_tray: ChipTray,
    /// The small sign with the whole bet of the round, and with the dealer's Blackjack.
    sign: BetSign,
    /// What the displays at the table need from the assets.
    look: Look,
    /// What the player has seen so far, and the events still to come.
    playback: Playback,
    /// True while the game asks whether the player really wants to go all-in.
    asks_all_in: bool,
    /// How long the result has been on the table, in seconds.
    result_time: f32,
    /// What went wrong when the game was last saved.
    save_error: Option<String>,
    /// The buttons on the screen right now; `show` puts them there.
    buttons: Vec<hud::Button>,
    /// The raised button the mouse holds down. It works when the mouse lets go of it.
    held: Option<Click>,
}

impl Game for BlackjackGame {
    /// The number of this game for NVIDIA. It must never change.
    fn id() -> Option<u128> {
        Some(0x638cdb74_03ac_40c9_afab_1bf53fe0665f)
    }

    /// The window as the player chose it in the settings.
    fn window() -> WindowMode {
        Settings::load().window()
    }

    fn loading_screen() -> Option<LoadingScreen> {
        Some(loading::screen())
    }

    /// Loads the font, the texts and the images, looks for a save and starts the intro.
    fn start(engine: &mut Engine) -> Self {
        engine
            .load_font(assets::path(FONT))
            .unwrap_or_else(|error| panic!("could not load {FONT}: {error}"));
        engine.set_light(light::CASINO_LAMP);
        let settings = Settings::load();
        engine.set_volume(settings.loudness());
        engine.set_vsync(settings.vsync);
        engine.set_frame_rate(settings.frame_rate);
        engine.set_dlss_quality(settings.dlss_quality);
        engine.set_smoothing(settings.smoothing);
        let texts = Texts::load(settings.language, &settings.keys);
        let cards = Cards::load(engine);
        let chips = Chips::load(engine);
        let wood = furniture::wood(engine);
        let furniture = layout::furniture(engine, wood);
        let dealer = Dealer::load(engine);
        let dealing_shoe = DealingShoe::load(engine, wood);
        let chip_tray = ChipTray::load(engine, wood, &chips);
        let sign = BetSign::load(engine);
        let look = Look::load(engine);
        // The same save as the console version.
        let data = save::load();
        let has_save = data.is_some();
        let rules = game_from(data, save::load_all_time());
        let playback = Playback::for_menu(&rules);
        BlackjackGame {
            rules,
            screen: Screen::Intro(Intro::start(engine)),
            camera: Camera::outside(),
            has_save,
            menu_choice: MenuItem::first(has_save),
            table_menu_choice: TableItem::Resume,
            last_mouse: None,
            settings: SettingsMenu::new(settings),
            texts,
            cards,
            chips,
            chip_table: 1,
            furniture,
            dealer,
            dealing_shoe,
            chip_tray,
            sign,
            look,
            playback,
            asks_all_in: false,
            result_time: 0.0,
            save_error: None,
            buttons: Vec::new(),
            held: None,
        }
    }

    /// Turns a key into what it means on the screen the player looks at.
    fn key_pressed(&mut self, key: Key, engine: &mut Engine) {
        // The key may change what the held button means.
        self.held = None;
        if self.can_select_chip() {
            match key {
                Key::ArrowLeft | Key::ArrowRight => {
                    self.chips.selection.cycle(key == Key::ArrowRight);
                    return;
                }
                Key::Enter | Key::Char(' ') => {
                    if let Some(number) = self.chips.selection.confirmed() {
                        self.bet_chip(number);
                    }
                    return;
                }
                _ => {}
            }
        }
        let arrow = matches!(
            key,
            Key::ArrowLeft | Key::ArrowRight | Key::ArrowUp | Key::ArrowDown
        );
        // Where they don't choose anything, arrow keys must never answer a prompt or leave a
        // menu. They only end the glide of the picture, as every key does.
        let arrows_choose = matches!(
            self.screen,
            Screen::Intro(_)
                | Screen::MainMenu
                | Screen::TableMenu
                | Screen::Settings
                | Screen::Keys
        );
        if arrow && !self.camera.is_moving() && !arrows_choose && !self.waits_after_round() {
            return;
        }
        // While something is still playing, a key just shows the end of it at once.
        if self.is_playing() {
            self.skip();
            return;
        }
        match self.screen {
            Screen::Intro(ref mut intro) => intro.skip(engine),
            Screen::MainMenu => self.main_menu(key, engine),
            Screen::NameEntry { .. } => self.type_name(key),
            Screen::Table => self.at_table(key),
            Screen::TableMenu => self.table_menu(key, engine),
            Screen::TableChoice => self.choose_table(key),
            Screen::Statistics { from } => self.screen = from.screen(),
            Screen::Settings => self.in_settings(key, engine),
            Screen::Keys => self.choose_keys(key),
            Screen::Credits(_) => {
                // Any other key does nothing, so nobody ends them by accident.
                if key == Key::Escape {
                    self.screen = Screen::MainMenu;
                }
            }
            Screen::QuitQuestion { from } => self.quit_question(key, from, engine),
        }
    }

    /// Screen buttons take priority over objects on the table.
    /// Only while something is playing, any click shows the end of it at once, like any key.
    fn clicked(&mut self, position: Vec2, engine: &mut Engine) {
        if let Screen::Intro(intro) = &mut self.screen {
            intro.skip(engine);
            return;
        }
        if self.is_playing() {
            self.skip();
            return;
        }
        // The result was seen, so any click goes on, wherever it is.
        if self.waits_after_round() {
            self.act(Action::NextRound);
            return;
        }
        if let Some(key) = self.offered_chip_at(engine, position) {
            self.key_pressed(key, engine);
            return;
        }
        if self.can_select_chip()
            && let Some(target) = self.target_at(engine, position)
        {
            if let Some(number) = self.chips.selection.click(target) {
                self.bet_chip(number);
            }
            return;
        }
        let button = self.button_at(engine, position);
        // A raised button goes down first (see `let_go`).
        if let Some(button) = button.filter(|button| matches!(button.place, Place::Area(..))) {
            self.held = Some(button.click);
            return;
        }
        if let Some(click) = button.map(|button| button.click) {
            self.press(click, engine);
        }
    }

    /// Moves the picture, plays the next events, goes on where the game needs no key, and
    /// shows the screen.
    fn update(&mut self, seconds: f32, engine: &mut Engine) {
        // The table waits until the intro is over.
        if let Screen::Intro(intro) = &mut self.screen {
            if intro.update(seconds, engine) {
                return;
            }
            self.screen = Screen::MainMenu;
        }
        intro::fade_in(seconds, engine);
        self.camera.update(seconds);
        let (eye, target) = self.camera.view();
        engine.set_camera(eye, target);
        self.drag_slider(engine);
        self.let_go(engine);
        if let Screen::Credits(credits) = &mut self.screen {
            let (top_left, bottom_right) = engine.window_corners();
            if !credits.update(seconds, bottom_right.y - top_left.y) {
                self.screen = Screen::MainMenu;
            }
        }
        let speed = self.settings.current.pace();
        self.playback.speed = speed;
        self.chips.selection.speed = speed;
        if self.is_outside() {
            self.playback.move_in_menu(seconds);
        } else {
            self.playback.update(seconds, &self.rules, &self.texts);
        }
        // Only at the table the game goes on by itself, never behind a menu.
        if self.waits_after_round() {
            // The result stays for a moment, then the next round starts.
            self.result_time += seconds * speed;
            if self.result_time >= RESULT_TIME && self.playback.words_are_read() {
                self.act(Action::NextRound);
            }
        }
        self.show(engine, seconds);
    }
}

impl BlackjackGame {
    /// True for the main menu and the screens it leads to: the table is only decoration there.
    fn is_outside(&self) -> bool {
        match self.screen {
            Screen::Intro(_)
            | Screen::MainMenu
            | Screen::NameEntry { .. }
            | Screen::Credits(_) => true,
            Screen::Statistics { from } => from == Origin::MainMenu,
            Screen::Settings | Screen::Keys => self.settings.from_menu,
            Screen::Table
            | Screen::TableMenu
            | Screen::TableChoice
            | Screen::QuitQuestion { .. } => false,
        }
    }

    /// The key of this command, as the player has set it.
    fn key(&self, command: Command) -> Key {
        Key::Char(self.settings.current.keys.letter(command))
    }

    /// True while the result of a finished round stays on the table. Then every key and every
    /// click starts the next round, and after a moment it starts by itself.
    fn waits_after_round(&self) -> bool {
        matches!(self.screen, Screen::Table)
            && !self.is_playing()
            && self.rules.phase() == Phase::RoundOver
    }

    /// The command this key gives, if it is one of the keys from the settings.
    fn command(&self, key: Key) -> Option<Command> {
        self.settings.current.keys.command(letter(key))
    }

    fn can_select_chip(&self) -> bool {
        matches!(self.screen, Screen::Table)
            && self.rules.phase() == Phase::Betting
            && !self.rules.is_last_chance()
            && !self.asks_all_in
            && !self.is_playing()
    }

    /// What a click at this point of the screen means while the player chooses a chip. The gold
    /// one is the sixth.
    fn target_at(&self, engine: &Engine, point: Vec2) -> Option<Target> {
        if self.playback.gold.is_at(engine, point) {
            return Some(Target::Chip(chips::GOLD));
        }
        self.chips.selection.target_at(engine, point)
    }

    /// The special chip the game offers at this point of the screen, as the key a click on it
    /// stands for: the gold one at the last chance, the purple one while the dealer offers
    /// insurance.
    fn offered_chip_at(&self, engine: &Engine, point: Vec2) -> Option<Key> {
        if !matches!(self.screen, Screen::Table) || self.is_playing() {
            return None;
        }
        match self.rules.phase() {
            Phase::Betting
                if self.rules.is_last_chance() && self.playback.gold.is_at(engine, point) =>
            {
                Some(self.key(Command::AllIn))
            }
            Phase::Insurance { .. } if self.playback.purple.is_at(engine, point) => {
                Some(Key::Char(YES))
            }
            _ => None,
        }
    }

    /// Lays the gold and the purple chip ready: raised while the player has chosen the gold one
    /// or the game offers them, a little lifted under the mouse.
    fn lay_special_chips(&mut self, engine: &Engine) {
        let settled = !self.is_outside() && !self.camera.is_moving() && !self.playback.is_running();
        // At the last chance the all-in is the only bet, so it is offered without a question.
        let offered = settled && self.rules.is_last_chance();
        let gold = if self.chips.selection.is_all_in() || offered {
            Ready::Raised
        } else if self.can_select_chip()
            && engine
                .mouse()
                .is_some_and(|mouse| self.playback.gold.is_at(engine, mouse))
        {
            Ready::Hover
        } else {
            Ready::Flat
        };
        let purple = match self.rules.phase() {
            Phase::Insurance { .. } if settled => Ready::Raised,
            _ => Ready::Flat,
        };
        self.playback.gold.wait(gold);
        self.playback.purple.wait(purple);
    }

    /// A key in the main menu: Up and Down go through the buttons, Enter presses the chosen
    /// one. Esc does nothing, so nobody closes the game by accident.
    fn main_menu(&mut self, key: Key, engine: &mut Engine) {
        match key {
            Key::ArrowUp | Key::ArrowDown => {
                let down = key == Key::ArrowDown;
                self.menu_choice = self.menu_choice.next(down, self.has_save);
            }
            Key::Enter => self.choose(self.menu_choice, engine),
            _ => {}
        }
    }

    /// Presses a button of the main menu. The dimmed ones do nothing.
    fn choose(&mut self, item: MenuItem, engine: &mut Engine) {
        if !item.is_possible(self.has_save) {
            return;
        }
        self.menu_choice = item;
        match item {
            MenuItem::Continue => {
                // Saved once at the start, as in the console version.
                self.save();
                self.sit_down();
            }
            MenuItem::NewGame => {
                self.screen = Screen::NameEntry {
                    name: String::new(),
                };
            }
            MenuItem::Options => self.open_settings(engine),
            MenuItem::Statistics => {
                self.screen = Screen::Statistics {
                    from: Origin::MainMenu,
                };
            }
            MenuItem::Credits => self.screen = Screen::Credits(Credits::default()),
            // Everything is saved already, so there is nothing to ask.
            MenuItem::Quit => engine.close(),
        }
    }

    /// A key in the menu at the table: Up, Down and Enter as in the main menu, Esc goes back to
    /// the table.
    fn table_menu(&mut self, key: Key, engine: &mut Engine) {
        match key {
            Key::ArrowUp | Key::ArrowDown => {
                self.table_menu_choice = self.table_menu_choice.next(key == Key::ArrowDown);
            }
            Key::Enter => self.choose_at_table(self.table_menu_choice, engine),
            Key::Escape => self.screen = Screen::Table,
            _ => {}
        }
    }

    /// Presses a button of the menu at the table.
    fn choose_at_table(&mut self, item: TableItem, engine: &Engine) {
        self.table_menu_choice = item;
        let from = Origin::TableMenu;
        match item {
            TableItem::Resume => self.screen = Screen::Table,
            TableItem::Settings => self.open_settings(engine),
            TableItem::Statistics => self.screen = Screen::Statistics { from },
            TableItem::Quit => self.screen = Screen::QuitQuestion { from },
        }
    }

    /// From the main menu to the table. The picture glides to the seat while the dealer
    /// collects the decoration.
    fn sit_down(&mut self) {
        self.screen = Screen::Table;
        self.camera.sit_down();
    }

    /// A key in the name entry: letters type, Backspace deletes, Enter starts the game.
    fn type_name(&mut self, key: Key) {
        let Screen::NameEntry { name } = &mut self.screen else {
            return;
        };
        match key {
            Key::Char(c) if !c.is_control() && name.chars().count() < NAME_LENGTH => name.push(c),
            Key::Char(_) | Key::ArrowLeft | Key::ArrowRight | Key::ArrowUp | Key::ArrowDown => {}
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
            // A slip on "New game" costs nothing: a save stays until a name is in.
            Key::Escape => self.screen = Screen::MainMenu,
        }
    }

    /// True while the picture glides or the table still shows events: then any key or click
    /// shows the end of it at once.
    fn is_playing(&self) -> bool {
        self.camera.is_moving()
            || matches!(self.screen, Screen::Table) && self.playback.is_running()
    }

    /// Everything that moves is where it is going at once, but the shuffling can't be skipped right
    /// when it begins.
    fn skip(&mut self) {
        if self.playback.shuffling_begins() {
            return;
        }
        self.camera.finish();
        if self.is_outside() {
            self.playback.finish_in_menu();
        } else {
            self.playback.finish(&self.rules, &self.texts);
        }
        self.chips.selection.finish();
    }

    /// The button at this point of the screen, if there is one.
    fn button_at(&self, engine: &Engine, position: Vec2) -> Option<&hud::Button> {
        let raised = |button: &&hud::Button| button.place.area_contains(position);
        if let Some(button) = self.buttons.iter().find(raised) {
            return Some(button);
        }
        // Labels lie over plates. A label that is no button lets the click through.
        let label = engine.label_at(position).map(Place::Label);
        let plate = engine.plate_at(position).map(Place::Plate);
        [label, plate]
            .into_iter()
            .flatten()
            .find_map(|place| self.buttons.iter().find(|button| button.place == place))
    }

    /// The raised button under the mouse works once the mouse lets go of it. Whoever moves away
    /// from it first has changed their mind.
    fn let_go(&mut self, engine: &mut Engine) {
        if engine.mouse_held() {
            return;
        }
        let Some(held) = self.held.take() else {
            return;
        };
        let under_mouse = engine
            .mouse()
            .and_then(|mouse| self.button_at(engine, mouse))
            .map(|button| button.click);
        if under_mouse == Some(held) {
            self.press(held, engine);
        }
    }

    /// Does what a button stands for.
    fn press(&mut self, click: Click, engine: &mut Engine) {
        match click {
            Click::Key(key) => self.key_pressed(key, engine),
            Click::Item(item) => self.choose(item, engine),
            Click::TableItem(item) => self.choose_at_table(item, engine),
            Click::Row(row) => self.press_row(row, engine),
            Click::Step(row, right) => self.settings.step(row, right),
            Click::Slider(row) => {
                self.settings.row = row;
                self.settings.drags = Some(row);
                if let Some(mouse) = engine.mouse() {
                    self.settings
                        .slide(row, hud::slider_at(mouse, self.is_outside()));
                }
            }
            Click::KeyRow(row) => self.settings.press_key_row(row),
        }
    }

    /// Starts a new game for this player; it replaces the old save.
    fn new_game(&mut self, name: String) {
        let all_time = self.rules.all_time_stats().clone();
        self.rules = Blackjack::new(&name, all_time);
        self.playback.start_over(&self.rules);
        self.save();
        self.sit_down();
        let greeting = self.texts.with("greeting", &[("name", name.into())]);
        self.playback.say(greeting);
    }

    /// A key at the table; what it does depends on what the rules are waiting for.
    fn at_table(&mut self, key: Key) {
        // Esc and Quit work whatever the rules wait for: the menu, and leaving the table.
        // At game over the main menu is a button of its own, so Quit isn't needed.
        if key == Key::Escape {
            self.table_menu_choice = TableItem::Resume;
            self.screen = Screen::TableMenu;
            return;
        }
        if self.command(key) == Some(Command::Quit) && self.rules.phase() != Phase::GameOver {
            self.screen = Screen::QuitQuestion {
                from: Origin::Table,
            };
            return;
        }
        let yes = letter(key) == YES;
        match self.rules.phase() {
            Phase::Betting => self.bet(key),
            Phase::MoveDownOffer { .. } => self.act(Action::MoveDown(yes)),
            Phase::Insurance { .. } => self.act(Action::Insurance(yes)),
            Phase::PlayerTurn { .. } => self.turn(key),
            Phase::RoundOver => self.act(Action::NextRound),
            Phase::GameOver => match letter(key) {
                'N' => self.act(Action::NewGame),
                'M' => self.leave_for_main_menu(),
                _ => {}
            },
        }
    }

    /// A key while the player bets: 1 to 5 picks a bet, the other keys go all-in, change the
    /// table or show the statistics.
    fn bet(&mut self, key: Key) {
        if self.asks_all_in {
            self.asks_all_in = false;
            if letter(key) == YES {
                self.act(Action::AllIn);
            } else {
                // The gold chip lies down again.
                self.chips.selection.click(Target::Cloth);
            }
            return;
        }
        match self.command(key) {
            // The last chance needs no question: there is no other bet.
            Some(Command::AllIn) if self.rules.is_last_chance() => self.act(Action::AllIn),
            Some(Command::AllIn) => self.ask_all_in(),
            Some(Command::Tables) => self.screen = Screen::TableChoice,
            Some(Command::Statistics) => {
                self.screen = Screen::Statistics {
                    from: Origin::Table,
                };
            }
            _ => match letter(key).to_digit(10) {
                Some(bet @ 1..=5) => self.act(Action::Bet(bet as usize)),
                // The question already says that only one key is left.
                _ if self.rules.is_last_chance() => {}
                _ => self.playback.say(self.texts.get("wrong-bet-key")),
            },
        }
    }

    /// Bets the chosen chip. Only the gold one asks first.
    fn bet_chip(&mut self, number: usize) {
        if number == chips::ALL_IN {
            self.ask_all_in();
        } else {
            self.act(Action::Bet(number));
        }
    }

    /// Asks whether the player really wants to go all-in, with the gold chip raised.
    fn ask_all_in(&mut self) {
        self.playback.shown.messages.clear();
        self.chips.selection.choose_all_in();
        self.asks_all_in = true;
    }

    /// A key in the table choice: a table's key sits down there, any other key keeps the table.
    fn choose_table(&mut self, key: Key) {
        self.screen = Screen::Table;
        if let Some(table) = table::from_key(letter(key)) {
            self.act(Action::ChangeTable(table));
        }
    }

    /// Opens the settings from the menu at the table or from the main menu.
    fn open_settings(&mut self, engine: &Engine) {
        let (screen, smoothings) = (engine.screen(), engine.smoothings());
        self.settings.open(self.is_outside(), screen, smoothings);
        self.screen = Screen::Settings;
    }

    /// A key in the settings: Up and Down go through the rows, Left and Right change the value,
    /// Enter presses the row, and Esc leaves without the changes.
    fn in_settings(&mut self, key: Key, engine: &mut Engine) {
        match key {
            Key::ArrowUp | Key::ArrowDown => self.settings.move_choice(key == Key::ArrowDown),
            Key::ArrowLeft | Key::ArrowRight => {
                self.settings
                    .step(self.settings.row, key == Key::ArrowRight);
            }
            Key::Enter => self.press_row(self.settings.row, engine),
            Key::Escape if self.settings.from_menu => self.screen = Screen::MainMenu,
            Key::Escape => self.screen = Screen::TableMenu,
            Key::Char(_) | Key::Backspace => {}
        }
    }

    /// Presses a row of the settings. A row with a value only gets chosen: its arrows change it.
    fn press_row(&mut self, row: Row, engine: &mut Engine) {
        if !self.settings.is_possible(row) {
            return;
        }
        self.settings.row = row;
        match row {
            Row::Language
            | Row::Speed
            | Row::Volume
            | Row::Window
            | Row::Resolution
            | Row::Smoothing
            | Row::DlssQuality
            | Row::Vsync
            | Row::FrameRate => {}
            Row::Keys => {
                self.settings.key_row = KeyRow::Command(Command::Hit);
                self.screen = Screen::Keys;
            }
            Row::Apply => self.apply_settings(engine),
        }
    }

    /// The changed settings count from now on, and for every next start.
    fn apply_settings(&mut self, engine: &mut Engine) {
        let before = self.settings.apply();
        let now = &self.settings.current;
        if now.language != before.language || now.keys != before.keys {
            self.texts = Texts::load(now.language, &now.keys);
            // What still stands on the table has the old language or names an old key.
            self.playback.shown.messages.clear();
            self.playback.shown.notices.clear();
        }
        if now.window() != before.window() {
            engine.set_window(now.window());
        }
        engine.set_volume(now.loudness());
        engine.set_vsync(now.vsync);
        engine.set_frame_rate(now.frame_rate);
        engine.set_dlss_quality(now.dlss_quality);
        engine.set_smoothing(now.smoothing);
        if let Err(error) = now.store() {
            let values = [("error", error.to_string().into())];
            self.save_error = Some(self.texts.with("settings-not-saved", &values));
        }
    }

    /// While the player holds a slider, it follows the mouse.
    fn drag_slider(&mut self, engine: &Engine) {
        if !engine.mouse_held() || !matches!(self.screen, Screen::Settings) {
            self.settings.drags = None;
        }
        if let Some(row) = self.settings.drags
            && let Some(mouse) = engine.mouse()
        {
            self.settings
                .slide(row, hud::slider_at(mouse, self.is_outside()));
        }
    }

    /// A key on the page with the keys: Up, Down and Enter as in the list. A row that waits for
    /// its new letter takes the next one; Esc lets it keep the old one.
    fn choose_keys(&mut self, key: Key) {
        match key {
            Key::Char(letter) if self.settings.waits_for_letter => {
                self.settings.take_letter(letter);
            }
            Key::Escape if self.settings.waits_for_letter => self.settings.stop_waiting(),
            _ if self.settings.waits_for_letter => {}
            Key::ArrowUp | Key::ArrowDown => {
                self.settings.move_key_choice(key == Key::ArrowDown);
            }
            Key::Enter => self.settings.press_key_row(self.settings.key_row),
            // The changed keys wait for "Apply" there, like everything else.
            Key::Escape => self.screen = Screen::Settings,
            _ => {}
        }
    }

    /// A key in the quit question: M leads to the main menu, D to the desktop, any other key
    /// back to where the question came from.
    fn quit_question(&mut self, key: Key, from: Origin, engine: &mut Engine) {
        match letter(key) {
            'M' => self.leave_for_main_menu(),
            'D' => {
                // Everything is saved already; once more costs nothing.
                self.save();
                engine.close();
            }
            _ => self.screen = from.screen(),
        }
    }

    /// Leaves the table for the main menu. It is like closing the window and starting again:
    /// the game goes on from the save, so a bet in the middle of a round is lost.
    fn leave_for_main_menu(&mut self) {
        self.save();
        // As when the save is loaded: without chips there is nothing to go on with.
        let data = Some(self.rules.save_data()).filter(|data| data.chips > 0);
        let all_time = self.rules.all_time_stats().clone();
        self.has_save = data.is_some();
        self.rules = game_from(data, all_time);
        self.playback.leave(&self.rules);
        self.sign.hide();
        self.chips.selection.rest();
        self.asks_all_in = false;
        self.result_time = 0.0;
        self.menu_choice = MenuItem::first(self.has_save);
        self.screen = Screen::MainMenu;
        self.camera.stand_up();
    }

    /// A key in the player's turn.
    fn turn(&mut self, key: Key) {
        match self.command(key) {
            Some(Command::Hit) => self.act(Action::Hit),
            Some(Command::Stand) => self.act(Action::Stand),
            Some(Command::Double) => self.act(Action::Double),
            Some(Command::Surrender) => self.act(Action::Surrender),
            Some(Command::Split) => self.act(Action::Split),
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
                // Only the start of the next round keeps the news about the tables.
                if action != Action::NextRound {
                    self.playback.shown.notices.clear();
                }
                // The rules can also move the player at the end of a round. The bet is still on
                // the table then, so only a move the player chose starts with new chips.
                let moved = previous_table != table
                    && matches!(action, Action::ChangeTable(_) | Action::MoveDown(_));
                if moved || action == Action::NewGame {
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

                // All-in is not one of the five bets, so their chips leave the table.
                if action == Action::AllIn {
                    self.chips.selection.sit_out();
                }

                // Saving comes first, so closing the window during the pauses loses nothing.
                self.save();
                self.result_time = 0.0;
                self.playback.play(events);
                self.playback.update(0.0, &self.rules, &self.texts); // Clears the table at once.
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
        // Before the table: what lies hidden below the tray and behind the dealer then costs almost
        // no time.
        engine
            .objects
            .extend(self.chip_tray.objects(&self.chips, &self.playback.rows));
        let wrists = self.playback.table_cards.dealer.wrists();
        engine.objects.extend(self.dealer.objects(wrists));
        engine.objects.extend_from_slice(&self.furniture);
        // Every card where it is right now, on its place or on its way.
        let table_cards = &self.playback.table_cards;
        engine.objects.extend(table_cards.objects(&self.cards));
        let shoe = self.dealing_shoe.objects(
            &self.cards,
            table_cards.stock,
            table_cards.shuffling.as_ref(),
        );
        engine.objects.extend(shoe);
        let view = hud::View {
            screen: &self.screen,
            outside: self.is_outside(),
            has_save: self.has_save,
            rules: &self.rules,
            playback: &self.playback,
            texts: &self.texts,
            settings: &self.settings,
            chip_selected: self.chips.selection.confirmed().is_some(),
            asks_all_in: self.asks_all_in,
            mouse: engine.mouse(),
            held: self.held,
            chosen: self.chosen(),
            look: self.look,
        };
        // The texts belong to one of the two views, so they wait until the picture is there.
        let hud = if self.camera.is_moving() {
            Hud::default()
        } else {
            hud::hud(engine, &view)
        };
        engine.plates = hud.plates;
        engine.pictures = hud.pictures;
        engine.labels = hud.labels;
        if let Some(error) = &self.save_error {
            engine.labels.push(hud::warning(engine, error));
        }
        self.buttons = hud.buttons;
        if !self.chips.selection.in_round {
            self.chip_table = self.rules.table();
        }
        // At the last chance the player can't pay any of the five. In the main menu they are
        // only decoration, so there all of them lie on the table.
        if self.rules.is_last_chance() && !self.is_outside() && !self.camera.is_moving() {
            self.chips.selection.sit_out();
        }
        let reacts = self.can_select_chip();
        self.chips.update(engine, seconds, reacts);
        self.lay_special_chips(engine);
        let (stakes, settled) = (&self.playback.stakes, &self.playback.settled);
        if self.chips.selection.in_round && !(stakes.is_empty() && settled.is_empty()) {
            self.chips.selection.hand_over();
        }
        let bets = table::bets(self.chip_table);
        self.chips.draw(engine, bets);
        self.chips.draw_round(engine, bets, &self.playback);
        let bet = self.playback.bet_on_the_table();
        let bet = bet.map(|bet| self.texts.with("bet", &[("bet", bet.into())]));
        let blackjack = self.playback.shown.dealer_blackjack;
        let blackjack = blackjack.map(|_| self.texts.get("dealer-blackjack"));
        self.sign.update(bet, blackjack, seconds);
        self.sign.draw(engine);
        self.light_up_button(engine);
    }

    /// Lights up the button under the mouse, but only where a click would press it: dimmed
    /// buttons and moving cards stay dark. In the menus and the settings the chosen button is
    /// lit, too; it follows the mouse and the arrow keys.
    fn light_up_button(&mut self, engine: &mut Engine) {
        let mouse = engine.mouse();
        let moved = mouse != self.last_mouse;
        self.last_mouse = mouse;
        if self.is_playing() {
            return;
        }
        let hovered = mouse
            .and_then(|mouse| self.button_at(engine, mouse))
            .filter(|button| button.possible)
            .map(|button| button.click);
        if moved && let Some(click) = hovered {
            self.choose_by_mouse(click);
        }
        let chosen = self.chosen();
        // Where a button can be chosen, only the chosen one is lit, not a second one under a
        // mouse that rests.
        let hovered = hovered.filter(|click| matches!(click, Click::Key(_) | Click::Step(..)));
        for button in &self.buttons {
            if chosen == Some(button.click) || hovered == Some(button.click) {
                match button.place {
                    Place::Label(label) => engine.labels[label].plate = hud::HOVER_PLATE,
                    Place::Plate(plate) => engine.plates[plate].color = hud::CHOSEN_ROW,
                    // It has done that itself already.
                    Place::Area(..) => {}
                }
            }
        }
    }

    /// The chosen button, on the screens where the arrow keys go through them.
    fn chosen(&self) -> Option<Click> {
        match self.screen {
            Screen::MainMenu => Some(Click::Item(self.menu_choice)),
            Screen::TableMenu => Some(Click::TableItem(self.table_menu_choice)),
            Screen::Settings => Some(Click::Row(self.settings.row)),
            Screen::Keys => Some(Click::KeyRow(self.settings.key_row)),
            _ => None,
        }
    }

    /// Where the arrow keys go through the buttons, the mouse chooses the same ones.
    fn choose_by_mouse(&mut self, click: Click) {
        match click {
            Click::Item(item) => self.menu_choice = item,
            Click::TableItem(item) => self.table_menu_choice = item,
            Click::Row(row) | Click::Step(row, _) | Click::Slider(row) => self.settings.row = row,
            // The row that waits for a letter keeps waiting.
            Click::KeyRow(row) if !self.settings.waits_for_letter => self.settings.key_row = row,
            Click::KeyRow(_) | Click::Key(_) => {}
        }
    }
}

/// The game from a save. Without one, an empty game that is neither shown nor saved; the real
/// one starts once a name is typed.
fn game_from(data: Option<SaveData>, all_time: Stats) -> Blackjack {
    match data {
        Some(data) => Blackjack::from_save(data, all_time),
        None => Blackjack::new("", all_time),
    }
}

/// A key as an upper-case letter, so h and H are the same. Enter, Escape and Backspace have
/// no letter; they count as "any other key".
fn letter(key: Key) -> char {
    match key {
        Key::Char(c) => upper_case(c),
        _ => ' ',
    }
}
