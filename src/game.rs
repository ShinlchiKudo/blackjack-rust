use crate::card::Rank;
use crate::hand::Hand;
use crate::input::{clear_screen, pause, read_key, read_line};
use crate::payout::{Outcome, insurance_cost, insurance_payout, payout};
use crate::save::{self, SaveData};
use crate::shoe::Shoe;
use crate::table;

const START_CHIPS: u32 = 1000;
/// Most hands a player can have after splitting.
const MAX_HANDS: usize = 4;
/// Pause between dealer cards.
const DEALER_PAUSE_MS: u64 = 700;
/// Pause after the result, before the next bet menu.
const RESULT_PAUSE_MS: u64 = 3000;

/// How a player hand ended.
#[derive(Clone, Copy, PartialEq)]
enum HandEnd {
    Stand,
    Bust,
    Surrender,
}

/// One hand of the player with its own bet. After a split there are several.
struct PlayerHand {
    hand: Hand,
    bet: u32,
    /// Set when the hand is finished.
    end: Option<HandEnd>,
}

impl PlayerHand {
    fn new(bet: u32) -> PlayerHand {
        PlayerHand {
            hand: Hand::new(),
            bet,
            end: None,
        }
    }
}

pub struct Game {
    name: String,
    chips: u32,
    shoe: Shoe,
    /// The table the player sits at.
    table: u32,
    /// The highest opened table; tables open in order, so 1 to this one are open.
    highest_table: u32,
}

impl Game {
    pub fn new() -> Game {
        Game {
            name: String::new(),
            chips: START_CHIPS,
            shoe: Shoe::new(),
            table: 1,
            highest_table: 1,
        }
    }

    pub fn run(&mut self) {
        clear_screen();
        println!("Welcome to the Casino");

        // Continue a saved game, or start a new one with a name.
        match save::load() {
            Some(data) => {
                println!("Welcome back {}! You have {} chips.", data.name, data.chips);
                println!("(Any Key) Continue (N) New game");
                if read_key() == 'N' {
                    println!();
                    self.ask_name();
                } else {
                    self.continue_from(data);
                }
            }
            None => self.ask_name(),
        }
        self.save();
        println!();

        loop {
            self.play_round();

            if self.chips == 0 {
                // Game over resets the saved state.
                save::delete();
                println!();
                println!("You're out of chips. Game over!");
                println!("(N) New game (Any Key) Quit");
                if read_key() != 'N' {
                    return;
                }
                self.chips = START_CHIPS;
                self.shoe = Shoe::new();
                self.table = 1;
                self.highest_table = 1;
                self.save();
                println!();
            }
        }
    }

    /// Asks for the name (again, if only Enter was pressed) and greets the player.
    fn ask_name(&mut self) {
        loop {
            print!("What's your name? ");
            self.name = read_line();
            if !self.name.is_empty() {
                break;
            }
        }
        println!("Welcome {}!", self.name);
    }

    /// Takes over a saved state. Table numbers from the file are kept in range.
    fn continue_from(&mut self, data: SaveData) {
        self.name = data.name;
        self.chips = data.chips;
        self.highest_table = data.highest_table.clamp(1, table::COUNT);
        self.table = data.table.clamp(1, self.highest_table);
    }

    /// Writes name, chips and tables to the save file. Called whenever chips or the table
    /// change, so closing the window mid-round doesn't give a bet back.
    /// A failed save is shown, but the game goes on.
    fn save(&self) {
        let data = SaveData {
            name: self.name.clone(),
            chips: self.chips,
            table: self.table,
            highest_table: self.highest_table,
        };
        if let Err(err) = save::store(&data) {
            println!("Could not save the game: {}", err);
        }
    }

