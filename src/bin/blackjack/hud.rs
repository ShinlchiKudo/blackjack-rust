//! The HUD: which texts are on the screen, and where.
//!
//! Positions are in the engine's label units: the screen is 1920x1080, (0, 0)
//! is the top left corner. Texts that belong to a hand follow its cards.

use blackjack::rules::{Blackjack, Phase};
use blackjack::stats::Stats;
use blackjack::table;
use loadoutlab_engine::glam::{Vec2, Vec3};
use loadoutlab_engine::{Anchor, Engine, Label, Texts, ease_in_out};

use crate::Screen;
use crate::layout;
use crate::playback::{Glide, Playback, Shown};

/// The size of the letters.
const TEXT_SIZE: f32 = 36.0; // Größe aller Texte

/// The size of the letters of the title on the start screens.
const TITLE_SIZE: f32 = 64.0;

/// The table and the chips: top left.
const CHIPS: Vec2 = Vec2::new(40.0, 56.0);

/// A problem with saving: right below the chips.
const WARNING: Vec2 = Vec2::new(40.0, 132.0);

/// The title of the start screens: above the messages.
const TITLE: Vec2 = Vec2::new(960.0, 400.0);

/// The messages: in the middle, between the dealer's and the player's cards.
const MESSAGES: Vec2 = Vec2::new(960.0, 530.0);

/// The middle of the statistics.
const STATISTICS: Vec2 = Vec2::new(960.0, 520.0);

/// The middle of the bottom row of keys.
const KEYS: Vec2 = Vec2::new(960.0, 1024.0);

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

/// A key in a row of keys: its text and its color.
type KeyLabel = (String, [f32; 4]);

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

