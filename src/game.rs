use crate::hand::Hand;
use crate::input::{clear_screen, pause, read_key, read_line};
use crate::payout::{Outcome, payout};
use crate::shoe::Shoe;

const START_CHIPS: u32 = 1000;
/// Table 1 bets, picked with the keys 1 to 5.
const BETS: [u32; 5] = [20, 40, 100, 200, 300];
/// Pause between dealer cards.
const DEALER_PAUSE_MS: u64 = 700;
/// Pause after the result, before the next bet menu.
const RESULT_PAUSE_MS: u64 = 3000;

/// How the player's turn ended.
enum TurnEnd {
    Stand,
    Bust,
    Surrender,
}

pub struct Game {
    name: String,
    chips: u32,
    shoe: Shoe,
}

impl Game {
    pub fn new() -> Game {
        Game {
            name: String::new(),
            chips: START_CHIPS,
            shoe: Shoe::new(),
        }
    }

    pub fn run(&mut self) {
        clear_screen();
        println!("Welcome to the Casino");
        print!("What's your name? ");
        self.name = read_line();
        println!("Welcome {}!", self.name);
        println!();

        loop {
            self.play_round();

            if self.chips == 0 {
                println!();
                println!("You're out of chips. Game over!");
                println!("(N) New game (Any Key) Quit");
                if read_key() != 'N' {
                    return;
                }
                self.chips = START_CHIPS;
                self.shoe = Shoe::new();
                println!();
            }
        }
    }

    fn play_round(&mut self) {
        // 1. Reshuffle if the cut card was reached
        if self.shoe.needs_reshuffle() {
            println!("Cut card reached, shuffling the shoe…");
            self.shoe.reshuffle();
        }

        // 2. Pick the bet; it is taken right away
        let last_chance = self.chips < BETS[0];
        let mut bet = if last_chance { self.chips } else { self.choose_bet() };
        self.chips -= bet;

        // 3. Deal: player, dealer, player, dealer
        clear_screen();
        if last_chance {
            println!("Last chance! You go all-in with {} chips.", bet);
        } else {
            println!("You bet {} chips, {} left.", bet, self.chips);
        }

        let mut player = Hand::new();
        let mut dealer = Hand::new();
        for _ in 0..2 {
            player.add(self.shoe.draw());
            dealer.add(self.shoe.draw());
        }

        println!();
        println!("Your hand: {}", player);
        println!("Dealer hand: {}", dealer.first_card_text());
        println!();

        // 5. Anyone has Blackjack? Then the round ends at once.
        if player.is_blackjack() || dealer.is_blackjack() {
            let outcome = if player.is_blackjack() && dealer.is_blackjack() {
                println!("Dealer hand: {}", dealer);
                println!("Push! Both have Blackjack!");
                Outcome::Push
            } else if player.is_blackjack() {
                println!("BlackJack! You win {} chips!", bet * 3 / 2);
                Outcome::Blackjack
            } else {
                println!("Dealer hand: {}", dealer);
                println!("Dealer has Blackjack! You lose {} chips.", bet);
                Outcome::Loss
            };
            self.finish_round(outcome, bet, player, dealer);
            return;
        }

        // 6. Player turn
        let turn_end = self.player_turn(&mut player, &mut bet);

        // 7. The dealer only plays when the player stood
        if let TurnEnd::Stand = turn_end {
            self.dealer_turn(&mut dealer);
        }

        // 8. Settle the round
        let outcome = match turn_end {
            TurnEnd::Surrender => {
                println!("You surrender and get {} chips back.", bet / 2);
                Outcome::Surrender
            }
            TurnEnd::Bust => {
                println!("You lose {} chips.", bet);
                Outcome::Loss
            }
            TurnEnd::Stand => {
                let p = player.total();
                let d = dealer.total();
                if dealer.is_bust() || p > d {
                    println!("You win {} chips.", bet);
                    Outcome::Win
                } else if p == d {
                    println!("Push!");
                    Outcome::Push
                } else {
                    println!("You lose {} chips.", bet);
                    Outcome::Loss
                }
            }
        };
        self.finish_round(outcome, bet, player, dealer);
    }

    /// Shows the bet menu until a valid bet is picked.
    fn choose_bet(&self) -> u32 {
        println!("Table 1 · You have {} chips. Choose your bet:", self.chips);
        let keys: Vec<String> = BETS
            .iter()
            .enumerate()
            .map(|(i, bet)| format!("({}) {}", i + 1, bet))
            .collect();
        println!("{}", keys.join(" "));

        loop {
            let key = read_key();
            match key.to_digit(10) {
                Some(n @ 1..=5) => {
                    let bet = BETS[n as usize - 1];
                    if bet <= self.chips {
                        return bet;
                    }
                    println!("You don't have enough chips for this bet!");
                }
                _ => println!("!! Press 1 to 5 !!"),
            }
        }
    }

    /// Hit, stand, double or surrender until the turn ends. Double may change the bet.
    fn player_turn(&mut self, player: &mut Hand, bet: &mut u32) -> TurnEnd {
        loop {
            if player.total() == 21 {
                println!("21! Stand");
                return TurnEnd::Stand;
            }

            println!("(H) Hit (S) Stand (D) Double (R) Surrender");
            let first_two = player.cards().len() == 2;

            match read_key() {
                'H' => {
                    player.add(self.shoe.draw());
                    println!("Your hand: {}", player);
                    if player.is_bust() {
                        println!("Bust!");
                        return TurnEnd::Bust;
                    }
                }
                'S' => return TurnEnd::Stand,
                'D' => {
                    if !first_two || self.chips < *bet {
                        println!("You can't double now!");
                        continue;
                    }
                    self.chips -= *bet;
                    *bet *= 2;
                    player.add(self.shoe.draw());
                    println!("Double! Your bet is now {}. Your hand: {}", bet, player);
                    if player.is_bust() {
                        println!("Bust!");
                        return TurnEnd::Bust;
                    }
                    return TurnEnd::Stand;
                }
                'R' => {
                    if !first_two {
                        println!("You can't surrender now!");
                        continue;
                    }
                    return TurnEnd::Surrender;
                }
                _ => println!("!! Press H, S, D or R !!"),
            }
        }
    }

    /// The dealer draws until 17 or more and stands on every 17 (also soft 17).
    fn dealer_turn(&mut self, dealer: &mut Hand) {
        println!();
        pause(DEALER_PAUSE_MS);
        println!("Dealer hand: {}", dealer);
        while dealer.total() < 17 {
            pause(DEALER_PAUSE_MS);
            dealer.add(self.shoe.draw());
            println!("Dealer hand: {}", dealer);
        }
        if dealer.is_bust() {
            println!("Dealer bust!");
        }
        println!();
    }

    /// Pays out, discards all cards and waits a moment before the next round.
    fn finish_round(&mut self, outcome: Outcome, bet: u32, mut player: Hand, mut dealer: Hand) {
        self.chips += payout(outcome, bet);
        println!("You have {} chips.", self.chips);

        self.shoe.discard(player.take_cards());
        self.shoe.discard(dealer.take_cards());

        if self.chips > 0 {
            pause(RESULT_PAUSE_MS);
            println!();
        }
    }
}