    fn play_round(&mut self) {
        // 1. Reshuffle if the cut card was reached
        if self.shoe.needs_reshuffle() {
            println!("Cut card reached, shuffling the shoe…");
            self.shoe.reshuffle();
        }

        // 2. Pick table and bet; the bet is taken right away.
        // Below table 1's smallest bet: Last chance, always at table 1.
        let last_chance = self.chips < table::smallest_bet(1);
        if last_chance {
            self.table = 1;
        }
        let bet = if last_chance { self.chips } else { self.choose_bet() };
        self.chips -= bet;
        self.save();

        // 3. Deal: player, dealer, player, dealer
        clear_screen();
        if last_chance {
            println!("Last chance! You go all-in with {} chips.", bet);
        } else {
            println!("You bet {} chips, {} left.", bet, self.chips);
        }

        let mut hands = vec![PlayerHand::new(bet)];
        let mut dealer = Hand::new();
        for _ in 0..2 {
            hands[0].hand.add(self.shoe.draw());
            dealer.add(self.shoe.draw());
        }

        println!();
        println!("Your hand: {}", hands[0].hand);
        println!("Dealer hand: {}", dealer.first_card_text());
        println!();

        // 4. Insurance if the dealer shows an Ace (asked before the Blackjack check)
        let insurance = self.offer_insurance(&hands[0].hand, &dealer, bet);
        if insurance > 0 {
            if dealer.is_blackjack() {
                println!("Insurance pays {} chips!", insurance * 2);
                self.chips += insurance_payout(insurance);
            } else {
                println!("No Blackjack. You lose your insurance ({} chips).", insurance);
            }
        }

        // 5. Anyone has Blackjack? Then the round ends at once.
        let player_bj = hands[0].hand.is_blackjack();
        if player_bj || dealer.is_blackjack() {
            let outcome = if player_bj && dealer.is_blackjack() {
                println!("Dealer hand: {}", dealer);
                println!("Push! Both have Blackjack!");
                Outcome::Push
            } else if player_bj {
                println!("BlackJack! You win {} chips!", bet * 3 / 2);
                Outcome::Blackjack
            } else {
                println!("Dealer hand: {}", dealer);
                println!("Dealer has Blackjack! You lose {} chips.", bet);
                Outcome::Loss
            };
            self.chips += payout(outcome, bet);
            self.finish_round(hands, dealer);
            return;
        }

        // 6. Player turn (one hand after the other after a split)
        self.player_turn(&mut hands);

        // 7. The dealer only plays when at least one hand is still standing
        if hands.iter().any(|h| h.end == Some(HandEnd::Stand)) {
            self.dealer_turn(&mut dealer);
        } else {
            println!();
        }

        // 8. Settle every hand
        let several = hands.len() > 1;
        for (i, ph) in hands.iter().enumerate() {
            let prefix = if several { format!("Hand {}: ", i + 1) } else { String::new() };
            let outcome = settle(ph, &dealer);
            let message = match outcome {
                Outcome::Win => format!("You win {} chips.", ph.bet),
                Outcome::Push => "Push!".to_string(),
                Outcome::Surrender => format!("You surrender and get {} chips back.", ph.bet / 2),
                _ => format!("You lose {} chips.", ph.bet),
            };
            println!("{}{}", prefix, message);
            self.chips += payout(outcome, ph.bet);
        }
        self.finish_round(hands, dealer);
    }

    /// Shows the bet menu of the current table until a valid bet is picked.
    /// T opens the table choice; at a table that is too expensive a smaller one is offered.
    fn choose_bet(&mut self) -> u32 {
        // Outer loop: (re)show the menu, e.g. after the table changed.
        loop {
            let bets = table::bets(self.table);
            println!(
                "Table {} · You have {} chips. Choose your bet:",
                self.table, self.chips
            );
            let keys: Vec<String> = bets
                .iter()
                .enumerate()
                .map(|(i, bet)| format!("({}) {}", i + 1, bet))
                .collect();
            println!("{} (T) Change table", keys.join(" "));

            // Inner loop: wait for keys until a bet is placed or the menu must be shown again.
            loop {
                let key = read_key();
                if key == 'T' {
                    self.choose_table();
                    break;
                }
                match key.to_digit(10) {
                    Some(n @ 1..=5) => {
                        let bet = bets[n as usize - 1];
                        if self.chips < bets[0] {
                            if self.offer_smaller_table() {
                                break;
                            }
                        } else if bet <= self.chips {
                            return bet;
                        } else {
                            println!("You don't have enough chips for this bet!");
                        }
                    }
                    _ => println!("!! Press 1 to 5 or T !!"),
                }
            }
        }
    }

    /// Lists all opened tables with their bets. The table's key picks it,
    /// any other key keeps the current table.
    fn choose_table(&mut self) {
        let list: Vec<String> = (1..=self.highest_table)
            .map(|t| {
                let bets = table::bets(t);
                format!("({}) {}–{}", table::key(t), bets[0], bets[4])
            })
            .collect();
        println!("Choose a table: {}", list.join(" "));

        if let Some(t) = table::from_key(read_key()) {
            if t <= self.highest_table {
                self.table = t;
                self.save();
            }
        }
        println!();
    }

