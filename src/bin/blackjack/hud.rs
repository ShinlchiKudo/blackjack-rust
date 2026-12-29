//! The HUD: which texts are on the screen, and where.
//!
//! Positions are in the engine's label units: the screen is 1920x1080, (0, 0)
//! is the top left corner. Texts that belong to a hand follow its cards, and what stands at the
//! edges of the table screen follows the edges of the window (see `Edges`).
//!
//! Some labels are buttons: each stands for a key, and a click on it does what that key does.
//! The buttons of the main menu and of the settings have no keys of their own. At the table the
//! buttons look raised (see `raised`).

mod raised;
mod settings_view;

use blackjack::rules::{Blackjack, Phase};
use blackjack::stats::Stats;
use blackjack::table;
use loadoutlab_engine::glam::{Vec2, Vec3};
use loadoutlab_engine::{
    Anchor, Engine, FontId, Key, Label, Picture, Plate, TextureId, ease_in_out,
};

use crate::keys::{Command, YES};
use crate::layout;
use crate::menu::{MenuItem, TableItem};
use crate::playback::{Glide, PUSH_FADES, Playback, Shown, Source, WORD_TIME, Word};
use crate::settings_menu::{KeyRow, Row, SettingsMenu};
use crate::texts::Texts;
use crate::{Screen, assets};

pub use settings_view::slider_at;

use raised::{Kind, State};

/// The size of the letters.
const TEXT_SIZE: f32 = 36.0; // Größe aller Texte

/// The size of the letters of the titles.
const TITLE_SIZE: f32 = 64.0;

/// The size of the letters of the small stats box. Bigger ones would touch the shoe.
const BOX_SIZE: f32 = 24.0;

/// How far everything at the edges of the window stays away from them.
const MARGIN: f32 = 16.0;

/// The table and the money at the top left: how far their middles lie below the margin, how far
/// the letters stay away from it, and how big the letters of the money are.
const TABLE_DOWN: f32 = 26.0;
const MONEY_DOWN: f32 = 76.0;
const MONEY_INSET: f32 = 8.0;
const MONEY_SIZE: f32 = 50.0;

/// A problem with saving: right below the money.
const WARNING_DOWN: f32 = 140.0;

/// The title of the main menu. Everything there starts at this left edge, beside the table.
const MENU_TITLE: Vec2 = Vec2::new(120.0, 250.0);

/// The first line below the title of the main menu.
const MENU_TEXT: f32 = 350.0;

/// The first button of the main menu, and the buttons of the name entry.
const MENU_BUTTONS: f32 = 480.0;
const NAME_BUTTONS: f32 = 580.0;

/// How far a button of the main menu lies below the one above it.
const MENU_STEP: f32 = 88.0;

/// The size of the letters on the buttons of the main menu.
const MENU_SIZE: f32 = 48.0;

/// The size of a button in the menu at the table. They stand in the middle of the screen.
const TABLE_MENU_BUTTON: Vec2 = Vec2::new(460.0, 80.0);

/// The first button of the menu at the table, and how far the next one lies below it.
const TABLE_MENU: Vec2 = Vec2::new(960.0, 390.0);
const TABLE_MENU_STEP: f32 = 94.0;

/// Center of the messages on menu screens.
const MESSAGES: Vec2 = Vec2::new(960.0, 530.0);

/// The lower edge of the messages at the table: under the discard pile, above the special
/// chips, the bets of split hands and the words beside them.
const MESSAGES_BOTTOM: f32 = 440.0;

/// The middle of "Choose your bet:", between the oval and the five chips.
const BET_PROMPT: Vec2 = Vec2::new(960.0, 640.0);

/// The middle of the statistics.
const STATISTICS: Vec2 = Vec2::new(960.0, 520.0);

/// The middle of the bottom row of keys.
const KEYS: Vec2 = Vec2::new(960.0, 1024.0);

/// The button for the tables: how big its picture is, how much of that is only shadow on every
/// side, how far the middle of the word lies above the middle, and how big the letters are.
const TABLES_PICTURE: Vec2 = Vec2::new(220.0, 400.0 / 3.0);
const TABLES_SHADOW: f32 = 12.0;
const TABLES_WORD_UP: f32 = 8.0;
const TABLES_WORD: f32 = 28.0;

/// The space between labels one below the other.
const COLUMN_GAP: f32 = 10.0;

/// How far a row of keys lies above the next one, and the same for the raised buttons.
const ROW_STEP: f32 = 70.0;
const RAISED_STEP: f32 = raised::HEIGHT + 9.0;

/// The space between two keys, and between the columns of the statistics.
const KEY_GAP: f32 = 16.0;

/// The size of the letters of the insurance: four short lines fit between chips and cards.
const INSURANCE_SIZE: f32 = 30.0;

/// Seconds "Push!" and "BlackJack!" need to slide out of the oval.
const WORD_SLIDE: f32 = 0.45;

/// How far a lost result sinks before it has faded away.
const SINK: f32 = 120.0;

/// Below the middle of a hand's first two cards: there its result stands.
const BELOW_CARDS: f32 = 42.0;

/// Below the middle of the insurance chip: there its result number starts.
const BELOW_INSURANCE: f32 = 62.0;

/// How many tables stand in one row of the table choice.
const TABLES_PER_ROW: usize = 5;

/// Stands behind the typed name, where the next letter will go.
const CURSOR: char = '|';

// Colors: red, green, blue and how solid, each from 0 to 1.