/// All labels for this moment.
pub fn labels(engine: &Engine, view: &View) -> Vec<Label> {
    let texts = view.texts;
    match view.screen {
        Screen::WelcomeBack => {
            let values = [
                ("name", view.rules.name().into()),
                ("chips", view.rules.chips().into()),
            ];
            let keys = vec![
                (texts.get("key-continue"), WHITE),
                (texts.get("key-new-game"), WHITE),
            ];
            start(engine, texts, texts.with("welcome-back", &values), keys)
        }
        Screen::NameEntry { name } => {
            let text = format!("{}\n{name}{CURSOR}", texts.get("ask-name"));
            let mut keys = vec![(texts.get("key-ok"), WHITE)];
            if view.has_save {
                keys.push((texts.get("key-esc-back"), WHITE));
            }
            start(engine, texts, text, keys)
        }
        Screen::Table => table(engine, view),
        Screen::TableChoice => {
            let mut labels = vec![chips(view.playback, texts)];
            let question = texts.get("choose-table");
            labels.push(label(question, MESSAGES, Anchor::Center, WHITE));
            labels.extend(key_rows(engine, table_keys(view.rules, texts)));
            labels
        }
        Screen::Statistics => {
            let mut labels = vec![chips(view.playback, texts)];
            labels.extend(statistics(engine, view.rules, texts));
            let back = vec![(texts.get("key-back"), WHITE)];
            labels.extend(key_rows(engine, vec![back]));
            labels
        }
    }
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
fn start(engine: &Engine, texts: &Texts, text: String, keys: Vec<KeyLabel>) -> Vec<Label> {
    let title = Label {
        size: TITLE_SIZE,
        ..label(texts.get("welcome"), TITLE, Anchor::Center, WHITE)
    };
    let mut labels = vec![title, label(text, MESSAGES, Anchor::Center, WHITE)];
    labels.extend(key_rows(engine, vec![keys]));
    labels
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

/// The table: chips, totals, bets, messages, questions and keys.
fn table(engine: &Engine, view: &View) -> Vec<Label> {
    let (rules, playback, texts) = (view.rules, view.playback, view.texts);
    let shown = &playback.shown;
    let chips = chips(playback, texts);
    // A win flies into the middle of the chips label.
    let total = chips.position + Vec2::new(engine.label_width(&chips) / 2.0, 0.0);
    let mut labels = vec![chips];
    labels.extend(dealer_total(engine, shown));
    labels.extend(hand_labels(engine, shown, texts));
    labels.extend(
        playback
            .glides
            .iter()
            .map(|glide| glide_label(engine, glide, total)),
    );

    let mut messages = shown.messages.clone();
    // The rules are already further while events are playing, so questions and keys wait.
    if !playback.is_running() {
        messages.extend(question(rules, texts));
        labels.extend(key_rows(engine, vec![keys(rules, texts)]));
    }
    if !messages.is_empty() {
        let text = messages.join("\n");
        labels.push(label(text, MESSAGES, Anchor::Center, WHITE));
    }
    labels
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

/// The keys of this moment at the table; keys that aren't possible right now are dimmed.
fn keys(rules: &Blackjack, texts: &Texts) -> Vec<KeyLabel> {
    let key = |name: &str, possible: bool| (texts.get(name), if possible { WHITE } else { DIMMED });
    match rules.phase() {
        Phase::Betting => {
            let bets = table::bets(rules.table()).into_iter().enumerate();
            let mut keys: Vec<KeyLabel> = bets
                .map(|(index, bet)| {
                    let values = [("key", (index + 1).into()), ("bet", bet.into())];
                    let color = if bet <= rules.chips() { WHITE } else { DIMMED };
                    (texts.with("key-bet", &values), color)
                })
                .collect();
            keys.push(key("key-change-table", true));
            keys.push(key("key-stats", true));
            keys
        }
        Phase::MoveDownOffer { .. } | Phase::Insurance { .. } => {
            vec![key("key-yes", true), key("key-no", true)]
        }
        Phase::PlayerTurn { .. } => vec![
            key("key-hit", true),
            key("key-stand", true),
            key("key-double", rules.can_double()),
            key("key-surrender", rules.can_surrender()),
            key("key-split", rules.can_split()),
        ],
        Phase::RoundOver => vec![key("key-next-round", true)],
        Phase::GameOver => vec![key("key-new-game", true), key("key-quit", true)],
    }
}

/// The keys of the table choice: every opened table with its bets, a few per row, the
/// player's table in green; "Back" alone at the bottom.
fn table_keys(rules: &Blackjack, texts: &Texts) -> Vec<Vec<KeyLabel>> {
    let tables: Vec<KeyLabel> = (1..=rules.highest_table())
        .map(|number| {
            let bets = table::bets(number);
            let values = [
                ("key", table::key(number).to_string().into()),
                ("smallest", bets[0].into()),
                ("biggest", bets[4].into()),
            ];
            let color = if number == rules.table() {
                GREEN
            } else {
                WHITE
            };
            (texts.with("key-table", &values), color)
        })
        .collect();
    let mut rows: Vec<Vec<KeyLabel>> = tables.chunks(TABLES_PER_ROW).map(<[_]>::to_vec).collect();
    rows.push(vec![(texts.get("key-back"), WHITE)]);
    rows
}

/// Rows of keys at the bottom: the last row lies at the bottom edge, the ones before it
/// above it. Each row is centered on its own.
fn key_rows(engine: &Engine, rows: Vec<Vec<KeyLabel>>) -> Vec<Label> {
    let mut labels = Vec::new();
    let count = rows.len();
    for (index, row) in rows.into_iter().enumerate() {
        let y = KEYS.y - ROW_STEP * (count - 1 - index) as f32;
        let mut keys: Vec<Label> = row
            .into_iter()
            .map(|(text, color)| label(text, Vec2::new(KEYS.x, y), Anchor::Left, color))
            .collect();
        side_by_side(engine, &mut keys, KEYS.x);
        labels.extend(keys);
    }
    labels
}

/// Puts labels with `Anchor::Left` side by side, the whole row centered on `middle`.
fn side_by_side(engine: &Engine, labels: &mut [Label], middle: f32) {
    let widths: Vec<f32> = labels
        .iter()
        .map(|label| engine.label_width(label))
        .collect();
    let gaps = KEY_GAP * labels.len().saturating_sub(1) as f32;
    // Start half the row's width left of the middle, then go on label by label.
    let mut x = middle - (widths.iter().sum::<f32>() + gaps) / 2.0;
    for (label, width) in labels.iter_mut().zip(widths) {
        label.position.x = x;
        x += width + KEY_GAP;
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
    side_by_side(engine, &mut labels, STATISTICS.x);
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

/// The numbers of one set of statistics, in the order of `STATS_ROWS`.
fn stats_values(stats: &Stats, texts: &Texts) -> [String; 13] {
    let win_rate = match stats.win_rate() {
        Some(percent) => texts.with("stats-percent", &[("percent", percent.into())]),
        None => texts.get("stats-none"),
    };
    [
        stats.rounds.to_string(),
        format!("{}/{}/{}", stats.wins, stats.losses, stats.pushes),
        win_rate,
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