    /// Asks to move to the highest opened table whose smallest bet the player can pay.
    /// Returns true when the player moved.
    fn offer_smaller_table(&mut self) -> bool {
        let Some(target) = table::best_payable(self.highest_table, self.chips) else {
            return false;
        };
        println!(
            "You can't pay the smallest bet here. Move to table {}? (Y) Yes (Any Key) No",
            target
        );
        if read_key() == 'Y' {
            self.table = target;
            self.save();
            println!("You move to table {}.", target);
            true
        } else {
            false
        }
    }

    /// Opens every table the chips reach for the first time.
    fn unlock_tables(&mut self) {
        let reached = table::opened_by(self.chips);
        if reached <= self.highest_table {
            return;
        }
        for t in self.highest_table + 1..=reached {
            println!("New table unlocked: Table {}!", t);
        }
        println!("Press T to change tables.");
        self.highest_table = reached;
    }

    /// Asks for insurance when the dealer shows an Ace and the player has no Blackjack.
    /// Returns the insurance taken (0 = none).
    fn offer_insurance(&mut self, player: &Hand, dealer: &Hand, bet: u32) -> u32 {
        let dealer_ace = dealer.cards()[0].rank == Rank::Ace;
        if !dealer_ace || player.is_blackjack() {
            return 0;
        }

        let cost = insurance_cost(bet);
        if cost == 0 || self.chips < cost {
            println!("Dealer shows an Ace. Not enough chips for insurance.");
            return 0;
        }

        println!(
            "Dealer shows an Ace. Insurance for {} chips? (Y) Yes (Any Key) No",
            cost
        );
        if read_key() == 'Y' {
            self.chips -= cost;
            self.save();
            println!("You take insurance for {} chips, {} left.", cost, self.chips);
            cost
        } else {
            0
        }
    }

    /// Plays every hand one after the other. Splits add new hands right behind the current one.
    fn player_turn(&mut self, hands: &mut Vec<PlayerHand>) {
        let mut i = 0;
        while i < hands.len() {
            if hands[i].end.is_none() {
                if hands.len() > 1 {
                    println!();
                    println!("Now playing hand {}", i + 1);
                    show_hands(hands, i);
                }
                self.play_hand(hands, i);
            }
            i += 1;
        }
    }

    /// Hit, stand, double, surrender or split until hand `i` is finished.
    fn play_hand(&mut self, hands: &mut Vec<PlayerHand>, i: usize) {
        loop {
            if hands[i].end.is_some() {
                return;
            }
            if hands[i].hand.total() == 21 {
                println!("21! Stand");
                hands[i].end = Some(HandEnd::Stand);
                return;
            }

            println!("(H) Hit (S) Stand (D) Double (R) Surrender (P) Split");
            let first_two = hands[i].hand.cards().len() == 2;
            let after_split = hands.len() > 1;

            match read_key() {
                'H' => {
                    let card = self.shoe.draw();
                    hands[i].hand.add(card);
                    self.show(hands, i);
                    if hands[i].hand.is_bust() {
                        println!("Bust!");
                        hands[i].end = Some(HandEnd::Bust);
                    }
                }
                'S' => hands[i].end = Some(HandEnd::Stand),
                'D' => {
                    if !first_two || self.chips < hands[i].bet {
                        println!("You can't double now!");
                        continue;
                    }
                    self.chips -= hands[i].bet;
                    self.save();
                    hands[i].bet *= 2;
                    let card = self.shoe.draw();
                    hands[i].hand.add(card);
                    if after_split {
                        println!("Double! The bet of hand {} is now {}.", i + 1, hands[i].bet);
                        show_hands(hands, i);
                    } else {
                        println!(
                            "Double! Your bet is now {}. Your hand: {}",
                            hands[i].bet, hands[i].hand
                        );
                    }
                    if hands[i].hand.is_bust() {
                        println!("Bust!");
                        hands[i].end = Some(HandEnd::Bust);
                    } else {
                        hands[i].end = Some(HandEnd::Stand);
                    }
                }
                'R' => {
                    if !first_two || after_split {
                        println!("You can't surrender now!");
                        continue;
                    }
                    hands[i].end = Some(HandEnd::Surrender);
                }
                'P' => {
                    let can_split = hands[i].hand.is_pair()
                        && hands.len() < MAX_HANDS
                        && self.chips >= hands[i].bet;
                    if !can_split {
                        println!("You can't split now!");
                        continue;
                    }
                    self.split(hands, i);
                }
                _ => println!("!! Press H, S, D, R or P !!"),
            }
        }
    }