/// Normal text.
const WHITE: [f32; 4] = [1.0, 1.0, 1.0, 1.0];
/// The hand that is being played after a split, and the table the player sits at.
const GREEN: [f32; 4] = [0.15, 1.0, 0.3, 1.0]; // Farbe für aktive Hand
/// A lost result on its way down, and a total over 21.
const RED: [f32; 4] = [1.0, 0.25, 0.2, 1.0];
/// What can't be used now: keys that aren't possible, hands that aren't being played.
const DIMMED: [f32; 4] = [1.0, 1.0, 1.0, 0.25];
/// The money at the top left, and the word on the button for the tables.
const MONEY: [u8; 3] = [70, 205, 110];
/// "Push!" and "BlackJack!"
const ORANGE: [u8; 3] = [255, 140, 30];
const GOLD: [u8; 3] = [255, 200, 70];
const WORD_GOLD: [u8; 3] = [240, 200, 110];
/// The shadow behind text without a plate.
const SHADOW: [f32; 4] = [0.0, 0.0, 0.0, 0.6];
/// The plate behind most texts.
const PLATE: [f32; 4] = [0.0, 0.0, 0.0, 0.75];
/// Behind a text that stands on a plate of its own, like a row of the settings.
const NO_PLATE: [f32; 4] = [0.0; 4];
/// The plate of the button under the mouse: lighter, as if it were lit.
pub const HOVER_PLATE: [f32; 4] = [0.3, 0.3, 0.3, 0.85];
/// The chosen row of the settings or of the menu at the table. It is much bigger than other
/// buttons, so it needs less light.
pub const CHOSEN_ROW: [f32; 4] = [0.08, 0.08, 0.08, 0.9];

/// The rows of the statistics, top down; `stats_values` gives the numbers in the same order.
const STATS_ROWS: [&str; 13] = [
    "stats-rounds",
    "stats-won-lost-push",
    "stats-win-rate",
    "stats-biggest-win",
    "stats-biggest-loss",
    "stats-most-chips",
    "stats-longest-streak",
    "stats-blackjacks",
    "stats-doubles",
    "stats-splits",
    "stats-surrenders",
    "stats-insurances",
    "stats-highest-table",
];

/// A button before it has its place: its text, its key and its color.
#[derive(Clone)]
struct KeyButton {
    /// What it says, for example "Hit".
    text: String,
    /// The key it stands for; "Back" and "No" are the space bar.
    key: Key,
    /// The color of its letters.
    color: [f32; 4],
    /// True when it works right now; otherwise it is dimmed.
    possible: bool,
    /// How it looks as a raised button at the table.
    kind: Kind,
}

impl KeyButton {
    /// The same button in red.
    fn red(self) -> KeyButton {
        KeyButton {
            kind: Kind::Red,
            ..self
        }
    }
}

/// A button: white when it works right now, dimmed when it doesn't.
fn button(text: String, key: Key, possible: bool) -> KeyButton {
    let color = if possible { WHITE } else { DIMMED };
    KeyButton {
        text,
        key,
        color,
        possible,
        kind: Kind::Green,
    }
}

/// What a click on a button does.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Click {
    /// The same as this key.
    Key(Key),
    /// It chooses this button of the main menu.
    Item(MenuItem),
    /// It presses this button of the menu at the table.
    TableItem(TableItem),
    /// It presses this row of the settings.
    Row(Row),
    /// It changes the value of this row, one step to the right (`true`) or left.
    Step(Row, bool),
    /// It moves the slider of this row to the mouse, and drags it from there.
    Slider(Row),
    /// It presses this row on the page with the keys.
    KeyRow(KeyRow),
}

/// Where a button is.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Place {
    /// This one in `Hud::labels`.
    Label(usize),
    /// This one in `Hud::plates`.
    Plate(usize),
    /// A rectangle with this middle and this size. The button draws itself in every state, so
    /// nothing has to light it up.
    Area(Vec2, Vec2),
}

impl Place {
    /// True when this point lies in the rectangle of an `Area`.
    pub fn area_contains(self, point: Vec2) -> bool {
        matches!(self, Place::Area(center, size) if in_area(point, center, size))
    }
}

/// True when the point lies in the rectangle with this middle and this size.
fn in_area(point: Vec2, center: Vec2, size: Vec2) -> bool {
    (point - center).abs().cmple(size / 2.0).all()
}

/// A label or a plate the player can click.
pub struct Button {
    /// Where it is.
    pub place: Place,
    /// What a click does.
    pub click: Click,
    /// False when it is dimmed: it doesn't light up under the mouse, and a click says why
    /// it doesn't work ("You can't split now!").
    pub possible: bool,
}

/// Everything on the screen at this moment: the plates and labels, and which of them are
/// buttons.
#[derive(Default)]
pub struct Hud {
    /// The plates that are no part of a label. They lie under all labels.
    pub plates: Vec<Plate>,
    /// The pictures; they lie over the plates and under the labels.
    pub pictures: Vec<Picture>,
    /// All labels, in the order they are drawn (the last one on top).
    pub labels: Vec<Label>,
    /// The labels and plates that are buttons.
    pub buttons: Vec<Button>,
}

impl Hud {
    /// A label that is only text.
    fn add(&mut self, label: Label) {
        self.labels.push(label);
    }

    /// A text without a plate, with a shadow so it can be read on everything.
    fn add_with_shadow(&mut self, label: Label) {
        self.labels.push(Label {
            position: label.position + 2.0,
            color: [SHADOW[0], SHADOW[1], SHADOW[2], SHADOW[3] * label.color[3]],
            ..label.clone()
        });
        self.labels.push(label);
    }

    /// A label that is a button.
    fn add_button(&mut self, label: Label, click: Click, possible: bool) {
        self.buttons.push(Button {
            place: Place::Label(self.labels.len()),
            click,
            possible,
        });
        self.labels.push(label);
    }

    /// A plate that is a button.
    fn add_plate_button(&mut self, plate: Plate, click: Click, possible: bool) {
        self.buttons.push(Button {
            place: Place::Plate(self.plates.len()),
            click,
            possible,
        });
        self.plates.push(plate);
    }
}

