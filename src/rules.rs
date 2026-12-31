//! The Blackjack rules as a state machine, without any screen or keyboard code.
//!
//! A front-end (the console version or the graphic version) works like this:
//! 1. look at `phase()` to see what the game is waiting for,
//! 2. send the player's choice with `apply(action)`,
//! 3. show the returned `Event`s (print them, or animate cards and chips).
//!
//! `apply` never blocks and never prints. A refused action returns an `ActionError`
//! and changes nothing.

use crate::card::{Card, Rank};
use crate::hand::Hand;
use crate::payout::{Outcome, insurance_cost, insurance_payout, payout};
use crate::save::{self, SaveData};
use crate::shoe::Shoe;
use crate::stats::Stats;
use crate::table;

/// Chips at the start of a new game.
pub const START_CHIPS: u32 = 1000;
/// Most hands a player can have after splitting.
pub const MAX_HANDS: usize = 4;

/// What the game is waiting for.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Phase {
    /// A bet (1 to 5), all-in, or a table change. Below 20 chips only all-in is left.
    Betting,
    /// The player can't pay the smallest bet of their table: move to `target`?
    MoveDownOffer { target: u32 },
    /// The dealer shows an Ace: insurance for `cost` chips?
    Insurance { cost: u32 },
    /// The player plays hand number `hand` (counted from 0).
    PlayerTurn { hand: usize },
    /// The round is settled; `NextRound` clears the table and waits for the next bet.
    RoundOver,
    /// No chips left; `NewGame` starts again with 1000 chips.
    GameOver,
}

/// A choice of the player.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Action {
    /// One of the 5 bets of the current table (1 to 5).
    Bet(usize),
    /// All chips at once, also above the highest bet of the table.
    AllIn,
    ChangeTable(u32),
    /// Answer to the move-down question.
    MoveDown(bool),
    /// Answer to the insurance question.
    Insurance(bool),
    Hit,
    Stand,
    Double,
    Surrender,
    Split,
    NextRound,
    NewGame,
}

/// Why an action was refused. Nothing in the game changes then.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ActionError {
    /// The action doesn't fit the phase (for example Hit while betting).
    WrongPhase,
    /// A bet number outside 1 to 5, or a table that isn't open.
    Invalid,
    NotEnoughChips,
    CantDouble,
    CantSurrender,
    CantSplit,
}

/// How a player hand ended.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum HandEnd {
    Stand,
    Bust,
    Surrender,
}

/// One hand of the player with its own bet. After a split there are several.
#[derive(Debug, Clone, PartialEq)]
pub struct PlayerHand {
    pub hand: Hand,
    pub bet: u32,
    /// Set when the hand is finished.
    pub end: Option<HandEnd>,
    /// True when the bet of this hand was doubled.
    pub doubled: bool,
}

impl PlayerHand {
    fn new(bet: u32) -> PlayerHand {
        PlayerHand {
            hand: Hand::new(),
            bet,
            end: None,
            doubled: false,
        }
    }
}

/// What happened, in order. Hands are copies from that moment, so a front-end can
/// show every step, even when the round is already over when it gets the list.
/// `hand` numbers count from 0.
#[derive(Debug, Clone, PartialEq)]
pub enum Event {
    /// The cut card was reached; the shoe was shuffled before this round.
    Reshuffled,
    BetPlaced { bet: u32, chips_left: u32, all_in: bool },
    /// Two cards each; only the dealer's first card is visible.
    Dealt { player: Hand, dealer_up: Card },
    /// The dealer shows an Ace, but the chips are not enough for insurance.
    InsuranceNotAffordable,
    InsuranceTaken { cost: u32, chips_left: u32 },
    /// The dealer has Blackjack: insurance pays 2:1 (`amount` = the win).
    InsuranceWon { amount: u32 },
    InsuranceLost { cost: u32 },
    /// The round ends at once because of a Blackjack (Blackjack, Loss or Push).
    BlackjackSettled { outcome: Outcome, bet: u32, payout: u32, dealer: Hand },
    Hit { hand: usize, hands: Vec<Hand> },
    Bust { hand: usize },
    /// The hand reached 21 and stands automatically.
    TwentyOne { hand: usize },
    Stood { hand: usize },
    Doubled { hand: usize, bet: u32, hands: Vec<Hand> },
    Surrendered { hand: usize },
    /// Hand `hand` was split; the new hand comes right after it.
    Split { hand: usize, chips_left: u32, hands: Vec<Hand>, aces: bool },
    /// After a split: the turn moves on to hand `hand`.
    NextHand { hand: usize, hands: Vec<Hand> },
    /// The dealer turns over the second card.
    DealerReveals { dealer: Hand },
    DealerDraws { dealer: Hand },
    DealerBust,
    /// One hand is settled; `of` is the number of hands this round.
    HandSettled { hand: usize, of: usize, outcome: Outcome, bet: u32, payout: u32 },
    /// The round is over; the chips after all payouts.
    RoundEnded { chips: u32 },
    TableUnlocked { table: u32 },
    MovedToTable { table: u32 },
}

/// The whole game: chips, tables, shoe and the cards of the current round.
pub struct Blackjack {
    name: String,
    chips: u32,
    table: u32,
    highest_table: u32,
    shoe: Shoe,
    hands: Vec<PlayerHand>,
    dealer: Hand,
    phase: Phase,
    /// Chips before the bet of the current round, to know the round's net result.
    round_start_chips: u32,
    /// Statistics of this game (reset at game over or a new game).
    game_stats: Stats,
    /// Statistics of all games (never reset).
    all_time: Stats,
}

impl Blackjack {
    /// A new game with 1000 chips at table 1. `all_time` are the statistics of earlier games.
    pub fn new(name: &str, all_time: Stats) -> Blackjack {
        let mut game = Blackjack::with_shoe(name.to_string(), START_CHIPS, 1, 1, Shoe::new());
        game.all_time = all_time;
        game.note_chips_and_table();
        game
    }

