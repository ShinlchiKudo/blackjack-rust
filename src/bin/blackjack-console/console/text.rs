//! All texts of the console version in one place (English).
//! A German version can later be a second file with the same functions.

use blackjack::card::Card;
use blackjack::hand::Hand;
use blackjack::payout::Outcome;
use blackjack::stats::Stats;
use blackjack::table;

// ----- Start -----

pub const WELCOME: &str = "Welcome to the Casino";
pub const ASK_NAME: &str = "What's your name? ";
pub const CONTINUE_OR_NEW: &str = "(Any Key) Continue (N) New game";

pub fn greeting(name: &str) -> String {
    format!("Welcome {}!", name)
}

pub fn welcome_back(name: &str, chips: u32) -> String {
    format!("Welcome back {}! You have {} chips.", name, chips)
}

pub fn save_failed(error: &std::io::Error) -> String {
    format!("Could not save the game: {}", error)
}

// ----- Bets and tables -----

pub const NOT_ENOUGH_CHIPS: &str = "You don't have enough chips for this bet!";
pub const WRONG_BET_KEY: &str = "!! Press 1 to 5, A, T or I !!";
pub const NO_ALL_IN: &str = "No all-in. Choose your bet:";
pub const PRESS_T: &str = "Press T to change tables.";
pub const RESHUFFLE: &str = "Cut card reached, shuffling the shoe…";

pub fn bet_menu(table: u32, chips: u32) -> String {
    format!("Table {} · You have {} chips. Choose your bet:", table, chips)
}

/// The keys of the bet menu. At the last chance all-in is the only bet.
pub fn bet_keys(bets: &[u32; 5], last_chance: bool) -> String {
    let mut keys = Vec::new();
    if !last_chance {
        keys.extend((1..).zip(bets).map(|(key, bet)| format!("({}) {}", key, bet)));
    }
    keys.push("(A) All-in (T) Change table (I) Stats".to_string());
    keys.join(" ")
}

pub fn table_list(highest: u32) -> String {
    let list: Vec<String> = (1..=highest)
        .map(|t| {
            let bets = table::bets(t);
            format!("({}) {}–{}", table::key(t), bets[0], bets[4])
        })
        .collect();
    format!("Choose a table: {}", list.join(" "))
}

pub fn move_down_question(target: u32) -> String {
    format!(
        "You can't pay the smallest bet here. Move to table {}? (Y) Yes (Any Key) No",
        target
    )
}

pub fn moved_to_table(table: u32) -> String {
    format!("You move to table {}.", table)
}

/// Shown in the table choice when the picked table isn't open yet.
pub fn table_not_open(table: u32) -> String {
    format!("Table {} isn't open yet.", table)
}

pub fn table_unlocked(table: u32) -> String {
    format!("New table unlocked: Table {}!", table)
}

pub fn all_in_question(chips: u32) -> String {
    format!(
        "Do you really want to go all-in with {} chips? (Y) Yes (Any Key) No",
        chips
    )
}

/// Too few chips for any other bet are the last chance.
pub fn all_in(chips: u32) -> String {
    let last_chance = if chips < table::smallest_bet(1) {
        "Last chance! "
    } else {
        ""
    };
    format!("{}You go all-in with {} chips.", last_chance, chips)
}

pub fn bet_placed(bet: u32, chips_left: u32) -> String {
    format!("You bet {} chips, {} left.", bet, chips_left)
}

// ----- Cards and hands -----

pub fn your_hand(hand: &Hand) -> String {
    format!("Your hand: {}", hand)
}

pub fn dealer_hand(hand: &Hand) -> String {
    format!("Dealer hand: {}", hand)
}

/// Only the dealer's first card with its value, e.g. "Dealer hand: Four of Spades (4)".
pub fn dealer_up(card: &Card) -> String {
    format!("Dealer hand: {} ({})", card, card.rank.value())
}

/// One line of the hand list after a split; the current hand gets an arrow.
pub fn hand_line(number: usize, hand: &Hand, current: bool) -> String {
    let marker = if current { ">" } else { " " };
    format!("{} Hand {}: {}", marker, number, hand)
}

// ----- Insurance -----

pub const INSURANCE_NOT_AFFORDABLE: &str = "Dealer shows an Ace. Not enough chips for insurance.";

pub fn insurance_question(cost: u32) -> String {
    format!(
        "Dealer shows an Ace. Insurance for {} chips? (Y) Yes (Any Key) No",
        cost
    )
}

pub fn insurance_taken(cost: u32, chips_left: u32) -> String {
    format!("You take insurance for {} chips, {} left.", cost, chips_left)
}

pub fn insurance_won(amount: u32) -> String {
    format!("Insurance pays {} chips!", amount)
}

