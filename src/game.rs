use crate::card::Rank;
use crate::hand::Hand;
use crate::input::{clear_screen, pause, read_key, read_line};
use crate::payout::{Outcome, insurance_cost, insurance_payout, payout};
use crate::shoe::Shoe;

const START_CHIPS: u32 = 1000;
/// Table 1 bets, picked with the keys 1 to 5.
const BETS: [u32; 5] = [20, 40, 100, 200, 300];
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
        let bet = if last_chance { self.chips } else { self.choose_bet() };
        self.chips -= bet;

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

    /// Discards all cards and waits a moment before the next round.
    fn finish_round(&mut self, hands: Vec<PlayerHand>, mut dealer: Hand) {
        println!("You have {} chips.", self.chips);

        for mut ph in hands {
            self.shoe.discard(ph.hand.take_cards());
        }
        self.shoe.discard(dealer.take_cards());

        if self.chips > 0 {
            pause(RESULT_PAUSE_MS);
            println!();
        }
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