    /// Continues a saved game. Table numbers from the file are kept in range.
    pub fn from_save(data: SaveData, all_time: Stats) -> Blackjack {
        let highest = data.highest_table.clamp(1, table::COUNT);
        let table = data.table.clamp(1, highest);
        let mut game = Blackjack::with_shoe(data.name, data.chips, table, highest, Shoe::new());
        game.game_stats = data.stats;
        game.all_time = all_time;
        game.note_chips_and_table();
        game
    }

    fn with_shoe(name: String, chips: u32, table: u32, highest_table: u32, shoe: Shoe) -> Blackjack {
        Blackjack {
            name,
            chips,
            table,
            highest_table,
            shoe,
            hands: Vec::new(),
            dealer: Hand::new(),
            phase: if chips == 0 { Phase::GameOver } else { Phase::Betting },
            round_start_chips: chips,
            game_stats: Stats::starting(chips, highest_table),
            all_time: Stats::starting(chips, highest_table),
        }
    }

    // ----- What a front-end can ask -----

    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn chips(&self) -> u32 {
        self.chips
    }

    /// The table the player sits at.
    pub fn table(&self) -> u32 {
        self.table
    }

    /// The highest opened table; tables 1 to this one are open.
    pub fn highest_table(&self) -> u32 {
        self.highest_table
    }

    pub fn phase(&self) -> Phase {
        self.phase
    }

    /// The shoe, to show how many cards are in it and how many are used.
    pub fn shoe(&self) -> &Shoe {
        &self.shoe
    }

    /// The player's hands of the current (or just finished) round.
    pub fn hands(&self) -> &[PlayerHand] {
        &self.hands
    }

    /// The dealer's cards. While `dealer_hole_hidden()` is true, only the first one may be shown.
    pub fn dealer(&self) -> &Hand {
        &self.dealer
    }

    /// True while the dealer's second card is still face down. After a surrender or a bust the
    /// dealer never turns it over, so it stays hidden until the next round.
    pub fn dealer_hole_hidden(&self) -> bool {
        let given_up = |hand: &PlayerHand| {
            matches!(hand.end, Some(HandEnd::Bust | HandEnd::Surrender))
        };
        match self.phase {
            Phase::Insurance { .. } | Phase::PlayerTurn { .. } => true,
            _ => !self.hands.is_empty() && self.hands.iter().all(given_up),
        }
    }

    /// Last chance: below table 1's smallest bet the only bet is all-in (at table 1).
    pub fn is_last_chance(&self) -> bool {
        self.phase == Phase::Betting && self.chips < table::smallest_bet(1)
    }

    /// Double: first two cards of the hand, and chips for a second bet.
    pub fn can_double(&self) -> bool {
        let Phase::PlayerTurn { hand } = self.phase else {
            return false;
        };
        let ph = &self.hands[hand];
        ph.hand.cards().len() == 2 && self.chips >= ph.bet
    }

    /// Surrender: first two cards, and not after a split.
    pub fn can_surrender(&self) -> bool {
        let Phase::PlayerTurn { hand } = self.phase else {
            return false;
        };
        self.hands.len() == 1 && self.hands[hand].hand.cards().len() == 2
    }

    /// Split: a pair of the same rank, fewer than 4 hands, and chips for a second bet.
    pub fn can_split(&self) -> bool {
        let Phase::PlayerTurn { hand } = self.phase else {
            return false;
        };
        let ph = &self.hands[hand];
        ph.hand.is_pair() && self.hands.len() < MAX_HANDS && self.chips >= ph.bet
    }

    /// Statistics of this game.
    pub fn game_stats(&self) -> &Stats {
        &self.game_stats
    }

    /// Statistics of all games, this one included.
    pub fn all_time_stats(&self) -> &Stats {
        &self.all_time
    }

    /// Everything that has to survive closing the game.
    pub fn save_data(&self) -> SaveData {
        SaveData {
            version: save::VERSION,
            name: self.name.clone(),
            chips: self.chips,
            table: self.table,
            highest_table: self.highest_table,
            stats: self.game_stats.clone(),
        }
    }

    // ----- What a front-end can do -----

    /// Applies the player's choice and returns what happened.
    pub fn apply(&mut self, action: Action) -> Result<Vec<Event>, ActionError> {
        let mut events = Vec::new();
        match (self.phase, action) {
            (Phase::Betting, Action::Bet(n)) => self.bet(n, &mut events)?,
            (Phase::Betting, Action::AllIn) => self.all_in(&mut events),
            (Phase::Betting, Action::ChangeTable(t)) => self.change_table(t)?,
            (Phase::MoveDownOffer { target }, Action::MoveDown(yes)) => {
                self.move_down(target, yes, &mut events)
            }
            (Phase::Insurance { cost }, Action::Insurance(yes)) => {
                self.insurance(cost, yes, &mut events)
            }
            (Phase::PlayerTurn { hand }, Action::Hit) => self.hit(hand, &mut events),
            (Phase::PlayerTurn { hand }, Action::Stand) => self.stand(hand, &mut events),
            (Phase::PlayerTurn { hand }, Action::Double) => self.double(hand, &mut events)?,
            (Phase::PlayerTurn { hand }, Action::Surrender) => self.surrender(hand, &mut events)?,
            (Phase::PlayerTurn { hand }, Action::Split) => self.split(hand, &mut events)?,
            (Phase::RoundOver, Action::NextRound) => self.start_betting(&mut events),
            (Phase::GameOver, Action::NewGame) => self.new_game(),
            _ => return Err(ActionError::WrongPhase),
        }
        Ok(events)
    }

    // ----- Betting and tables -----