/// Everything the HUD needs to know about the game at this moment.
pub struct View<'a> {
    /// What the player looks at.
    pub screen: &'a Screen,
    /// True when the player looks at the table from the outside, as in the main menu.
    pub outside: bool,
    /// True when there is a save to continue; a new game replaces it.
    pub has_save: bool,
    /// The rules: chips, tables, statistics and what they wait for.
    pub rules: &'a Blackjack,
    /// The table as the player sees it right now.
    pub playback: &'a Playback,
    /// Everything the game says.
    pub texts: &'a Texts,
    /// The settings, with the keys of the player.
    pub settings: &'a SettingsMenu,
    /// True when a chip is chosen; it stands upright on the table.
    pub chip_selected: bool,
    /// True while the game asks whether the player really wants to go all-in.
    pub asks_all_in: bool,
    /// The raised button the mouse holds down.
    pub held: Option<Click>,
    /// What the raised buttons and the money need from the assets.
    pub look: Look,
}

/// What the displays at the table load once.
#[derive(Debug, Clone, Copy, Default)]
pub struct Look {
    /// The font of the money and of the words from the oval.
    money: FontId,
    /// The small table on the button for the tables.
    tables: TextureId,
}

impl Look {
    /// Loads the second font and the picture. The font of all other texts must be loaded.
    pub fn load(engine: &mut Engine) -> Look {
        let money = engine
            .load_font(assets::path("fonts/NotoSerifDisplay-Black.ttf"))
            .expect("could not load the font of the money");
        let tables = engine
            .load_texture(assets::path("textures/table-button.png"))
            .expect("could not load the button for the tables");
        Look { money, tables }
    }
}

/// Where things at the edges of the window start: `MARGIN` inside of it, whatever its shape.
#[derive(Debug, Clone, Copy)]
struct Edges {
    top_left: Vec2,
    bottom_right: Vec2,
}

impl Edges {
    fn new(engine: &Engine) -> Edges {
        let (top_left, bottom_right) = engine.window_corners();
        Edges {
            top_left: top_left + MARGIN,
            bottom_right: bottom_right - MARGIN,
        }
    }
}

impl View<'_> {
    /// How the button with this place and this meaning looks right now.
    fn state(
        &self,
        engine: &Engine,
        possible: bool,
        click: Click,
        (center, size): (Vec2, Vec2),
    ) -> State {
        let under_mouse = engine
            .mouse()
            .is_some_and(|mouse| in_area(mouse, center, size));
        State::new(possible, under_mouse, self.held.map(|held| held == click))
    }
}

/// All labels and buttons for this moment.
pub fn hud(engine: &Engine, view: &View) -> Hud {
    let (rules, texts) = (view.rules, view.texts);
    // Any key leads back, so "Back" presses the space bar.
    let any_key = Key::Char(' ');
    let mut hud = Hud::default();
    match view.screen {
        // It has no texts, and the engine shows the video.
        Screen::Intro(_) => {}
        Screen::MainMenu => main_menu(&mut hud, view),
        Screen::NameEntry { name } => name_entry(&mut hud, engine, view, name),
        Screen::Table => table(&mut hud, engine, view),
        Screen::TableMenu => {
            money(&mut hud, engine, view);
            table_menu(&mut hud, texts);
        }
        Screen::TableChoice => {
            money(&mut hud, engine, view);
            let question = texts.get("choose-table");
            hud.add(label(question, MESSAGES, Anchor::Center, WHITE));
            key_rows(&mut hud, engine, table_keys(rules, texts));
        }
        Screen::Statistics { .. } => {
            if !view.outside {
                money(&mut hud, engine, view);
            }
            // Without a save there is no game these numbers could be about.
            let this_game = !view.outside || view.has_save;
            for column in statistics(engine, rules, texts, this_game) {
                hud.add(column);
            }
            let back = vec![button(texts.get("key-back"), any_key, true)];
            key_rows(&mut hud, engine, vec![back]);
        }
        Screen::Settings | Screen::Keys => {
            if !view.outside {
                money(&mut hud, engine, view);
            }
            if matches!(view.screen, Screen::Settings) {
                settings_view::list(&mut hud, engine, view);
            } else {
                settings_view::keys(&mut hud, engine, view);
            }
        }
        Screen::QuitQuestion { .. } => {
            money(&mut hud, engine, view);
            let mut text = texts.get("quit-question");
            // Leaving now is like closing the window: the bet on the table is gone.
            if matches!(
                rules.phase(),
                Phase::Insurance { .. } | Phase::PlayerTurn { .. }
            ) {
                text.push('\n');
                text.push_str(&texts.get("quit-loses-bet"));
            }
            hud.add(label(text, MESSAGES, Anchor::Center, WHITE));
            let keys = vec![
                button(texts.get("key-main-menu"), Key::Char('M'), true),
                button(texts.get("key-desktop"), Key::Char('D'), true),
                button(texts.get("key-back"), any_key, true),
            ];
            key_rows(&mut hud, engine, vec![keys]);
        }
    }
    hud
}

/// The label for a problem with saving.
pub fn warning(engine: &Engine, text: &str) -> Label {
    let place = Edges::new(engine).top_left + Vec2::Y * WARNING_DOWN;
    label(text.to_string(), place, Anchor::Left, WHITE)
}

/// A label in the look of this game.
fn label(text: String, position: Vec2, anchor: Anchor, color: [f32; 4]) -> Label {
    Label {
        text,
        position,
        anchor,
        size: TEXT_SIZE,
        font: FontId::default(),
        color,
        plate: PLATE,
    }
}

/// A text on a plate of its own that starts at `x`.
fn row_text(text: String, x: f32, y: f32, color: [f32; 4]) -> Label {
    Label {
        plate: NO_PLATE,
        ..label(text, Vec2::new(x, y), Anchor::Left, color)
    }
}

/// A text on a plate of its own with its middle at `x`.
fn centered(text: String, x: f32, y: f32, color: [f32; 4]) -> Label {
    Label {
        anchor: Anchor::Center,
        ..row_text(text, x, y, color)
    }
}

