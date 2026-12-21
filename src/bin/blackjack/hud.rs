//! The HUD: which texts are on the screen, and where.
//!
//! Positions are in the engine's label units: the screen is 1920x1080, (0, 0)
//! is the top left corner. Texts that belong to a hand follow its cards.
//!
//! Some labels are buttons: each stands for the key written on it, and a click on it does
//! what that key does.

use blackjack::rules::{Blackjack, Phase};
use blackjack::stats::Stats;
use blackjack::table;
use loadoutlab_engine::glam::{Vec2, Vec3};
use loadoutlab_engine::{Anchor, Engine, Key, Label, Texts, ease_in_out};

use crate::Screen;
use crate::layout;
use crate::playback::{Glide, Playback, Shown};

/// The size of the letters.
const TEXT_SIZE: f32 = 36.0; // Größe aller Texte

/// The size of the letters of the title on the start screens.
const TITLE_SIZE: f32 = 64.0;

/// The size of the letters of the small stats box at the top right.
const BOX_SIZE: f32 = 28.0;

/// The table and the chips: top left.
const CHIPS: Vec2 = Vec2::new(40.0, 56.0);

/// A problem with saving: right below the chips.
const WARNING: Vec2 = Vec2::new(40.0, 132.0);

/// The title of the start screens: above the messages.
const TITLE: Vec2 = Vec2::new(960.0, 400.0);

/// Center of the messages on menu screens.
const MESSAGES: Vec2 = Vec2::new(960.0, 530.0);

/// The middle of the statistics.
const STATISTICS: Vec2 = Vec2::new(960.0, 520.0);

/// The middle of the bottom row of keys.
const KEYS: Vec2 = Vec2::new(960.0, 1024.0);

/// The right edge of the column at the top right: the buttons and the stats box.
const RIGHT_EDGE: f32 = 1880.0;

/// The space between the labels of the column at the top right.
const COLUMN_GAP: f32 = 10.0;

/// How far a row of keys lies above the next one.
const ROW_STEP: f32 = 70.0;

/// The space between two keys, and between the columns of the statistics.
const KEY_GAP: f32 = 16.0;

/// How far a lost result sinks before it has faded away.
const SINK: f32 = 120.0;

/// Below the middle of a hand's first two cards: there its bet stands.
const BELOW_CARDS: f32 = 42.0;

/// How many tables stand in one row of the table choice.
const TABLES_PER_ROW: usize = 5;

/// Stands behind the typed name, where the next letter will go.
const CURSOR: char = '|';

// Colors: red, green, blue and how solid, each from 0 to 1.

/// Normal text.
const WHITE: [f32; 4] = [1.0, 1.0, 1.0, 1.0];
/// The hand that is being played after a split, and the table the player sits at.
const GREEN: [f32; 4] = [0.15, 1.0, 0.3, 1.0]; // Farbe für aktive Hand
/// A lost result on its way down.
const RED: [f32; 4] = [1.0, 0.25, 0.2, 1.0];
/// What can't be used now: keys that aren't possible, hands that aren't being played.
const DIMMED: [f32; 4] = [1.0, 1.0, 1.0, 0.25];
/// The plate behind every text.
const PLATE: [f32; 4] = [0.0, 0.0, 0.0, 0.75];
/// The plate of the button under the mouse: lighter, as if it were lit.
pub const HOVER_PLATE: [f32; 4] = [0.3, 0.3, 0.3, 0.85];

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
    /// What it says, for example "(H) Hit".
    text: String,
    /// The key written on it; "(Any Key)" is the space bar.
    key: Key,
    /// The color of its letters.
    color: [f32; 4],
    /// True when it works right now; otherwise it is dimmed.
    possible: bool,
}

/// A button: white when it works right now, dimmed when it doesn't.
fn button(text: String, key: Key, possible: bool) -> KeyButton {
    let color = if possible { WHITE } else { DIMMED };
    KeyButton {
        text,
        key,
        color,
        possible,
    }
}

/// How a row of keys stands at the bottom.
#[derive(Clone, Copy)]
enum Align {
    /// In the middle of the screen: the start screens and the menus.
    Center,
    /// At the left edge: the table.
    Left,
}

/// A label the player can click.
pub struct Button {
    /// Its place in `Hud::labels`.
    pub label: usize,
    /// What a click does: the same as this key.
    pub key: Key,
    /// False when it is dimmed: it doesn't light up under the mouse, and a click says why
    /// it doesn't work ("You can't split now!").
    pub possible: bool,
}

/// Everything on the screen at this moment: the labels, and which of them are buttons.
#[derive(Default)]
pub struct Hud {
    /// All labels, in the order they are drawn (the last one on top).
    pub labels: Vec<Label>,
    /// The labels that are buttons.
    pub buttons: Vec<Button>,
}