    fn bet(&mut self, n: usize, events: &mut Vec<Event>) -> Result<(), ActionError> {
        if !(1..=5).contains(&n) {
            return Err(ActionError::Invalid);
        }
        let bets = table::bets(self.table);
        if self.chips < bets[0] {
            // Not even the smallest bet: offer the highest table the player can pay.
            let target = table::best_payable(self.highest_table, self.chips)
                .ok_or(ActionError::NotEnoughChips)?;
            self.phase = Phase::MoveDownOffer { target };
            return Ok(());
        }
        let bet = bets[n - 1];
        if bet > self.chips {
            return Err(ActionError::NotEnoughChips);
        }
        self.place_bet(bet, false, events);
        Ok(())
    }

    /// Bets everything. The player stays at their table; only the last chance is at table 1.
    fn all_in(&mut self, events: &mut Vec<Event>) {
        if self.is_last_chance() {
            self.table = 1;
        }
        self.place_bet(self.chips, true, events);
    }

    fn change_table(&mut self, table: u32) -> Result<(), ActionError> {
        if !(1..=self.highest_table).contains(&table) {
            return Err(ActionError::Invalid);
        }
        self.table = table;
        Ok(())
    }

    fn move_down(&mut self, target: u32, yes: bool, events: &mut Vec<Event>) {
        if yes {
            self.table = target;
            events.push(Event::MovedToTable { table: target });
        }
        self.start_betting(events);
    }

    /// Clears the table (cards go to the discard pile), reshuffles if the cut card
    /// was reached, and waits for the next bet.
    fn start_betting(&mut self, events: &mut Vec<Event>) {
        for mut ph in self.hands.drain(..) {
            self.shoe.discard(ph.hand.take_cards());
        }
        self.shoe.discard(self.dealer.take_cards());

        if self.shoe.needs_reshuffle() {
            self.shoe.reshuffle();
            events.push(Event::Reshuffled);
        }
        self.phase = Phase::Betting;
    }

    fn new_game(&mut self) {
        self.chips = START_CHIPS;
        self.table = 1;
        self.highest_table = 1;
        self.shoe = Shoe::new();
        self.hands.clear();
        self.dealer = Hand::new();
        self.phase = Phase::Betting;
        self.game_stats = Stats::starting(START_CHIPS, 1);
        self.note_chips_and_table();
    }

    // ----- Dealing, insurance and Blackjack -----

    /// Takes the bet, deals player, dealer, player, dealer and goes on with
    /// insurance or the Blackjack check.
    fn place_bet(&mut self, bet: u32, all_in: bool, events: &mut Vec<Event>) {
        self.round_start_chips = self.chips;
        self.chips -= bet;
        events.push(Event::BetPlaced {
            bet,
            chips_left: self.chips,
            all_in,
        });

        let mut player = PlayerHand::new(bet);
        self.dealer = Hand::new();
        for _ in 0..2 {
            player.hand.add(self.shoe.draw());
            self.dealer.add(self.shoe.draw());
        }
        events.push(Event::Dealt {
            player: player.hand.clone(),
            dealer_up: self.dealer.cards()[0],
        });
        self.hands = vec![player];

        // Insurance if the dealer shows an Ace (asked before the Blackjack check)
        if self.dealer.cards()[0].rank == Rank::Ace && !self.hands[0].hand.is_blackjack() {
            let cost = insurance_cost(bet);
            if cost > 0 && self.chips >= cost {
                self.phase = Phase::Insurance { cost };
                return;
            }
            events.push(Event::InsuranceNotAffordable);
        }
        self.check_blackjack(events);
    }

    fn insurance(&mut self, cost: u32, yes: bool, events: &mut Vec<Event>) {
        if yes {
            self.chips -= cost;
            self.both(|s| s.insurances += 1);
            events.push(Event::InsuranceTaken {
                cost,
                chips_left: self.chips,
            });
            if self.dealer.is_blackjack() {
                let back = insurance_payout(cost);
                self.chips += back;
                events.push(Event::InsuranceWon { amount: back - cost });
            } else {
                events.push(Event::InsuranceLost { cost });
            }
        }
        self.check_blackjack(events);
    }

    /// Anyone has Blackjack? Then the round ends at once, otherwise the player's turn starts.
    fn check_blackjack(&mut self, events: &mut Vec<Event>) {
        let player_bj = self.hands[0].hand.is_blackjack();
        let dealer_bj = self.dealer.is_blackjack();
        if !player_bj && !dealer_bj {
            self.next_hand(0, events);
            return;
        }

        if player_bj {
            self.both(|s| s.blackjacks += 1);
        }
        let outcome = match (player_bj, dealer_bj) {
            (true, true) => Outcome::Push,
            (true, false) => Outcome::Blackjack,
            _ => Outcome::Loss,
        };
        let bet = self.hands[0].bet;
        let back = payout(outcome, bet);
        self.chips += back;
        events.push(Event::BlackjackSettled {
            outcome,
            bet,
            payout: back,
            dealer: self.dealer.clone(),
        });
        self.end_round(events);
    }

    // ----- The player's turn -----

    fn hit(&mut self, i: usize, events: &mut Vec<Event>) {
        let card = self.shoe.draw();
        self.hands[i].hand.add(card);
        events.push(Event::Hit {
            hand: i,
            hands: self.hand_copies(),
        });
        if self.hands[i].hand.is_bust() {
            self.hands[i].end = Some(HandEnd::Bust);
            events.push(Event::Bust { hand: i });
        }
        self.after_action(i, events);
    }

    fn stand(&mut self, i: usize, events: &mut Vec<Event>) {
        self.hands[i].end = Some(HandEnd::Stand);
        events.push(Event::Stood { hand: i });
        self.after_action(i, events);
    }