/// The menu at the table: buttons of the same width, one below the other.
fn table_menu(hud: &mut Hud, texts: &Texts) {
    for (index, item) in TableItem::ALL.into_iter().enumerate() {
        let center = TABLE_MENU + Vec2::Y * TABLE_MENU_STEP * index as f32;
        let plate = Plate {
            center,
            size: TABLE_MENU_BUTTON,
            color: PLATE,
            shades: None,
        };
        hud.add_plate_button(plate, Click::TableItem(item), true);
        hud.add(Label {
            size: MENU_SIZE,
            ..centered(texts.get(item.text()), center.x, center.y, WHITE)
        });
    }
}

/// The main menu: the title, whose game can go on, and the buttons one below the other.
fn main_menu(hud: &mut Hud, view: &View) {
    let (rules, texts) = (view.rules, view.texts);
    hud.add(menu_title(texts));
    if view.has_save {
        let values = [
            ("name", rules.name().into()),
            ("chips", rules.chips().into()),
        ];
        let place = Vec2::new(MENU_TITLE.x, MENU_TEXT);
        let text = texts.with("welcome-back", &values);
        hud.add(label(text, place, Anchor::Left, WHITE));
    }
    for (index, item) in MenuItem::ALL.into_iter().enumerate() {
        let possible = item.is_possible(view.has_save);
        let color = if possible { WHITE } else { DIMMED };
        let place = Vec2::new(MENU_TITLE.x, MENU_BUTTONS + MENU_STEP * index as f32);
        let button = Label {
            size: MENU_SIZE,
            ..label(texts.get(item.text()), place, Anchor::Left, color)
        };
        hud.add_button(button, Click::Item(item), possible);
    }
}

/// The name entry: the question, the name typed so far, and what happens to an old save.
fn name_entry(hud: &mut Hud, engine: &Engine, view: &View, name: &str) {
    let texts = view.texts;
    hud.add(menu_title(texts));
    let mut lines = vec![texts.get("ask-name"), format!("{name}{CURSOR}")];
    if view.has_save {
        lines.push(texts.get("save-replaced"));
    }
    let left = |text: String, y: f32| label(text, Vec2::new(MENU_TITLE.x, y), Anchor::Left, WHITE);
    let mut labels: Vec<Label> = lines.into_iter().map(|line| left(line, 0.0)).collect();
    one_below_the_other(engine, &mut labels, MENU_TEXT);
    hud.labels.extend(labels);
    let keys = [("key-ok", Key::Enter), ("key-esc-back", Key::Escape)];
    let mut buttons = keys.map(|(text, _)| left(texts.get(text), NAME_BUTTONS));
    side_by_side(engine, &mut buttons, MENU_TITLE.x);
    for (button, (_, key)) in buttons.into_iter().zip(keys) {
        hud.add_button(button, Click::Key(key), true);
    }
}

/// The title of the main menu and the name entry.
fn menu_title(texts: &Texts) -> Label {
    Label {
        size: TITLE_SIZE,
        ..label(texts.get("welcome"), MENU_TITLE, Anchor::Left, WHITE)
    }
}

/// What stands at the top left: the table, and below it the money. Results still on their way
/// aren't counted yet.
fn table_and_balance(playback: &Playback, texts: &Texts) -> [String; 2] {
    let table = [("table", playback.shown.table.into())];
    let balance = [("chips", playback.shown_chips().into())];
    [texts.with("table", &table), texts.with("balance", &balance)]
}

/// The table and the money at the top left, one below the other and without a plate. Returns
/// the middle of the money.
fn money(hud: &mut Hud, engine: &Engine, view: &View) -> Vec2 {
    let corner = Edges::new(engine).top_left;
    let [table, balance] = table_and_balance(view.playback, view.texts);
    let line = |text: String, down: f32, size: f32, font: FontId, color: [f32; 4]| {
        // Every label keeps some space around its text; here only the letters count.
        let x = MONEY_INSET - Label::PADDING.x * size;
        Label {
            size,
            font,
            ..row_text(text, corner.x + x, corner.y + down, color)
        }
    };
    let font = FontId::default();
    hud.add_with_shadow(line(table, TABLE_DOWN, TEXT_SIZE, font, WHITE));
    let color = raised::linear(MONEY);
    let balance = line(balance, MONEY_DOWN, MONEY_SIZE, view.look.money, color);
    let middle = balance.position + Vec2::X * engine.label_width(&balance) / 2.0;
    hud.add_with_shadow(balance);
    middle
}

/// The table: money, stats, totals, bets, messages, questions and keys.
fn table(hud: &mut Hud, engine: &Engine, view: &View) {
    let (playback, texts) = (view.playback, view.texts);
    let shown = &playback.shown;
    // A win flies into the middle of the money.
    let total = money(hud, engine, view);
    hud.add(stats_box(engine, &shown.stats, texts));
    tables_button(hud, engine, view);
    hud.labels.extend(dealer_total(engine, shown));
    hud.labels.extend(hand_labels(engine, shown));
    for word in words(engine, view) {
        hud.add_with_shadow(word);
    }
    hud.labels.extend(insurance(engine, view));
    for glide in playback.glides.iter().filter(|g| g.progress >= 0.0) {
        hud.add(glide_label(engine, glide, total));
    }

    let mut messages = shown.messages.clone();
    messages.extend_from_slice(&shown.notices);
    // The rules are already further while events are playing, so questions and keys wait.
    if !playback.is_running() {
        messages.extend(question(view));
        hud.labels.extend(bet_prompt(view));
        raised_rows(hud, engine, view);
    }
    if !messages.is_empty() {
        let mut message = label(messages.join("\n"), Vec2::ZERO, Anchor::Left, WHITE);
        // It grows upward, away from the cards.
        let height = engine.label_size(&message).y;
        let left = Edges::new(engine).top_left.x;
        message.position = Vec2::new(left, MESSAGES_BOTTOM - height / 2.0);
        hud.add(message);
    }
}

