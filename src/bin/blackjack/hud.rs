//! The HUD: which texts are on the screen, and where.
//!
//! Positions are in the engine's label units: the screen is 1920x1080, (0, 0)
//! is the top left corner. Texts that belong to a hand follow its cards.

use blackjack::rules::{Blackjack, Phase};
use blackjack::table;
use loadoutlab_engine::glam::{Vec2, Vec3};
use loadoutlab_engine::{Anchor, Engine, Label, Texts};

use crate::layout;
use crate::playback::{Playback, Shown};

/// The size of the letters.
const TEXT_SIZE: f32 = 36.0; // Größe aller Texte

/// The table and the chips: top left.
const CHIPS: Vec2 = Vec2::new(40.0, 56.0);

/// A problem with saving: right below the chips.
const WARNING: Vec2 = Vec2::new(40.0, 132.0);

/// The messages: in the middle, between the dealer's and the player's cards.
const MESSAGES: Vec2 = Vec2::new(960.0, 530.0);

/// The middle of the row of keys at the bottom.
const KEYS: Vec2 = Vec2::new(960.0, 1024.0);

/// The space between two keys.
const KEY_GAP: f32 = 16.0;

// Colors: red, green, blue and how solid, each from 0 to 1.

/// Normal text.
const WHITE: [f32; 4] = [1.0, 1.0, 1.0, 1.0];
/// The hand that is being played after a split.
const GREEN: [f32; 4] = [0.15, 1.0, 0.3, 1.0]; // Farbe für aktive Hand
/// What can't be used now: keys that aren't possible, hands that aren't being played.
const DIMMED: [f32; 4] = [1.0, 1.0, 1.0, 0.25];
/// The plate behind every text.
const PLATE: [f32; 4] = [0.0, 0.0, 0.0, 0.75];

/// All labels for this moment.
pub fn labels(
    engine: &Engine,
    rules: &Blackjack,
    playback: &Playback,
    texts: &Texts,
) -> Vec<Label> {
    let shown = &playback.shown;
    let values = [("table", shown.table.into()), ("chips", shown.chips.into())];
    let chips = texts.with("table-and-chips", &values);
    let mut labels = vec![label(chips, CHIPS, Anchor::Left, WHITE)];
    labels.extend(dealer_total(engine, shown));
    labels.extend(hand_labels(engine, shown, texts));

    let mut messages = shown.messages.clone();
    // The rules are already further while events are playing, so questions and keys wait.
    if !playback.is_running() {
        messages.extend(question(rules, texts));
        labels.extend(key_row(engine, keys(rules, texts)));
    }
    if !messages.is_empty() {
        let text = messages.join("\n");
        labels.push(label(text, MESSAGES, Anchor::Center, WHITE));
    }
    labels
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
        let front = layout::in_front(layout::player_card(count, index, 0));
        let position = engine.screen_position(front) + Vec2::new(0.0, 42.0);
        labels.push(label(text, position, Anchor::Center, color));
    }
    labels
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

/// The keys of this moment, each with whether it is possible right now.
fn keys(rules: &Blackjack, texts: &Texts) -> Vec<(String, bool)> {
    match rules.phase() {
        Phase::Betting => {
            let bets = table::bets(rules.table()).into_iter().enumerate();
            bets.map(|(index, bet)| {
                let values = [("key", (index + 1).into()), ("bet", bet.into())];
                (texts.with("key-bet", &values), bet <= rules.chips())
            })
            .collect()
        }
        Phase::MoveDownOffer { .. } | Phase::Insurance { .. } => {
            vec![(texts.get("key-yes"), true), (texts.get("key-no"), true)]
        }
        Phase::PlayerTurn { .. } => vec![
            (texts.get("key-hit"), true),
            (texts.get("key-stand"), true),
            (texts.get("key-double"), rules.can_double()),
            (texts.get("key-surrender"), rules.can_surrender()),
            (texts.get("key-split"), rules.can_split()),
        ],
        Phase::RoundOver => vec![(texts.get("key-next-round"), true)],
        Phase::GameOver => vec![
            (texts.get("key-new-game"), true),
            (texts.get("key-quit"), true),
        ],
    }
}

/// Puts the keys side by side, the whole row centered at the bottom.
fn key_row(engine: &Engine, keys: Vec<(String, bool)>) -> Vec<Label> {
    let mut labels: Vec<Label> = keys
        .into_iter()
        .map(|(text, possible)| {
            let color = if possible { WHITE } else { DIMMED };
            label(text, KEYS, Anchor::Left, color)
        })
        .collect();
    let widths: Vec<f32> = labels.iter().map(|key| engine.label_width(key)).collect();
    let gaps = KEY_GAP * (labels.len() - 1) as f32;
    // Start half the row's width left of the middle, then go on key by key.
    let mut x = KEYS.x - (widths.iter().sum::<f32>() + gaps) / 2.0;
    for (key, width) in labels.iter_mut().zip(widths) {
        key.position.x = x;
        x += width + KEY_GAP;
    }
    labels
}