    fn double(&mut self, i: usize, events: &mut Vec<Event>) -> Result<(), ActionError> {
        if !self.can_double() {
            return Err(ActionError::CantDouble);
        }
        self.chips -= self.hands[i].bet;
        self.hands[i].bet *= 2;
        self.hands[i].doubled = true;
        self.both(|s| s.doubles += 1);
        let card = self.shoe.draw();
        self.hands[i].hand.add(card);
        events.push(Event::Doubled {
            hand: i,
            bet: self.hands[i].bet,
            hands: self.hand_copies(),
        });

        // Exactly one card, then the hand is finished.
        if self.hands[i].hand.is_bust() {
            self.hands[i].end = Some(HandEnd::Bust);
            events.push(Event::Bust { hand: i });
        } else {
            self.hands[i].end = Some(HandEnd::Stand);
        }
        self.after_action(i, events);
        Ok(())
    }

    fn surrender(&mut self, i: usize, events: &mut Vec<Event>) -> Result<(), ActionError> {
        if !self.can_surrender() {
            return Err(ActionError::CantSurrender);
        }
        self.hands[i].end = Some(HandEnd::Surrender);
        self.both(|s| s.surrenders += 1);
        events.push(Event::Surrendered { hand: i });
        self.after_action(i, events);
        Ok(())
    }

    /// Splits hand `i` into two hands with the same bet; each gets a second card.
    /// Split Aces get exactly one card each and stand.
    fn split(&mut self, i: usize, events: &mut Vec<Event>) -> Result<(), ActionError> {
        if !self.can_split() {
            return Err(ActionError::CantSplit);
        }
        let bet = self.hands[i].bet;
        self.chips -= bet;
        self.both(|s| s.splits += 1);

        let aces = self.hands[i].hand.cards()[0].rank == Rank::Ace;
        let mut new_hand = PlayerHand::new(bet);
        new_hand.hand.add(self.hands[i].hand.split_off());

        let card = self.shoe.draw();
        self.hands[i].hand.add(card);
        new_hand.hand.add(self.shoe.draw());
        self.hands.insert(i + 1, new_hand);

        if aces {
            self.hands[i].end = Some(HandEnd::Stand);
            self.hands[i + 1].end = Some(HandEnd::Stand);
        }
        events.push(Event::Split {
            hand: i,
            chips_left: self.chips,
            hands: self.hand_copies(),
            aces,
        });

        if aces {
            self.next_hand(i + 2, events);
        } else {
            self.after_action(i, events);
        }
        Ok(())
    }

    /// After an action on hand `i`: stand automatically at 21, keep playing the hand,
    /// or go on with the next unfinished hand.
    fn after_action(&mut self, i: usize, events: &mut Vec<Event>) {
        if self.hands[i].end.is_none() && self.hands[i].hand.total() == 21 {
            self.hands[i].end = Some(HandEnd::Stand);
            events.push(Event::TwentyOne { hand: i });
        }
        if self.hands[i].end.is_none() {
            self.phase = Phase::PlayerTurn { hand: i };
        } else {
            self.next_hand(i + 1, events);
        }
    }

    /// Moves the turn to the first unfinished hand from `from` on.
    /// When all hands are finished, the dealer plays and the round is settled.
    fn next_hand(&mut self, from: usize, events: &mut Vec<Event>) {
        for i in from..self.hands.len() {
            if self.hands[i].end.is_some() {
                continue;
            }
            if self.hands.len() > 1 {
                events.push(Event::NextHand {
                    hand: i,
                    hands: self.hand_copies(),
                });
            }
            if self.hands[i].hand.total() == 21 {
                self.hands[i].end = Some(HandEnd::Stand);
                events.push(Event::TwentyOne { hand: i });
                continue;
            }
            self.phase = Phase::PlayerTurn { hand: i };
            return;
        }
        self.dealer_and_settle(events);
    }

    // ----- Dealer and settling -----

    /// The dealer plays when at least one hand still stands: draws until 17 or more
    /// and stands on every 17 (also soft 17). Then every hand is settled.
    fn dealer_and_settle(&mut self, events: &mut Vec<Event>) {
        if self.hands.iter().any(|ph| ph.end == Some(HandEnd::Stand)) {
            events.push(Event::DealerReveals {
                dealer: self.dealer.clone(),
            });
            while self.dealer.total() < 17 {
                let card = self.shoe.draw();
                self.dealer.add(card);
                events.push(Event::DealerDraws {
                    dealer: self.dealer.clone(),
                });
            }
            if self.dealer.is_bust() {
                events.push(Event::DealerBust);
            }
        }

        let count = self.hands.len();
        for i in 0..count {
            let outcome = settle(&self.hands[i], &self.dealer);
            let bet = self.hands[i].bet;
            let back = payout(outcome, bet);
            self.chips += back;
            if outcome == Outcome::Win && self.hands[i].doubled {
                self.both(|s| s.doubles_won += 1);
            }
            events.push(Event::HandSettled {
                hand: i,
                of: count,
                outcome,
                bet,
                payout: back,
            });
        }
        self.end_round(events);
    }

    /// Counts the round, opens new tables and checks that the player can still pay their table.
    fn end_round(&mut self, events: &mut Vec<Event>) {
        let net = i64::from(self.chips) - i64::from(self.round_start_chips);
        self.both(|s| s.record_round(net));

        events.push(Event::RoundEnded { chips: self.chips });
        if self.chips == 0 {
            self.phase = Phase::GameOver;
            return;
        }

        let reached = table::opened_by(self.chips);
        for t in self.highest_table + 1..=reached {
            events.push(Event::TableUnlocked { table: t });
        }
        self.highest_table = self.highest_table.max(reached);
        self.note_chips_and_table();

        self.phase = Phase::RoundOver;
        if self.table > 1 && self.chips < table::smallest_bet(self.table) {
            match table::best_payable(self.highest_table, self.chips) {
                // No table is payable: back to table 1, where Last chance applies.
                None => {
                    self.table = 1;
                    events.push(Event::MovedToTable { table: 1 });
                }
                Some(target) => self.phase = Phase::MoveDownOffer { target },
            }
        }
    }