/// The button for the table choice, at the bottom right: a small picture of the table with the
/// word on its cloth.
fn tables_button(hud: &mut Hud, engine: &Engine, view: &View) {
    // Tables change only between rounds.
    let possible = view.rules.phase() == Phase::Betting && !view.asks_all_in;
    let key = view.settings.current.keys.letter(Command::Tables);
    let click = Click::Key(Key::Char(key));
    // The shadow around the table may reach into the margin.
    let size = TABLES_PICTURE - 2.0 * TABLES_SHADOW;
    let mut center = Edges::new(engine).bottom_right - size / 2.0;
    let state = view.state(engine, possible, click, (center, size));
    // Dimmed it is no button: its key means "no" to a question, or nothing at all.
    if possible {
        hud.buttons.push(Button {
            place: Place::Area(center, size),
            click,
            possible,
        });
    }
    let brightness = match state {
        State::Ready => 1.0,
        State::Lit => 1.35,
        State::Down => 0.85,
        State::Off => 0.2,
    };
    if state == State::Down {
        center.y += 3.0;
    }
    hud.pictures.push(Picture {
        texture: view.look.tables,
        center,
        size: TABLES_PICTURE,
        color: [brightness, brightness, brightness, 1.0],
    });
    let mut color = raised::linear(WORD_GOLD);
    if state == State::Off {
        color[3] = DIMMED[3];
    }
    let word = center - Vec2::Y * TABLES_WORD_UP;
    hud.add_with_shadow(Label {
        size: TABLES_WORD,
        ..centered(view.texts.get("tables"), word.x, word.y, color)
    });
}

/// The small stats box of this game at the top right, as far as the player has seen it.
fn stats_box(engine: &Engine, stats: &Stats, texts: &Texts) -> Label {
    let mut stats = Label {
        size: BOX_SIZE,
        ..label(stats_text(stats, texts), Vec2::ZERO, Anchor::Right, WHITE)
    };
    let height = engine.label_size(&stats).y;
    let edges = Edges::new(engine);
    stats.position = Vec2::new(edges.bottom_right.x, edges.top_left.y + height / 2.0);
    stats
}

/// What stands in the box, with an empty line in between: rounds and win rate, the biggest win
/// and the win streak.
fn stats_text(stats: &Stats, texts: &Texts) -> String {
    let rounds = [
        ("rounds", stats.rounds.into()),
        ("rate", win_rate(stats, texts).into()),
    ];
    let biggest = [("chips", stats.biggest_win.into())];
    let streak = [
        ("streak", stats.current_streak.into()),
        ("best", stats.longest_streak.into()),
    ];
    [
        texts.with("stats-box-rounds", &rounds),
        texts.with("stats-box-biggest", &biggest),
        texts.with("stats-box-streak", &streak),
    ]
    .join("\n\n")
}

/// Stacks labels from the top down, `COLUMN_GAP` apart; the first one's middle is at `first`.
fn one_below_the_other(engine: &Engine, labels: &mut [Label], first: f32) {
    let Some(height) = labels.first().map(|label| engine.label_size(label).y) else {
        return;
    };
    let mut top = first - height / 2.0;
    for label in labels {
        let height = engine.label_size(label).y;
        label.position.y = top + height / 2.0;
        top += height + COLUMN_GAP;
    }
}

/// The dealer's total, next to the cards. Only what the player can see counts.
fn dealer_total(engine: &Engine, shown: &Shown) -> Option<Label> {
    let cards = shown.dealer.cards();
    let first = cards.first()?;
    let total = if shown.hole_hidden {
        first.rank.value()
    } else {
        shown.dealer.total()
    };
    let last_card = layout::dealer_card(cards.len() - 1);
    let color = if shown.dealer.is_bust() { RED } else { WHITE };
    Some(total_label(engine, total, last_card, color))
}

/// The words of the settled hands: they slide out of the oval to the left, or after a split out
/// of the bet of their hand. "Push!" stays there and fades away, "BlackJack!" goes on to the
/// player beside the chips.
fn words(engine: &Engine, view: &View) -> Vec<Label> {
    let hands = &view.playback.shown.hands;
    let mut labels = Vec::new();
    for (index, hand) in hands.iter().enumerate() {
        let Some((word, seconds)) = hand.word.filter(|(_, seconds)| *seconds >= 0.0) else {
            continue;
        };
        let bet = layout::bet_place(hands.len(), index);
        let (name, color, chip, strength) = match word {
            Word::Push => ("push", ORANGE, bet, push_strength(seconds)),
            Word::Blackjack => match view.playback.leaving_bet() {
                Some(chip) => ("blackjack", GOLD, chip, 1.0),
                None => continue,
            },
        };
        let edge = bet - Vec3::X * layout::BETTING_WIDTH / 2.0;
        let mut word = Label {
            size: MONEY_SIZE,
            font: view.look.money,
            plate: NO_PLATE,
            ..label(
                view.texts.get(name),
                engine.screen_position(chip),
                Anchor::Center,
                raised::linear(color),
            )
        };
        let start = engine.screen_position(bet).x;
        let end = engine.screen_position(edge).x - engine.label_width(&word) / 2.0;
        let way = (seconds / WORD_SLIDE).min(1.0);
        word.position.x += (end - start) * ease_in_out(way);
        word.color[3] = way * strength;
        labels.push(word);
    }
    labels
}

/// How solid "Push!" still is after so many seconds, from 1 to 0.
fn push_strength(seconds: f32) -> f32 {
    ((WORD_TIME - seconds) / (WORD_TIME - PUSH_FADES)).clamp(0.0, 1.0)
}

/// The question for the insurance, and afterwards what became of it, in the same place.
fn insurance(engine: &Engine, view: &View) -> Option<Label> {
    let text = match view.rules.phase() {
        // The rules are already further while the cards still move.
        Phase::Insurance { cost } if !view.playback.is_running() => {
            view.texts.with("insurance", &[("cost", cost.into())])
        }
        _ => view.playback.shown.insurance.clone()?,
    };
    let position = engine.screen_position(layout::INSURANCE_TEXT);
    Some(Label {
        size: INSURANCE_SIZE,
        ..label(text, position, Anchor::Center, WHITE)
    })
}