impl Hud {
    /// A label that is only text.
    fn add(&mut self, label: Label) {
        self.labels.push(label);
    }

    /// A label that is a button for `key`.
    fn add_button(&mut self, label: Label, key: Key, possible: bool) {
        self.buttons.push(Button {
            label: self.labels.len(),
            key,
            possible,
        });
        self.labels.push(label);
    }
}

/// Everything the HUD needs to know about the game at this moment.
pub struct View<'a> {
    /// What the player looks at.
    pub screen: &'a Screen,
    /// True when the game started with a save (the name entry offers Esc then).
    pub has_save: bool,
    /// The rules: chips, tables, statistics and what they wait for.
    pub rules: &'a Blackjack,
    /// The table as the player sees it right now.
    pub playback: &'a Playback,
    /// Everything the game says.
    pub texts: &'a Texts,
}

/// All labels and buttons for this moment.
pub fn hud(engine: &Engine, view: &View) -> Hud {
    let (rules, texts) = (view.rules, view.texts);
    // "(Any Key)" buttons press the space bar.
    let any_key = Key::Char(' ');
    let mut hud = Hud::default();
    match view.screen {
        Screen::WelcomeBack => {
            let values = [
                ("name", rules.name().into()),
                ("chips", rules.chips().into()),
            ];
            let keys = vec![
                button(texts.get("key-continue"), any_key, true),
                button(texts.get("key-new-game"), Key::Char('N'), true),
            ];
            let text = texts.with("welcome-back", &values);
            start(&mut hud, engine, texts, text, keys);
        }
        Screen::NameEntry { name } => {
            let text = format!("{}\n{name}{CURSOR}", texts.get("ask-name"));
            let mut keys = vec![button(texts.get("key-ok"), Key::Enter, true)];
            if view.has_save {
                keys.push(button(texts.get("key-esc-back"), Key::Escape, true));
            }
            start(&mut hud, engine, texts, text, keys);
        }
        Screen::Table => table(&mut hud, engine, view),
        Screen::TableChoice => {
            hud.add(chips(view.playback, texts));
            let question = texts.get("choose-table");
            hud.add(label(question, MESSAGES, Anchor::Center, WHITE));
            key_rows(&mut hud, engine, table_keys(rules, texts), Align::Center);
        }
        Screen::Statistics { .. } => {
            hud.add(chips(view.playback, texts));
            for column in statistics(engine, rules, texts) {
                hud.add(column);
            }
            let back = vec![button(texts.get("key-back"), any_key, true)];
            key_rows(&mut hud, engine, vec![back], Align::Center);
        }
        Screen::Settings => {
            hud.add(chips(view.playback, texts));
            let title = texts.get("settings-title");
            hud.add(Label {
                size: TITLE_SIZE,
                ..label(title, MESSAGES, Anchor::Center, WHITE)
            });
            let keys = vec![
                button(texts.get("key-statistics"), Key::Char('I'), true),
                button(texts.get("key-back"), any_key, true),
            ];
            key_rows(&mut hud, engine, vec![keys], Align::Center);
        }
        Screen::QuitQuestion => {
            hud.add(chips(view.playback, texts));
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
            key_rows(&mut hud, engine, vec![keys], Align::Center);
        }
    }
    hud
}

/// The label for a problem with saving.
pub fn warning(text: &str) -> Label {
    label(text.to_string(), WARNING, Anchor::Left, WHITE)
}

/// A label in the look of this game.
fn label(text: String, position: Vec2, anchor: Anchor, color: [f32; 4]) -> Label {
    Label {
        text,
        position,
        anchor,
        size: TEXT_SIZE,
        color,
        plate: PLATE,
    }
}

/// A start screen: the title, its text below it, and its keys.
fn start(hud: &mut Hud, engine: &Engine, texts: &Texts, text: String, keys: Vec<KeyButton>) {
    hud.add(Label {
        size: TITLE_SIZE,
        ..label(texts.get("welcome"), TITLE, Anchor::Center, WHITE)
    });
    hud.add(label(text, MESSAGES, Anchor::Center, WHITE));
    key_rows(hud, engine, vec![keys], Align::Center);
}

/// The table and the chips, top left. Results still on their way aren't counted yet.
fn chips(playback: &Playback, texts: &Texts) -> Label {
    let shown = &playback.shown;
    let values = [
        ("table", shown.table.into()),
        ("chips", playback.shown_chips().into()),
    ];
    let text = texts.with("table-and-chips", &values);
    label(text, CHIPS, Anchor::Left, WHITE)
}

