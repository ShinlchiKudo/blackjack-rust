//! The text version of the game. It reads keys, sends them as actions to the
//! rules (`blackjack::rules`) and prints the events that come back.
//! No rule lives here.

mod input;
mod text;

use blackjack::hand::Hand;
use blackjack::payout::Outcome;
use blackjack::rules::{Action, ActionError, Blackjack, Event, Phase};
use blackjack::{save, table};

use input::{clear_screen, pause, read_key, read_line};

/// Pause between dealer cards.
const DEALER_PAUSE_MS: u64 = 700;
/// Pause after the result, before the next bet menu.
const RESULT_PAUSE_MS: u64 = 3000;

pub fn run() {
    clear_screen();
    println!("{}", text::WELCOME);

    // Continue a saved game, or start a new one with a name.
    // The all-time statistics come along either way.
    let all_time = save::load_all_time();
    let mut game = match save::load() {
        Some(data) => {
            println!("{}", text::welcome_back(&data.name, data.chips));
            println!("{}", text::CONTINUE_OR_NEW);
            if read_key() == 'N' {
                println!();
                Blackjack::new(&ask_name(), all_time)
            } else {
                Blackjack::from_save(data, all_time)
            }
        }
        None => Blackjack::new(&ask_name(), all_time),
    };
    store(&game);
    println!();

    loop {
        match game.phase() {
            Phase::Betting => betting(&mut game),
            Phase::MoveDownOffer { target } => {
                move_down(&mut game, target);
                println!();
            }
            Phase::Insurance { cost } => insurance(&mut game, cost),
            Phase::PlayerTurn { .. } => turn(&mut game),
            Phase::RoundOver => {
                pause(RESULT_PAUSE_MS);
                println!();
                let _ = act(&mut game, Action::NextRound);
            }
            Phase::GameOver => {
                // Game over resets the saved state (the all-time statistics stay).
                save::delete();
                println!();
                println!("{}", text::GAME_OVER);
                println!("{}", text::game_over_summary(game.game_stats()));
                println!("{}", text::NEW_OR_QUIT);
                if read_key() != 'N' {
                    return;
                }
                let _ = act(&mut game, Action::NewGame);
                println!();
            }
        }
    }
}

/// Asks for the name (again, if only Enter was pressed) and greets the player.
fn ask_name() -> String {
    loop {
        print!("{}", text::ASK_NAME);
        let name = read_line();
        if !name.is_empty() {
            println!("{}", text::greeting(&name));
            return name;
        }
    }
}

/// Sends an action to the rules, saves, and prints what happened.
/// Saving comes first, so closing the window during the dealer's pauses loses nothing.
fn act(game: &mut Blackjack, action: Action) -> Result<(), ActionError> {
    let events = game.apply(action)?;
    store(game);
    show(&events);
    Ok(())
}

/// Writes the save file and the all-time statistics. A failed save is shown,
/// but the game goes on.
fn store(game: &Blackjack) {
    let result = save::store(&game.save_data())
        .and_then(|()| save::store_all_time(game.all_time_stats()));
    if let Err(error) = result {
        println!("{}", text::save_failed(&error));
    }
}

/// The bet menu: keys 1 to 5 bet, A goes all-in, T changes the table, I shows the statistics.
/// Below 20 chips all-in is the only bet.
fn betting(game: &mut Blackjack) {
    println!("{}", text::bet_menu(game.table(), game.chips()));
    let bets = table::bets(game.table());
    println!("{}", text::bet_keys(&bets, game.is_last_chance()));

    // Wait for keys until a bet is placed or the menu must be shown again.
    loop {
        let key = read_key();
        if key == 'A' {
            if all_in(game) {
                return;
            }
            // After "No" the menu stays as it is.
            continue;
        }
        if key == 'T' {
            choose_table(game);
            return;
        }
        if key == 'I' {
            println!();
            println!("{}", text::stats_table(game.game_stats(), game.all_time_stats()));
            println!();
            return;
        }
        match key.to_digit(10) {
            Some(n @ 1..=5) => match act(game, Action::Bet(n as usize)) {
                Ok(()) => match game.phase() {
                    // The table is too expensive: after "No" the menu stays as it is.
                    Phase::MoveDownOffer { target } => {
                        if move_down(game, target) {
                            return;
                        }
                    }
                    _ => return,
                },
                Err(_) => println!("{}", text::NOT_ENOUGH_CHIPS),
            },
            _ => println!("{}", text::WRONG_BET_KEY),
        }
    }
}

/// Lists the opened tables; a table's key picks it, any other key keeps the current one.
fn choose_table(game: &mut Blackjack) {
    println!("{}", text::table_list(game.highest_table()));
    if let Some(t) = table::from_key(read_key()) {
        // A table that isn't open is refused by the rules: the player stays and is told why.
        if act(game, Action::ChangeTable(t)).is_err() {
            println!("{}", text::table_not_open(t));
        }
    }
    println!();
}

/// Asks before all chips are bet. Returns true when the round has started.
fn all_in(game: &mut Blackjack) -> bool {
    // The last chance needs no question: there is no other bet.
    if !game.is_last_chance() {
        println!("{}", text::all_in_question(game.chips()));
        if read_key() != 'Y' {
            println!("{}", text::NO_ALL_IN);
            return false;
        }
    }
    act(game, Action::AllIn).is_ok()
}