/// Every player hand: its total next to the cards, red when it is over 21.
fn hand_labels(engine: &Engine, shown: &Shown) -> Vec<Label> {
    let mut labels = Vec::new();
    let count = shown.hands.len();
    for (index, hand) in shown.hands.iter().enumerate() {
        // After a split the hand being played glows green and the others step back.
        let color = match shown.active {
            _ if hand.hand.is_bust() => RED,
            Some(active) if count > 1 && active == index => GREEN,
            Some(_) if count > 1 => DIMMED,
            _ => WHITE,
        };
        let cards = hand.hand.cards().len();
        if cards == 0 {
            continue;
        }
        let last_card = layout::player_card(count, index, cards - 1);
        labels.push(total_label(engine, hand.hand.total(), last_card, color));
    }
    labels
}

/// Where the result of hand `hand` stands on the screen, when the player has `hands` hands.
fn result_position(engine: &Engine, hands: usize, hand: usize) -> Vec2 {
    let front = layout::in_front(layout::player_card(hands, hand, 0));
    engine.screen_position(front) + Vec2::new(0.0, BELOW_CARDS)
}

/// A result number on its way from its bet: a win flies to `total`, a loss sinks and fades.
fn glide_label(engine: &Engine, glide: &Glide, total: Vec2) -> Label {
    let start = match glide.from {
        Source::Hand { hand, hands } => result_position(engine, hands, hand),
        Source::Insurance => {
            engine.screen_position(layout::INSURANCE) + Vec2::new(0.0, BELOW_INSURANCE)
        }
    };
    let part = ease_in_out(glide.progress);
    if glide.win {
        let position = start.lerp(total, part);
        label(glide.text.clone(), position, Anchor::Center, GREEN)
    } else {
        let position = start + Vec2::new(0.0, SINK * part);
        let mut label = label(glide.text.clone(), position, Anchor::Center, RED);
        // Letters and plate fade away together.
        label.color[3] *= 1.0 - part;
        label.plate[3] *= 1.0 - part;
        label
    }
}

/// A hand's total, to the right of its last card.
fn total_label(engine: &Engine, total: u32, last_card: Vec3, color: [f32; 4]) -> Label {
    let position = engine.screen_position(layout::beside(last_card)) + Vec2::new(14.0, 0.0);
    label(total.to_string(), position, Anchor::Left, color)
}

/// "Choose your bet:" right above the five chips. An upright chip already shows that it is time
/// to bet, and at the last chance the five are gone.
fn bet_prompt(view: &View) -> Option<Label> {
    let rules = view.rules;
    let waits = rules.phase() == Phase::Betting && !view.asks_all_in && !view.chip_selected;
    (waits && !rules.is_last_chance()).then(|| {
        let text = view.texts.get("choose-bet");
        label(text, BET_PROMPT, Anchor::Center, WHITE)
    })
}

/// What the game asks the player right now; it stands below the messages.
fn question(view: &View) -> Vec<String> {
    let (rules, texts) = (view.rules, view.texts);
    match rules.phase() {
        Phase::Betting if view.asks_all_in => {
            vec![texts.with("all-in-question", &[("chips", rules.chips().into())])]
        }
        Phase::Betting if rules.is_last_chance() => vec![texts.get("last-chance")],
        Phase::MoveDownOffer { target } => {
            vec![texts.with("move-down", &[("table", target.into())])]
        }
        Phase::GameOver => vec![texts.get("game-over"), summary(rules, texts)],
        // The bet and the insurance have a place of their own (see `bet_prompt` and
        // `insurance`).
        Phase::Betting | Phase::Insurance { .. } | Phase::PlayerTurn { .. } | Phase::RoundOver => {
            Vec::new()
        }
    }
}

/// A short look back at the game that just ended.
fn summary(rules: &Blackjack, texts: &Texts) -> String {
    let stats = rules.game_stats();
    let values = [
        ("rounds", stats.rounds.into()),
        ("won", stats.win_rate().unwrap_or(0).into()),
        ("biggest", stats.biggest_win.into()),
        ("most", stats.most_chips.into()),
        ("streak", stats.longest_streak.into()),
    ];
    texts.with("game-summary", &values)
}

/// The buttons of this moment at the table, in rows; the ones that aren't possible right
/// now are dimmed. Surrender and No are red.
fn keys(view: &View) -> Vec<Vec<KeyButton>> {
    let (rules, texts) = (view.rules, view.texts);
    let key =
        |name: &str, key: char, possible: bool| button(texts.get(name), Key::Char(key), possible);
    // The keys the player can choose.
    let command = |name: &str, command: Command, possible: bool| {
        key(name, view.settings.current.keys.letter(command), possible)
    };
    let no = button(texts.get("key-no"), Key::Char(' '), true).red();
    match rules.phase() {
        Phase::Betting if view.asks_all_in => vec![vec![key("key-yes", YES, true), no]],
        // The chips on the table are the buttons, and any click or key starts the next round.
        Phase::Betting | Phase::RoundOver => Vec::new(),
        Phase::MoveDownOffer { .. } | Phase::Insurance { .. } => {
            vec![vec![key("key-yes", YES, true), no]]
        }
        Phase::PlayerTurn { .. } => vec![
            vec![
                command("key-hit", Command::Hit, true),
                command("key-stand", Command::Stand, true),
                command("key-double", Command::Double, rules.can_double()),
            ],
            vec![
                command("key-surrender", Command::Surrender, rules.can_surrender()).red(),
                command("key-split", Command::Split, rules.can_split()),
            ],
        ],
        Phase::GameOver => vec![vec![
            key("key-new-game", 'N', true),
            key("key-main-menu", 'M', true),
        ]],
    }
}