    /// Splits hand `i` into two hands with the same bet; each gets a second card.
    /// Split Aces get exactly one card each and stand.
    fn split(&mut self, hands: &mut Vec<PlayerHand>, i: usize) {
        let bet = hands[i].bet;
        self.chips -= bet;
        self.save();

        let aces = hands[i].hand.cards()[0].rank == Rank::Ace;
        let mut new_hand = PlayerHand::new(bet);
        new_hand.hand.add(hands[i].hand.split_off());

        hands[i].hand.add(self.shoe.draw());
        new_hand.hand.add(self.shoe.draw());
        hands.insert(i + 1, new_hand);

        if aces {
            hands[i].end = Some(HandEnd::Stand);
            hands[i + 1].end = Some(HandEnd::Stand);
        }

        println!("Split! {} chips left.", self.chips);
        show_hands(hands, i);
        if aces {
            println!("Split Aces get one card each and stand.");
        } else {
            println!("Now playing hand {}", i + 1);
        }
    }

    /// Shows the hand after a hit: "Your hand: …", or all hands after a split.
    fn show(&self, hands: &[PlayerHand], current: usize) {
        if hands.len() > 1 {
            show_hands(hands, current);
        } else {
            println!("Your hand: {}", hands[current].hand);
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

    /// Discards all cards, opens new tables, checks that the current table is still
    /// payable and waits a moment before the next round.
    fn finish_round(&mut self, hands: Vec<PlayerHand>, mut dealer: Hand) {
        println!("You have {} chips.", self.chips);

        for mut ph in hands {
            self.shoe.discard(ph.hand.take_cards());
        }
        self.shoe.discard(dealer.take_cards());

        if self.chips == 0 {
            return; // game over
        }

        self.unlock_tables();
        self.save();

        // A question already waits for a key, so the pause is only needed without one.
        let mut asked = false;
        if self.table > 1 && self.chips < table::smallest_bet(self.table) {
            if self.chips < table::smallest_bet(1) {
                // No table is payable: back to table 1, where Last chance applies.
                println!("You move to table 1.");
                self.table = 1;
                self.save();
            } else {
                self.offer_smaller_table();
                asked = true;
            }
        }
        if !asked {
            pause(RESULT_PAUSE_MS);
        }
        println!();
    }
}

/// Lists all hands; the one being played gets an arrow.
fn show_hands(hands: &[PlayerHand], current: usize) {
    for (i, ph) in hands.iter().enumerate() {
        let marker = if i == current { ">" } else { " " };
        println!("{} Hand {}: {}", marker, i + 1, ph.hand);
    }
}

/// The result of one finished hand against the dealer.
/// 21 with two cards after a split counts as 21, not as Blackjack.
fn settle(ph: &PlayerHand, dealer: &Hand) -> Outcome {
    match ph.end {
        Some(HandEnd::Surrender) => Outcome::Surrender,
        Some(HandEnd::Bust) => Outcome::Loss,
        _ => {
            let p = ph.hand.total();
            let d = dealer.total();
            if dealer.is_bust() || p > d {
                Outcome::Win
            } else if p == d {
                Outcome::Push
            } else {
                Outcome::Loss
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::card::{Card, Suit};

    fn hand(ranks: &[Rank]) -> Hand {
        let mut h = Hand::new();
        for &rank in ranks {
            h.add(Card { rank, suit: Suit::Hearts });
        }
        h
    }

    fn standing(ranks: &[Rank]) -> PlayerHand {
        PlayerHand {
            hand: hand(ranks),
            bet: 100,
            end: Some(HandEnd::Stand),
        }
    }

    #[test]
    fn split_21_does_not_beat_dealer_21() {
        // Ace + King after a split is only 21: push against a dealer 21, no Blackjack payout.
        let ph = standing(&[Rank::Ace, Rank::King]);
        let dealer = hand(&[Rank::Seven, Rank::Four, Rank::Queen]);
        assert_eq!(settle(&ph, &dealer), Outcome::Push);
    }

    #[test]
    fn higher_total_wins_and_dealer_bust_wins() {
        let ph = standing(&[Rank::King, Rank::Nine]);
        assert_eq!(settle(&ph, &hand(&[Rank::King, Rank::Eight])), Outcome::Win);
        assert_eq!(settle(&ph, &hand(&[Rank::King, Rank::Six, Rank::Nine])), Outcome::Win);
        assert_eq!(settle(&ph, &hand(&[Rank::King, Rank::Queen])), Outcome::Loss);
    }

    #[test]
    fn bust_loses_even_if_dealer_busts() {
        let mut ph = standing(&[Rank::King, Rank::Six, Rank::Nine]);
        ph.end = Some(HandEnd::Bust);
        assert_eq!(settle(&ph, &hand(&[Rank::King, Rank::Six, Rank::Nine])), Outcome::Loss);
    }
}