/// Asks to move to a smaller table. Returns true when the player moved.
fn move_down(game: &mut Blackjack, target: u32) -> bool {
    println!("{}", text::move_down_question(target));
    let yes = read_key() == 'Y';
    let _ = act(game, Action::MoveDown(yes));
    yes
}

fn insurance(game: &mut Blackjack, cost: u32) {
    println!("{}", text::insurance_question(cost));
    let yes = read_key() == 'Y';
    let _ = act(game, Action::Insurance(yes));
}

/// One key in the player's turn.
fn turn(game: &mut Blackjack) {
    println!("{}", text::TURN_KEYS);
    let action = match read_key() {
        'H' => Action::Hit,
        'S' => Action::Stand,
        'D' => Action::Double,
        'R' => Action::Surrender,
        'P' => Action::Split,
        _ => {
            println!("{}", text::WRONG_TURN_KEY);
            return;
        }
    };
    match act(game, action) {
        Err(ActionError::CantDouble) => println!("{}", text::CANT_DOUBLE),
        Err(ActionError::CantSurrender) => println!("{}", text::CANT_SURRENDER),
        Err(ActionError::CantSplit) => println!("{}", text::CANT_SPLIT),
        _ => {}
    }
}

/// Prints the events of one action, with the dealer's pauses.
fn show(events: &[Event]) {
    // A blank line comes before the first result of a round.
    let mut results_started = false;

    for (i, event) in events.iter().enumerate() {
        match event {
            Event::Reshuffled => println!("{}", text::RESHUFFLE),
            Event::BetPlaced {
                bet,
                chips_left,
                all_in,
            } => {
                clear_screen();
                if *all_in {
                    println!("{}", text::all_in(*bet));
                } else {
                    println!("{}", text::bet_placed(*bet, *chips_left));
                }
            }
            Event::Dealt { player, dealer_up } => {
                println!();
                println!("{}", text::your_hand(player));
                println!("{}", text::dealer_up(dealer_up));
                println!();
            }
            Event::InsuranceNotAffordable => println!("{}", text::INSURANCE_NOT_AFFORDABLE),
            Event::InsuranceTaken { cost, chips_left } => {
                println!("{}", text::insurance_taken(*cost, *chips_left))
            }
            Event::InsuranceWon { amount } => println!("{}", text::insurance_won(*amount)),
            Event::InsuranceLost { cost } => println!("{}", text::insurance_lost(*cost)),
            Event::BlackjackSettled {
                outcome,
                bet,
                payout,
                dealer,
            } => match outcome {
                Outcome::Push => {
                    println!("{}", text::dealer_hand(dealer));
                    println!("{}", text::BOTH_BLACKJACK);
                }
                Outcome::Blackjack => println!("{}", text::player_blackjack(payout - bet)),
                _ => {
                    println!("{}", text::dealer_hand(dealer));
                    println!("{}", text::dealer_blackjack(*bet));
                }
            },
            Event::Hit { hand, hands } => {
                if hands.len() > 1 {
                    show_hands(hands, *hand);
                } else {
                    println!("{}", text::your_hand(&hands[*hand]));
                }
            }
            Event::Bust { .. } => println!("{}", text::BUST),
            Event::TwentyOne { .. } => println!("{}", text::TWENTY_ONE),
            Event::Stood { .. } | Event::Surrendered { .. } => {}
            Event::Doubled { hand, bet, hands } => {
                if hands.len() > 1 {
                    println!("{}", text::double_split(hand + 1, *bet));
                    show_hands(hands, *hand);
                } else {
                    println!("{}", text::double_single(*bet, &hands[*hand]));
                }
            }
            Event::Split {
                hand,
                chips_left,
                hands,
                aces,
            } => {
                println!("{}", text::split(*chips_left));
                show_hands(hands, *hand);
                if *aces {
                    println!("{}", text::SPLIT_ACES);
                } else {
                    println!("{}", text::now_playing(hand + 1));
                }
            }
            Event::NextHand { hand, hands } => {
                println!();
                println!("{}", text::now_playing(hand + 1));
                show_hands(hands, *hand);
            }
            Event::DealerReveals { dealer } => {
                println!();
                pause(DEALER_PAUSE_MS);
                println!("{}", text::dealer_hand(dealer));
            }
            Event::DealerDraws { dealer } => {
                pause(DEALER_PAUSE_MS);
                println!("{}", text::dealer_hand(dealer));
            }
            Event::DealerBust => println!("{}", text::DEALER_BUST),
            Event::HandSettled {
                hand,
                of,
                outcome,
                bet,
                payout,
            } => {
                if !results_started {
                    println!();
                    results_started = true;
                }
                let prefix = if *of > 1 {
                    text::hand_prefix(hand + 1)
                } else {
                    String::new()
                };
                println!("{}{}", prefix, text::result(*outcome, *bet, *payout));
            }
            Event::RoundEnded { chips } => println!("{}", text::chips_now(*chips)),
            Event::TableUnlocked { table } => {
                println!("{}", text::table_unlocked(*table));
                // The hint comes once, after the last unlocked table.
                if !matches!(events.get(i + 1), Some(Event::TableUnlocked { .. })) {
                    println!("{}", text::PRESS_T);
                }
            }
            Event::MovedToTable { table } => println!("{}", text::moved_to_table(*table)),
        }
    }
}

/// Lists all hands; the one being played gets an arrow.
fn show_hands(hands: &[Hand], current: usize) {
    for (i, hand) in hands.iter().enumerate() {
        println!("{}", text::hand_line(i + 1, hand, i == current));
    }
}