/// The keys of the table choice: every opened table with its bets, a few per row, the
/// player's table in green; "Back" alone at the bottom.
fn table_keys(rules: &Blackjack, texts: &Texts) -> Vec<Vec<KeyButton>> {
    let tables: Vec<KeyButton> = (1..=rules.highest_table())
        .map(|number| {
            let bets = table::bets(number);
            let key = Key::Char(table::key(number));
            let values = [
                ("table", number.into()),
                ("smallest", bets[0].into()),
                ("biggest", bets[4].into()),
            ];
            let mut button = button(texts.with("key-table", &values), key, true);
            if number == rules.table() {
                button.color = GREEN;
            }
            button
        })
        .collect();
    let mut rows: Vec<Vec<KeyButton>> = tables.chunks(TABLES_PER_ROW).map(<[_]>::to_vec).collect();
    rows.push(vec![button(texts.get("key-back"), Key::Char(' '), true)]);
    rows
}

/// Rows of buttons at the bottom: the last row lies at the bottom edge, the ones before it
/// above it. Each row is centered on its own.
fn key_rows(hud: &mut Hud, engine: &Engine, rows: Vec<Vec<KeyButton>>) {
    let count = rows.len();
    for (index, row) in rows.into_iter().enumerate() {
        let y = KEYS.y - ROW_STEP * (count - 1 - index) as f32;
        let mut labels: Vec<Label> = row
            .iter()
            .map(|key| label(key.text.clone(), Vec2::new(0.0, y), Anchor::Left, key.color))
            .collect();
        let start = KEYS.x - row_width(engine, &labels) / 2.0;
        side_by_side(engine, &mut labels, start);
        for (label, key) in labels.into_iter().zip(row) {
            hud.add_button(label, Click::Key(key.key), key.possible);
        }
    }
}

/// The buttons at the table, in rows at the bottom left. They look raised and go down under the
/// mouse.
fn raised_rows(hud: &mut Hud, engine: &Engine, view: &View) {
    let edges = Edges::new(engine);
    let rows = keys(view);
    let count = rows.len();
    for (index, row) in rows.into_iter().enumerate() {
        let below = RAISED_STEP * (count - 1 - index) as f32;
        let y = edges.bottom_right.y - raised::HEIGHT / 2.0 - below;
        let mut x = edges.top_left.x;
        for key in row {
            let size = Vec2::new(raised::width(engine, &key.text), raised::HEIGHT);
            let center = Vec2::new(x + size.x / 2.0, y);
            let click = Click::Key(key.key);
            let state = view.state(engine, key.possible, click, (center, size));
            let layers = (&mut hud.plates, &mut hud.labels);
            raised::draw(layers, &key.text, (center, size), key.kind, state);
            hud.buttons.push(Button {
                place: Place::Area(center, size),
                click,
                possible: key.possible,
            });
            x += size.x + KEY_GAP;
        }
    }
}

/// How wide a row of labels is, with the gaps between them.
fn row_width(engine: &Engine, labels: &[Label]) -> f32 {
    let widths: f32 = labels.iter().map(|label| engine.label_width(label)).sum();
    widths + KEY_GAP * labels.len().saturating_sub(1) as f32
}

/// Puts labels with `Anchor::Left` side by side, the first one starting at `start`.
fn side_by_side(engine: &Engine, labels: &mut [Label], start: f32) {
    let mut x = start;
    for label in labels {
        label.position.x = x;
        x += engine.label_width(label) + KEY_GAP;
    }
}

/// The statistics as columns side by side: the names, this game (if there is one) and all
/// time. Labels center every line, so each column is a label of its own.
fn statistics(engine: &Engine, rules: &Blackjack, texts: &Texts, this_game: bool) -> Vec<Label> {
    let names = STATS_ROWS.iter().map(|name| texts.get(name));
    let mut columns = vec![column(texts.get("stats-title"), names)];
    if this_game {
        let values = stats_values(rules.game_stats(), texts);
        columns.push(column(texts.get("stats-this-game"), values));
    }
    let values = stats_values(rules.all_time_stats(), texts);
    columns.push(column(texts.get("stats-all-time"), values));
    let mut labels: Vec<Label> = columns
        .into_iter()
        .map(|text| label(text, STATISTICS, Anchor::Left, WHITE))
        .collect();
    let start = STATISTICS.x - row_width(engine, &labels) / 2.0;
    side_by_side(engine, &mut labels, start);
    labels
}

/// One column of the statistics: its heading, then one line per row.
fn column(heading: String, lines: impl IntoIterator<Item = String>) -> String {
    let mut text = heading;
    for line in lines {
        text.push('\n');
        text.push_str(&line);
    }
    text
}

/// The win rate as a text: "47%", or "–" before the first round.
fn win_rate(stats: &Stats, texts: &Texts) -> String {
    match stats.win_rate() {
        Some(percent) => texts.with("stats-percent", &[("percent", percent.into())]),
        None => texts.get("stats-none"),
    }
}