/// The table: chips, the column at the top right, totals, bets, messages, questions and keys.
fn table(hud: &mut Hud, engine: &Engine, view: &View) {
    let (rules, playback, texts) = (view.rules, view.playback, view.texts);
    let shown = &playback.shown;
    let chips = chips(playback, texts);
    // A win flies into the middle of the chips label.
    let total = chips.position + Vec2::new(engine.label_width(&chips) / 2.0, 0.0);
    hud.add(chips);
    top_right(hud, engine, rules, &shown.stats, texts);
    hud.labels.extend(dealer_total(engine, shown));
    hud.labels.extend(hand_labels(engine, shown, texts));
    for glide in &playback.glides {
        hud.add(glide_label(engine, glide, total));
    }

    let mut messages = shown.messages.clone();
    // The rules are already further while events are playing, so questions and keys wait.
    if !playback.is_running() {
        messages.extend(question(rules, texts));
        key_rows(hud, engine, keys(rules, texts), Align::Left);
    }
    if !messages.is_empty() {
        let mut message = label(messages.join("\n"), Vec2::ZERO, Anchor::Center, WHITE);
        // Grow upward above both action rows and keep long lines inside the left edge.
        let size = engine.label_size(&message);
        message.position = Vec2::new((CHIPS.x + size.x / 2.0).max(350.0), 914.0 - size.y / 2.0);
        hud.add(message);
    }
}

/// The column at the top right: the settings, the table choice, leaving the table, and below
/// them the small stats box of this game (as far as the player has seen it).
fn top_right(hud: &mut Hud, engine: &Engine, rules: &Blackjack, stats: &Stats, texts: &Texts) {
    let phase = rules.phase();
    let buttons = [
        button(texts.get("key-settings"), Key::Escape, true),
        // Tables change only between rounds; at game over the keys at the bottom decide.
        button(
            texts.get("key-tables"),
            Key::Char('T'),
            phase == Phase::Betting,
        ),
        button(
            texts.get("key-leave"),
            Key::Char('Q'),
            phase != Phase::GameOver,
        ),
    ];
    let place = Vec2::new(RIGHT_EDGE, 0.0);
    let mut labels: Vec<Label> = buttons
        .iter()
        .map(|button| label(button.text.clone(), place, Anchor::Right, button.color))
        .collect();
    labels.push(Label {
        size: BOX_SIZE,
        ..label(stats_box(stats, texts), place, Anchor::Right, WHITE)
    });
    one_below_the_other(engine, &mut labels, CHIPS.y);
    let stats_box = labels.pop();
    for (label, button) in labels.into_iter().zip(buttons) {
        // A dimmed one is no button here: its key means something else in this phase
        // (T says "no" to insurance, Q quits at game over).
        if button.possible {
            hud.add_button(label, button.key, true);
        } else {
            hud.add(label);
        }
    }
    hud.labels.extend(stats_box);
}

/// The small stats box: rounds and win rate, the biggest win and the win streak.
fn stats_box(stats: &Stats, texts: &Texts) -> String {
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
    .join("\n")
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
    Some(total_label(engine, total, last_card, WHITE))
}

/// Every player hand: its total next to the cards, and its bet or result in front of them.
fn hand_labels(engine: &Engine, shown: &Shown, texts: &Texts) -> Vec<Label> {
    let mut labels = Vec::new();
    let count = shown.hands.len();
    for (index, hand) in shown.hands.iter().enumerate() {
        // After a split the hand being played glows green and the others step back.
        let color = match shown.active {
            Some(active) if count > 1 && active == index => GREEN,
            Some(_) if count > 1 => DIMMED,
            _ => WHITE,
        };
        let cards = hand.hand.cards().len();
        if cards > 0 {
            let last_card = layout::player_card(count, index, cards - 1);
            labels.push(total_label(engine, hand.hand.total(), last_card, color));
        }
        let text = match &hand.result {
            Some(result) => result.clone(),
            None => texts.with("bet", &[("bet", hand.bet.into())]),
        };
        let position = bet_position(engine, count, index);
        labels.push(label(text, position, Anchor::Center, color));
    }
    labels
}

/// Where the bet of hand `hand` stands on the screen, when the player has `hands` hands.
fn bet_position(engine: &Engine, hands: usize, hand: usize) -> Vec2 {
    let front = layout::in_front(layout::player_card(hands, hand, 0));
    engine.screen_position(front) + Vec2::new(0.0, BELOW_CARDS)
}