pub fn insurance_lost(cost: u32) -> String {
    format!("No Blackjack. You lose your insurance ({} chips).", cost)
}

// ----- The turn -----

pub const TURN_KEYS: &str = "(H) Hit (S) Stand (D) Double (R) Surrender (P) Split";
pub const WRONG_TURN_KEY: &str = "!! Press H, S, D, R or P !!";
pub const CANT_DOUBLE: &str = "You can't double now!";
pub const CANT_SURRENDER: &str = "You can't surrender now!";
pub const CANT_SPLIT: &str = "You can't split now!";
pub const BUST: &str = "Bust!";
pub const TWENTY_ONE: &str = "21! Stand";
pub const SPLIT_ACES: &str = "Split Aces get one card each and stand.";
pub const DEALER_BUST: &str = "Dealer bust!";

pub fn double_single(bet: u32, hand: &Hand) -> String {
    format!("Double! Your bet is now {}. Your hand: {}", bet, hand)
}

pub fn double_split(number: usize, bet: u32) -> String {
    format!("Double! The bet of hand {} is now {}.", number, bet)
}

pub fn split(chips_left: u32) -> String {
    format!("Split! {} chips left.", chips_left)
}

pub fn now_playing(number: usize) -> String {
    format!("Now playing hand {}", number)
}

// ----- Results -----

pub const BOTH_BLACKJACK: &str = "Push! Both have Blackjack!";
pub const GAME_OVER: &str = "You're out of chips. Game over!";
pub const NEW_OR_QUIT: &str = "(N) New game (Any Key) Quit";

pub fn player_blackjack(win: u32) -> String {
    format!("BlackJack! You win {} chips!", win)
}

pub fn dealer_blackjack(bet: u32) -> String {
    format!("Dealer has Blackjack! You lose {} chips.", bet)
}

/// "Hand 2: " in front of a result when there are several hands.
pub fn hand_prefix(number: usize) -> String {
    format!("Hand {}: ", number)
}

/// The result of one hand; `payout` is what the player gets back.
pub fn result(outcome: Outcome, bet: u32, payout: u32) -> String {
    match outcome {
        Outcome::Win | Outcome::Blackjack => format!("You win {} chips.", payout - bet),
        Outcome::Push => "Push!".to_string(),
        Outcome::Surrender => format!("You surrender and get {} chips back.", payout),
        Outcome::Loss => format!("You lose {} chips.", bet),
    }
}

pub fn chips_now(chips: u32) -> String {
    format!("You have {} chips.", chips)
}

// ----- Statistics -----

/// The win rate as "47%", or "–" before the first round.
fn win_rate(stats: &Stats) -> String {
    match stats.win_rate() {
        Some(percent) => format!("{}%", percent),
        None => "–".to_string(),
    }
}

/// Both statistics side by side (key I in the bet menu).
pub fn stats_table(game: &Stats, all: &Stats) -> String {
    let won_lost_push = |s: &Stats| format!("{}/{}/{}", s.wins, s.losses, s.pushes);
    let doubles = |s: &Stats| format!("{} ({})", s.doubles, s.doubles_won);
    let rows: Vec<(&str, String, String)> = vec![
        ("Rounds played", game.rounds.to_string(), all.rounds.to_string()),
        ("Won / lost / push", won_lost_push(game), won_lost_push(all)),
        ("Win rate", win_rate(game), win_rate(all)),
        ("Biggest win", game.biggest_win.to_string(), all.biggest_win.to_string()),
        ("Biggest loss", game.biggest_loss.to_string(), all.biggest_loss.to_string()),
        ("Most chips", game.most_chips.to_string(), all.most_chips.to_string()),
        ("Longest win streak", game.longest_streak.to_string(), all.longest_streak.to_string()),
        ("Blackjacks", game.blackjacks.to_string(), all.blackjacks.to_string()),
        ("Doubles (won)", doubles(game), doubles(all)),
        ("Splits", game.splits.to_string(), all.splits.to_string()),
        ("Surrenders", game.surrenders.to_string(), all.surrenders.to_string()),
        ("Insurances", game.insurances.to_string(), all.insurances.to_string()),
        ("Highest table", game.highest_table.to_string(), all.highest_table.to_string()),
    ];

    let mut table = format!("{:<20}{:>12}{:>12}", "Statistics", "This game", "All time");
    for (label, this_game, all_time) in rows {
        table.push_str(&format!("\n{:<20}{:>12}{:>12}", label, this_game, all_time));
    }
    table
}

/// A short summary of the game that just ended.
pub fn game_over_summary(game: &Stats) -> String {
    format!(
        "This game: {} rounds · {} won · biggest win {} · most chips {} · longest win streak {}",
        game.rounds,
        win_rate(game),
        game.biggest_win,
        game.most_chips,
        game.longest_streak
    )
}