/// The numbers of one set of statistics, in the order of `STATS_ROWS`.
fn stats_values(stats: &Stats, texts: &Texts) -> [String; 13] {
    let money = |amount: u32| texts.with("money", &[("amount", amount.into())]);
    [
        stats.rounds.to_string(),
        format!("{}/{}/{}", stats.wins, stats.losses, stats.pushes),
        win_rate(stats, texts),
        money(stats.biggest_win),
        money(stats.biggest_loss),
        money(stats.most_chips),
        stats.longest_streak.to_string(),
        stats.blackjacks.to_string(),
        format!("{} ({})", stats.doubles, stats.doubles_won),
        stats.splits.to_string(),
        stats.surrenders.to_string(),
        stats.insurances.to_string(),
        stats.highest_table.to_string(),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::keys::Keys;
    use crate::settings::{Language, Settings};
    use blackjack::rules::Action;

    /// The English texts and the settings of a first start.
    fn english() -> (Texts, SettingsMenu) {
        let settings = Settings::first(Some("en"));
        let texts = Texts::load(Language::English, &settings.keys);
        (texts, SettingsMenu::new(settings))
    }

    #[test]
    fn an_upright_chip_replaces_the_prompt() {
        let (texts, settings) = english();
        let rules = Blackjack::new("Flo", Stats::default());
        let playback = Playback::new(&rules);
        let mut view = View {
            screen: &Screen::Table,
            outside: false,
            has_save: false,
            rules: &rules,
            playback: &playback,
            texts: &texts,
            settings: &settings,
            chip_selected: false,
            asks_all_in: false,
            held: None,
            look: Look::default(),
        };
        let prompt = |view: &View| bet_prompt(view).map(|label| label.text);
        assert_eq!(prompt(&view).as_deref(), Some("Choose your bet:"));
        assert!(question(&view).is_empty());
        view.chip_selected = true;
        assert_eq!(prompt(&view), None);
        // The question about the all-in stands alone, too.
        view.chip_selected = false;
        view.asks_all_in = true;
        assert_eq!(prompt(&view), None);
    }

    #[test]
    fn the_menu_greets_a_saved_player_and_dims_what_does_not_work() {
        let (texts, settings) = english();
        let rules = Blackjack::new("Flo", Stats::default());
        let playback = Playback::for_menu(&rules);
        for (has_save, lines) in [(true, 2), (false, 1)] {
            let view = View {
                screen: &Screen::MainMenu,
                outside: true,
                has_save,
                rules: &rules,
                playback: &playback,
                texts: &texts,
                settings: &settings,
                chip_selected: false,
                asks_all_in: false,
                held: None,
                look: Look::default(),
            };
            let mut hud = Hud::default();
            main_menu(&mut hud, &view);
            assert_eq!(hud.labels.len(), lines + MenuItem::ALL.len());
            let greeted = hud.labels.iter().any(|label| label.text.contains("Flo"));
            assert_eq!(greeted, has_save);
            for (button, item) in hud.buttons.iter().zip(MenuItem::ALL) {
                assert_eq!(button.click, Click::Item(item));
                assert_eq!(button.possible, item.is_possible(has_save));
                let Place::Label(label) = button.place else {
                    panic!("the buttons of the main menu are labels");
                };
                let label = &hud.labels[label];
                assert_eq!(label.color == DIMMED, !button.possible);
                // The buttons show no keys.
                assert!(!label.text.contains('('));
            }
        }
    }

    #[test]
    fn the_all_in_question_names_all_chips_and_offers_yes_and_no() {
        let (texts, settings) = english();
        let rules = Blackjack::new("Flo", Stats::default());
        let playback = Playback::new(&rules);
        let mut view = View {
            screen: &Screen::Table,
            outside: false,
            has_save: false,
            rules: &rules,
            playback: &playback,
            texts: &texts,
            settings: &settings,
            chip_selected: true,
            asks_all_in: false,
            held: None,
            look: Look::default(),
        };
        let buttons = |view: &View| -> Vec<String> {
            keys(view)
                .concat()
                .into_iter()
                .map(|key| key.text)
                .collect()
        };
        // The gold chip on the table is the button for it.
        assert!(buttons(&view).is_empty());
        view.asks_all_in = true;
        assert_eq!(
            question(&view),
            ["Do you really want to go all-in\nwith $1000?"]
        );
        assert_eq!(buttons(&view), ["Yes", "No"]);
    }

    /// A game in which the player has to choose what to do with the first hand.
    fn in_a_turn() -> Blackjack {
        // A Blackjack or an ace of the dealer needs another try.
        std::iter::repeat_with(|| {
            let mut rules = Blackjack::new("Flo", Stats::default());
            rules.apply(Action::Bet(1)).expect("the first bet fits");
            rules
        })
        .find(|rules| matches!(rules.phase(), Phase::PlayerTurn { .. }))
        .expect("the tries never end")
    }

    #[test]
    fn a_button_presses_the_key_of_the_player_without_showing_it() {
        let mut settings = Settings::first(Some("en"));
        assert!(settings.keys.set(Command::Hit, 'x'));
        assert_ne!(settings.keys, Keys::default());
        let texts = Texts::load(settings.language, &settings.keys);
        let settings = SettingsMenu::new(settings);
        let rules = in_a_turn();
        let playback = Playback::new(&rules);
        let view = View {
            screen: &Screen::Table,
            outside: false,
            has_save: false,
            rules: &rules,
            playback: &playback,
            texts: &texts,
            settings: &settings,
            chip_selected: false,
            asks_all_in: false,
            held: None,
            look: Look::default(),
        };
        let hit = &keys(&view)[0][0];
        assert_eq!(hit.text, "Hit");
        assert_eq!(hit.key, Key::Char('X'));
    }

    #[test]
    fn push_is_solid_until_it_fades() {
        assert_eq!(push_strength(0.0), 1.0);
        assert_eq!(push_strength(PUSH_FADES), 1.0);
        assert!((push_strength((PUSH_FADES + WORD_TIME) / 2.0) - 0.5).abs() < 0.001);
        assert_eq!(push_strength(WORD_TIME + 1.0), 0.0);
    }

    #[test]
    fn the_table_choice_shows_the_number_of_the_table() {
        let (texts, _) = english();
        let rules = Blackjack::new("Flo", Stats::default());
        let rows = table_keys(&rules, &texts);
        assert_eq!(rows[0][0].text, "1 · $20–$300");
        assert_eq!(rows[0][0].key, Key::Char('1'));
        assert_eq!(rows[1][0].text, "Back");
    }

    #[test]
    fn money_has_the_sign_of_the_language() {
        for (language, bet, loss, balance) in [
            (Language::English, "$100", "−$100", ["Table 1", "$1000"]),
            (Language::German, "100 €", "−100 €", ["Tisch 1", "1000 €"]),
        ] {
            let texts = Texts::load(language, &Keys::default());
            assert_eq!(texts.with("bet", &[("bet", 100.into())]), bet);
            assert_eq!(texts.with("loss", &[("chips", 100.into())]), loss);
            let rules = Blackjack::new("Flo", Stats::default());
            assert_eq!(table_and_balance(&Playback::new(&rules), &texts), balance);
        }
    }
}