/// A result number on its way out of its bet: a win flies to `total`, a loss sinks and fades.
fn glide_label(engine: &Engine, glide: &Glide, total: Vec2) -> Label {
    let start = bet_position(engine, glide.hands, glide.hand);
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

/// What the game asks the player right now; it stands below the messages.
fn question(rules: &Blackjack, texts: &Texts) -> Vec<String> {
    match rules.phase() {
        Phase::Betting => vec![texts.get("choose-bet")],
        Phase::MoveDownOffer { target } => {
            vec![texts.with("move-down", &[("table", target.into())])]
        }
        Phase::Insurance { cost } => vec![texts.with("insurance", &[("cost", cost.into())])],
        Phase::GameOver => vec![texts.get("game-over"), summary(rules, texts)],
        Phase::PlayerTurn { .. } | Phase::RoundOver => Vec::new(),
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
/// now are dimmed.
fn keys(rules: &Blackjack, texts: &Texts) -> Vec<Vec<KeyButton>> {
    let key =
        |name: &str, key: char, possible: bool| button(texts.get(name), Key::Char(key), possible);
    let no = button(texts.get("key-no"), Key::Char(' '), true);
    match rules.phase() {
        // The bets until they lie as chips on the table; T and I are at the top right.
        Phase::Betting => {
            let bets = table::bets(rules.table()).into_iter().zip('1'..='5');
            let bets = bets.map(|(bet, key)| {
                let values = [("key", key.to_string().into()), ("bet", bet.into())];
                let text = texts.with("key-bet", &values);
                button(text, Key::Char(key), bet <= rules.chips())
            });
            vec![bets.collect()]
        }
        Phase::MoveDownOffer { .. } | Phase::Insurance { .. } => {
            vec![vec![key("key-yes", 'Y', true), no]]
        }
        Phase::PlayerTurn { .. } => vec![
            vec![
                key("key-hit", 'H', true),
                key("key-stand", 'S', true),
                key("key-double", 'D', rules.can_double()),
            ],
            vec![
                key("key-surrender", 'R', rules.can_surrender()),
                key("key-split", 'P', rules.can_split()),
            ],
        ],
        Phase::RoundOver => vec![vec![key("key-next-round", ' ', true)]],
        Phase::GameOver => vec![vec![
            key("key-new-game", 'N', true),
            key("key-quit", ' ', true),
        ]],
    }
}

/// The keys of the table choice: every opened table with its bets, a few per row, the
/// player's table in green; "Back" alone at the bottom.
fn table_keys(rules: &Blackjack, texts: &Texts) -> Vec<Vec<KeyButton>> {
    let tables: Vec<KeyButton> = (1..=rules.highest_table())
        .map(|number| {
            let bets = table::bets(number);
            let key = table::key(number);
            let values = [
                ("key", key.to_string().into()),
                ("smallest", bets[0].into()),
                ("biggest", bets[4].into()),
            ];
            let mut button = button(texts.with("key-table", &values), Key::Char(key), true);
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
/// above it. Each row is centered on its own, or starts at the left edge.
fn key_rows(hud: &mut Hud, engine: &Engine, rows: Vec<Vec<KeyButton>>, align: Align) {
    let count = rows.len();
    for (index, row) in rows.into_iter().enumerate() {
        let y = KEYS.y - ROW_STEP * (count - 1 - index) as f32;
        let mut labels: Vec<Label> = row
            .iter()
            .map(|key| label(key.text.clone(), Vec2::new(0.0, y), Anchor::Left, key.color))
            .collect();
        let start = match align {
            Align::Center => KEYS.x - row_width(engine, &labels) / 2.0,
            Align::Left => CHIPS.x,
        };
        side_by_side(engine, &mut labels, start);
        for (label, key) in labels.into_iter().zip(row) {
            hud.add_button(label, key.key, key.possible);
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

/// Both statistics as three columns side by side: the names, this game and all time.
/// Labels center every line, so each column is a label of its own.
fn statistics(engine: &Engine, rules: &Blackjack, texts: &Texts) -> Vec<Label> {
    let names = STATS_ROWS.iter().map(|name| texts.get(name));
    let columns = [
        column(texts.get("stats-title"), names),
        column(
            texts.get("stats-this-game"),
            stats_values(rules.game_stats(), texts),
        ),
        column(
            texts.get("stats-all-time"),
            stats_values(rules.all_time_stats(), texts),
        ),
    ];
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
    [
        stats.rounds.to_string(),
        format!("{}/{}/{}", stats.wins, stats.losses, stats.pushes),
        win_rate(stats, texts),
        stats.biggest_win.to_string(),
        stats.biggest_loss.to_string(),
        stats.most_chips.to_string(),
        stats.longest_streak.to_string(),
        stats.blackjacks.to_string(),
        format!("{} ({})", stats.doubles, stats.doubles_won),
        stats.splits.to_string(),
        stats.surrenders.to_string(),
        stats.insurances.to_string(),
        stats.highest_table.to_string(),
    ]
}