    fn hand_copies(&self) -> Vec<Hand> {
        self.hands.iter().map(|ph| ph.hand.clone()).collect()
    }

    /// Counts something in both statistics, this game and all time.
    fn both(&mut self, count: impl Fn(&mut Stats)) {
        count(&mut self.game_stats);
        count(&mut self.all_time);
    }

    /// Most chips and the highest table only go up, in both statistics.
    fn note_chips_and_table(&mut self) {
        let (chips, table) = (self.chips, self.highest_table);
        self.both(|s| {
            s.note_chips(chips);
            s.note_table(table);
        });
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
    use crate::card::Rank::*;
    use crate::card::Suit;

    fn card(rank: Rank) -> Card {
        Card { rank, suit: Suit::Hearts }
    }

    fn hand(ranks: &[Rank]) -> Hand {
        let mut h = Hand::new();
        for &rank in ranks {
            h.add(card(rank));
        }
        h
    }

    /// A game with `chips` at `table` whose shoe deals `ranks` in exactly this order.
    /// Deal order: player, dealer, player, dealer; then every further card.
    fn game_at(chips: u32, table: u32, highest: u32, ranks: &[Rank]) -> Blackjack {
        let cards: Vec<Card> = ranks.iter().map(|&r| card(r)).collect();
        Blackjack::with_shoe("Test".to_string(), chips, table, highest, Shoe::stacked(&cards))
    }

    fn game(chips: u32, ranks: &[Rank]) -> Blackjack {
        game_at(chips, 1, 1, ranks)
    }

    /// All `HandSettled` outcomes of a list of events.
    fn outcomes(events: &[Event]) -> Vec<Outcome> {
        events
            .iter()
            .filter_map(|e| match e {
                Event::HandSettled { outcome, .. } => Some(*outcome),
                _ => None,
            })
            .collect()
    }

    // ----- settle() -----

    fn standing(ranks: &[Rank]) -> PlayerHand {
        PlayerHand {
            hand: hand(ranks),
            bet: 100,
            end: Some(HandEnd::Stand),
            doubled: false,
        }
    }

    #[test]
    fn split_21_does_not_beat_dealer_21() {
        let ph = standing(&[Ace, King]);
        let dealer = hand(&[Seven, Four, Queen]);
        assert_eq!(settle(&ph, &dealer), Outcome::Push);
    }

    #[test]
    fn higher_total_wins_and_dealer_bust_wins() {
        let ph = standing(&[King, Nine]);
        assert_eq!(settle(&ph, &hand(&[King, Eight])), Outcome::Win);
        assert_eq!(settle(&ph, &hand(&[King, Six, Nine])), Outcome::Win);
        assert_eq!(settle(&ph, &hand(&[King, Queen])), Outcome::Loss);
    }

    #[test]
    fn bust_loses_even_if_dealer_busts() {
        let mut ph = standing(&[King, Six, Nine]);
        ph.end = Some(HandEnd::Bust);
        assert_eq!(settle(&ph, &hand(&[King, Six, Nine])), Outcome::Loss);
    }

    // ----- Whole rounds with fixed cards -----

    #[test]
    fn player_blackjack_pays_3_to_2() {
        let mut g = game(1000, &[Ace, Nine, King, Seven]);
        let events = g.apply(Action::Bet(3)).unwrap();
        assert!(events.iter().any(|e| matches!(
            e,
            Event::BlackjackSettled { outcome: Outcome::Blackjack, payout: 250, .. }
        )));
        assert_eq!(g.chips(), 1150);
        assert_eq!(g.phase(), Phase::RoundOver);
    }

    #[test]
    fn dealer_stands_on_soft_17() {
        // Player 10 + 9, dealer 6 + Ace = soft 17; the Five must not be drawn.
        let mut g = game(1000, &[Ten, Six, Nine, Ace, Five]);
        g.apply(Action::Bet(3)).unwrap();
        let events = g.apply(Action::Stand).unwrap();
        assert_eq!(g.dealer().cards().len(), 2);
        assert_eq!(outcomes(&events), vec![Outcome::Win]);
        assert_eq!(g.chips(), 1100);
    }

    #[test]
    fn dealer_draws_below_17() {
        // Dealer 10 + 6 = 16 draws a Five = 21 and beats the player's 19.
        let mut g = game(1000, &[Ten, Ten, Nine, Six, Five]);
        g.apply(Action::Bet(3)).unwrap();
        let events = g.apply(Action::Stand).unwrap();
        assert_eq!(g.dealer().total(), 21);
        assert_eq!(outcomes(&events), vec![Outcome::Loss]);
        assert_eq!(g.chips(), 900);
    }

    #[test]
    fn bust_ends_the_hand_and_the_dealer_skips() {
        let mut g = game(1000, &[Ten, Ten, Six, Six, Ten]);
        g.apply(Action::Bet(3)).unwrap();
        let events = g.apply(Action::Hit).unwrap();
        assert!(events.contains(&Event::Bust { hand: 0 }));
        assert_eq!(g.dealer().cards().len(), 2);
        assert_eq!(outcomes(&events), vec![Outcome::Loss]);
    }

    #[test]
    fn hit_to_21_stands_automatically() {
        let mut g = game(1000, &[Ten, Ten, Five, Seven, Six]);
        g.apply(Action::Bet(3)).unwrap();
        let events = g.apply(Action::Hit).unwrap();
        assert!(events.contains(&Event::TwentyOne { hand: 0 }));
        assert_eq!(outcomes(&events), vec![Outcome::Win]);
    }

    #[test]
    fn split_aces_get_one_card_each_and_21_pays_1_to_1() {
        // Player A + A, dealer 9 + 7; split: King to hand 1, Five to hand 2; dealer draws a Two.
        let mut g = game(1000, &[Ace, Nine, Ace, Seven, King, Five, Two]);
        g.apply(Action::Bet(3)).unwrap();
        let events = g.apply(Action::Split).unwrap();
        assert_eq!(g.hands().len(), 2);
        assert_eq!(g.hands()[0].hand.cards().len(), 2);
        assert_eq!(g.hands()[1].hand.cards().len(), 2);
        // Ace + King after a split is a Win (1:1), not a Blackjack.
        assert_eq!(outcomes(&events), vec![Outcome::Win, Outcome::Loss]);
        assert_eq!(g.chips(), 1000);
        assert_eq!(g.phase(), Phase::RoundOver);
    }

    #[test]
    fn resplit_up_to_4_hands_then_no_more() {
        let mut g = game(
            1000,
            &[Eight, Ten, Eight, Seven, Eight, Eight, Eight, Three, Two, Four],
        );
        g.apply(Action::Bet(3)).unwrap();
        g.apply(Action::Split).unwrap(); // 2 hands: [8 8] [8 8]
        g.apply(Action::Split).unwrap(); // 3 hands: [8 8] [8 3] [8 8]
        g.apply(Action::Split).unwrap(); // 4 hands: [8 2] [8 4] [8 3] [8 8]
        assert_eq!(g.hands().len(), 4);
        assert_eq!(g.chips(), 600);

        g.apply(Action::Stand).unwrap();
        g.apply(Action::Stand).unwrap();
        g.apply(Action::Stand).unwrap();
        // The last hand is a pair of Eights, but 4 hands are the maximum.
        assert_eq!(g.phase(), Phase::PlayerTurn { hand: 3 });
        assert_eq!(g.apply(Action::Split), Err(ActionError::CantSplit));

        let events = g.apply(Action::Stand).unwrap();
        assert_eq!(outcomes(&events), vec![Outcome::Loss; 4]);
        assert_eq!(g.chips(), 600);
    }

    #[test]
    fn after_a_split_double_is_allowed_but_surrender_is_not() {
        // Player 5 + 5, dealer 10 + 8; split: Six to hand 1, Four to hand 2; double draws a Ten.
        let mut g = game(1000, &[Five, Ten, Five, Eight, Six, Four, Ten]);
        g.apply(Action::Bet(3)).unwrap();
        g.apply(Action::Split).unwrap();
        assert_eq!(g.apply(Action::Surrender), Err(ActionError::CantSurrender));

        g.apply(Action::Double).unwrap(); // hand 1: 5 + 6 + 10 = 21 with a bet of 200
        let events = g.apply(Action::Stand).unwrap(); // hand 2: 9
        assert_eq!(outcomes(&events), vec![Outcome::Win, Outcome::Loss]);
        assert_eq!(g.chips(), 1100);
    }

    #[test]
    fn double_needs_chips_for_a_second_bet() {
        let mut g = game(100, &[Ten, Ten, Five, Seven]);
        g.apply(Action::Bet(3)).unwrap();
        assert_eq!(g.chips(), 0);
        assert_eq!(g.apply(Action::Double), Err(ActionError::CantDouble));
    }

    #[test]
    fn the_hole_card_stays_hidden_when_the_dealer_never_turns_it_over() {
        use Action::*;
        // The cards, what the player does after a bet of 100, and whether the card is still hidden.
        let rounds: [(&[Rank], &[Action], bool); 7] = [
            (&[Ten, Ten, Six, Seven], &[], true),
            (&[Ten, Ten, Six, Seven], &[Surrender], true),
            (&[Ten, Ten, Six, Six, Ten], &[Hit], true),
            (&[Ten, Ten, Six, Seven], &[Stand], false),
            // One hand busts, but the other one stands.
            (&[Eight, Ten, Eight, Seven, Six, King, King], &[Split, Hit, Stand], false),
            // A Blackjack of the player, and one of the dealer.
            (&[Ace, Nine, King, Seven], &[], false),
            (&[Ten, Ace, Nine, King], &[Insurance(false)], false),
        ];
        for (cards, actions, hidden) in rounds {
            let mut g = game(1000, cards);
            assert!(!g.dealer_hole_hidden());
            g.apply(Bet(3)).unwrap();
            for &action in actions {
                assert!(g.dealer_hole_hidden());
                g.apply(action).unwrap();
            }
            assert_eq!(g.dealer_hole_hidden(), hidden, "{cards:?} {actions:?}");
        }
    }

    #[test]
    fn surrender_gives_half_back() {
        let mut g = game(1000, &[Ten, Ten, Six, Seven]);
        g.apply(Action::Bet(3)).unwrap();
        let events = g.apply(Action::Surrender).unwrap();
        assert_eq!(outcomes(&events), vec![Outcome::Surrender]);
        assert_eq!(g.dealer().cards().len(), 2);
        assert_eq!(g.chips(), 950);
    }

    #[test]
    fn insurance_pays_when_the_dealer_has_blackjack() {
        let mut g = game(1000, &[Ten, Ace, Nine, King]);
        g.apply(Action::Bet(3)).unwrap();
        assert_eq!(g.phase(), Phase::Insurance { cost: 50 });
        let events = g.apply(Action::Insurance(true)).unwrap();
        assert!(events.contains(&Event::InsuranceWon { amount: 100 }));
        // Lost the bet (100), won the insurance (+100): no change.
        assert_eq!(g.chips(), 1000);
        assert_eq!(g.phase(), Phase::RoundOver);
    }

    #[test]
    fn insurance_is_lost_without_dealer_blackjack() {
        let mut g = game(1000, &[Ten, Ace, Nine, Five, Ten, Four]);
        g.apply(Action::Bet(3)).unwrap();
        let events = g.apply(Action::Insurance(true)).unwrap();
        assert!(events.contains(&Event::InsuranceLost { cost: 50 }));
        assert_eq!(g.phase(), Phase::PlayerTurn { hand: 0 });
        assert_eq!(g.chips(), 850);
    }

    #[test]
    fn no_insurance_question_with_player_blackjack() {
        let mut g = game(1000, &[Ace, Ace, King, Nine]);
        let events = g.apply(Action::Bet(3)).unwrap();
        assert!(events.iter().any(|e| matches!(
            e,
            Event::BlackjackSettled { outcome: Outcome::Blackjack, .. }
        )));
    }

    #[test]
    fn last_chance_goes_all_in_at_table_1() {
        let mut g = game_at(10, 3, 3, &[Ten, Ten, Nine, Eight]);
        assert!(g.is_last_chance());
        assert_eq!(g.apply(Action::Bet(1)), Err(ActionError::NotEnoughChips));

        let events = g.apply(Action::AllIn).unwrap();
        assert!(events.contains(&Event::BetPlaced { bet: 10, chips_left: 0, all_in: true }));
        assert_eq!(g.table(), 1);
        g.apply(Action::Stand).unwrap();
        assert_eq!(g.chips(), 20);
    }

    #[test]
    fn all_in_bets_more_than_the_table_allows_and_keeps_the_table() {
        // Table 2 ends at 600 chips.
        let mut g = game_at(5050, 2, 5, &[Ten, Ten, Nine, Eight]);
        let events = g.apply(Action::AllIn).unwrap();
        assert!(events.contains(&Event::BetPlaced { bet: 5050, chips_left: 0, all_in: true }));
        // Nothing is left for a second bet.
        assert!(!g.can_double() && !g.can_split());
        g.apply(Action::Stand).unwrap();
        assert_eq!((g.chips(), g.table(), g.highest_table()), (10_100, 2, 10));
        assert_eq!(g.phase(), Phase::RoundOver);
    }

    #[test]
    fn a_lost_all_in_is_game_over() {
        let mut g = game(1000, &[Ten, Ten, Eight, Nine]);
        g.apply(Action::AllIn).unwrap();
        // Only before a round.
        assert_eq!(g.apply(Action::AllIn), Err(ActionError::WrongPhase));
        g.apply(Action::Stand).unwrap();
        assert_eq!((g.chips(), g.phase()), (0, Phase::GameOver));
    }

    #[test]
    fn all_in_works_at_a_table_that_is_too_expensive() {
        // 50 chips at table 3 (smallest bet 60): the player stays there and bets them all.
        let mut g = game_at(50, 3, 3, &[Ten, Ace, Nine, Eight]);
        g.apply(Action::Bet(1)).unwrap();
        g.apply(Action::MoveDown(false)).unwrap();
        // The dealer shows an Ace, but nothing is left for insurance.
        let events = g.apply(Action::AllIn).unwrap();
        assert!(events.contains(&Event::InsuranceNotAffordable));
        assert_eq!((g.table(), g.phase()), (3, Phase::PlayerTurn { hand: 0 }));
    }

    #[test]
    fn a_new_table_opens_after_the_round() {
        let mut g = game(1950, &[Ten, Ten, Nine, Eight]);
        g.apply(Action::Bet(5)).unwrap(); // 300
        let events = g.apply(Action::Stand).unwrap();
        assert!(events.contains(&Event::TableUnlocked { table: 2 }));
        assert_eq!(g.highest_table(), 2);
        assert_eq!(g.table(), 1); // the player stays at their table
    }

    #[test]
    fn move_down_offer_after_a_round() {
        // Table 2 with 70 chips: bet 40, lose, 30 left < 40.
        let mut g = game_at(70, 2, 2, &[Ten, Ten, Seven, Nine]);
        g.apply(Action::Bet(1)).unwrap();
        g.apply(Action::Stand).unwrap();
        assert_eq!(g.phase(), Phase::MoveDownOffer { target: 1 });

        let events = g.apply(Action::MoveDown(true)).unwrap();
        assert!(events.contains(&Event::MovedToTable { table: 1 }));
        assert_eq!(g.table(), 1);
        assert_eq!(g.phase(), Phase::Betting);
    }

    #[test]
    fn move_down_offer_when_betting() {
        // Table 3 (smallest bet 60) with 50 chips; table 2 (smallest 40) is payable.
        let mut g = game_at(50, 3, 3, &[]);
        g.apply(Action::Bet(1)).unwrap();
        assert_eq!(g.phase(), Phase::MoveDownOffer { target: 2 });

        g.apply(Action::MoveDown(false)).unwrap();
        assert_eq!((g.phase(), g.table()), (Phase::Betting, 3));

        g.apply(Action::Bet(4)).unwrap(); // asked again on every try
        g.apply(Action::MoveDown(true)).unwrap();
        assert_eq!((g.phase(), g.table()), (Phase::Betting, 2));
        assert_eq!(g.chips(), 50);
    }

    #[test]
    fn below_20_chips_at_a_higher_table_moves_to_table_1() {
        let mut g = game_at(50, 2, 2, &[Ten, Ten, Seven, Nine]);
        g.apply(Action::Bet(1)).unwrap();
        let events = g.apply(Action::Stand).unwrap();
        assert!(events.contains(&Event::MovedToTable { table: 1 }));
        assert_eq!((g.phase(), g.table(), g.chips()), (Phase::RoundOver, 1, 10));
    }

    #[test]
    fn change_table_only_to_open_tables() {
        let mut g = game_at(5000, 1, 3, &[]);
        assert_eq!(g.apply(Action::ChangeTable(4)), Err(ActionError::Invalid));
        g.apply(Action::ChangeTable(3)).unwrap();
        assert_eq!(g.table(), 3);
    }

    #[test]
    fn game_over_and_new_game() {
        let mut g = game(20, &[Ten, Ten, Seven, Nine]);
        g.apply(Action::Bet(1)).unwrap();
        g.apply(Action::Stand).unwrap();
        assert_eq!(g.phase(), Phase::GameOver);

        g.apply(Action::NewGame).unwrap();
        assert_eq!((g.phase(), g.chips(), g.table()), (Phase::Betting, 1000, 1));
    }

    #[test]
    fn actions_in_the_wrong_phase_change_nothing() {
        let mut g = game(1000, &[]);
        assert_eq!(g.apply(Action::Hit), Err(ActionError::WrongPhase));
        assert_eq!(g.apply(Action::NextRound), Err(ActionError::WrongPhase));
        assert_eq!((g.phase(), g.chips()), (Phase::Betting, 1000));
    }

    #[test]
    fn next_round_puts_the_cards_on_the_discard_pile() {
        // Three spare cards stay in the shoe, so no reshuffle happens.
        let mut g = game(1000, &[Ten, Ten, Nine, Eight, Two, Two, Two]);
        g.apply(Action::Bet(1)).unwrap();
        g.apply(Action::Stand).unwrap();
        g.apply(Action::NextRound).unwrap();
        assert_eq!(g.shoe.discarded(), 4);
        assert!(g.hands().is_empty());
        assert_eq!(g.phase(), Phase::Betting);
    }

    // ----- Statistics -----

    #[test]
    fn a_round_counts_by_its_net_result() {
        // Player 8 + 8, dealer 10 + 7. Split: Three to hand 1, Ten to hand 2.
        // Hand 1 doubles (Ten = 21), hand 2 stands on 18; both win.
        let mut g = game(1000, &[Eight, Ten, Eight, Seven, Three, Ten, Ten]);
        g.apply(Action::Bet(3)).unwrap();
        g.apply(Action::Split).unwrap();
        g.apply(Action::Double).unwrap();
        g.apply(Action::Stand).unwrap();
        assert_eq!(g.chips(), 1300);

        let s = g.game_stats();
        assert_eq!((s.rounds, s.wins, s.losses, s.pushes), (1, 1, 0, 0));
        assert_eq!((s.biggest_win, s.most_chips, s.current_streak), (300, 1300, 1));
        assert_eq!((s.splits, s.doubles, s.doubles_won), (1, 1, 1));
        assert_eq!(g.all_time_stats().rounds, 1);
    }

    #[test]
    fn one_won_and_one_lost_split_hand_is_a_push() {
        let mut g = game(1000, &[Ace, Nine, Ace, Seven, King, Five, Two]);
        g.apply(Action::Bet(3)).unwrap();
        g.apply(Action::Split).unwrap();
        let s = g.game_stats();
        assert_eq!((s.rounds, s.pushes), (1, 1));
        // 21 after a split is no Blackjack.
        assert_eq!(s.blackjacks, 0);
    }

    #[test]
    fn blackjack_surrender_and_insurance_are_counted() {
        let mut g = game(1000, &[Ace, Nine, King, Seven]);
        g.apply(Action::Bet(3)).unwrap();
        assert_eq!((g.game_stats().blackjacks, g.game_stats().wins), (1, 1));

        let mut g = game(1000, &[Ten, Ten, Six, Seven]);
        g.apply(Action::Bet(3)).unwrap();
        g.apply(Action::Surrender).unwrap();
        let s = g.game_stats();
        assert_eq!((s.surrenders, s.losses, s.biggest_loss), (1, 1, 50));

        // Insurance covers the dealer's Blackjack exactly: a push.
        let mut g = game(1000, &[Ten, Ace, Nine, King]);
        g.apply(Action::Bet(3)).unwrap();
        g.apply(Action::Insurance(true)).unwrap();
        let s = g.game_stats();
        assert_eq!((s.insurances, s.pushes), (1, 1));
    }

    #[test]
    fn a_new_table_is_counted() {
        let mut g = game(1950, &[Ten, Ten, Nine, Eight]);
        g.apply(Action::Bet(5)).unwrap();
        g.apply(Action::Stand).unwrap();
        assert_eq!(g.game_stats().highest_table, 2);
        assert_eq!(g.all_time_stats().highest_table, 2);
    }

    #[test]
    fn new_game_resets_this_game_but_not_all_time() {
        let mut g = game(20, &[Ten, Ten, Seven, Nine]);
        g.apply(Action::Bet(1)).unwrap();
        g.apply(Action::Stand).unwrap();
        assert_eq!(g.phase(), Phase::GameOver);
        assert_eq!(g.game_stats().losses, 1);

        g.apply(Action::NewGame).unwrap();
        assert_eq!(g.game_stats(), &Stats::starting(1000, 1));
        assert_eq!(g.all_time_stats().rounds, 1);
        assert_eq!(g.all_time_stats().most_chips, 1000);
    }

    #[test]
    fn a_saved_game_keeps_its_statistics() {
        let mut stats = Stats::starting(1000, 1);
        stats.record_round(500);
        let data = SaveData {
            version: save::VERSION,
            name: "Flo".to_string(),
            chips: 1500,
            table: 1,
            highest_table: 1,
            stats,
        };
        let all_time = Stats {
            rounds: 50,
            ..Stats::default()
        };

        let g = Blackjack::from_save(data, all_time);
        assert_eq!(g.game_stats().rounds, 1);
        assert_eq!(g.all_time_stats().rounds, 50);
        assert_eq!(g.all_time_stats().most_chips, 1500);
        assert_eq!(g.save_data().stats.rounds, 1);
    }
}
