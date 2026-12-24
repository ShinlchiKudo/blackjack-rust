//! Playback: shows what happened, one event after the other.
//!
//! The rules work out a whole step at once: right after "Stand" the dealer has already drawn
//! and the chips are already paid. The player should see that card by card. So playback keeps
//! its own picture of the table (`Shown`) and lets it catch up with the rules event by event.
//!
//! Every event comes in two steps: first its cards move (`TableCards`), and once they lie
//! still the texts change. So a total or "Bust!" appears when the card has landed.

use std::collections::VecDeque;

use blackjack::hand::Hand;
use blackjack::payout::Outcome;
use blackjack::rules::{Blackjack, Event, Phase};
use blackjack::stats::Stats;
use loadoutlab_engine::Texts;

use crate::chips::FLIGHT;
use crate::table_cards::{Place, TableCards};

/// How fast everything moves: 1 is normal speed. The speed setting will change it.
const SPEED: f32 = 1.0;

/// The pause after a message the player should read before it goes on, in seconds.
const PAUSE: f32 = 0.7;

/// The pause after a card has landed; the movement itself is most of the wait.
const CARD_PAUSE: f32 = 0.2;

/// Seconds for a result number to glide out of its bet.
const GLIDE: f32 = 0.8;

/// The table as the player sees it at this moment.
pub struct Shown {
    /// The table the player sits at.
    pub table: u32,
    /// The player's chips.
    pub chips: u32,
    /// The dealer's cards.
    pub dealer: Hand,
    /// True while the dealer's second card lies face down.
    pub hole_hidden: bool,
    /// The player's hands; more than one after a split.
    pub hands: Vec<ShownHand>,
    /// The hand the player is playing right now, counted from 0.
    pub active: Option<usize>,
    /// The messages in the middle of the table, one per line.
    pub messages: Vec<String>,
    /// The statistics of this game as the player has seen them: the rules count a round at
    /// once, these only once everything of it is shown.
    pub stats: Stats,
}

/// One hand of the player on the table.
pub struct ShownHand {
    /// Its cards.
    pub hand: Hand,
    /// The chips bet on it.
    pub bet: u32,
    /// After a split, every hand says itself how it ended, for example "You win 100 chips."
    pub result: Option<String>,
}

/// A hand's result on its way: a win flies up into the total, a loss sinks and fades.
pub struct Glide {
    /// What it says, for example "+100" or "−100".
    pub text: String,
    /// True for a win, false for a loss.
    pub win: bool,
    /// The hand it comes from, counted from 0.
    pub hand: usize,
    /// How many hands there are, to know where that hand lies.
    pub hands: usize,
    /// What the total gets once the number has arrived: the chips that come back.
    payout: u32,
    /// How far it is: 0 at the start, 1 at the end.
    pub progress: f32,
}

/// Plays the events of the rules at a speed the player can follow.
pub struct Playback {
    /// What is on the table right now.
    pub shown: Shown,
    /// The cards as they lie and move.
    pub table_cards: TableCards,
    /// The result numbers on their way.
    pub glides: Vec<Glide>,
    /// The events the player hasn't seen yet.
    waiting: VecDeque<Event>,
    /// The event whose cards are moving; its texts follow once they lie still.
    moving: Option<Event>,
    /// Seconds until the next event.
    pause: f32,
}

impl Playback {
    /// Starts with the table as the rules have it.
    pub fn new(rules: &Blackjack) -> Playback {
        let mut playback = Playback {
            shown: Shown {
                table: rules.table(),
                chips: rules.chips(),
                dealer: Hand::new(),
                hole_hidden: false,
                hands: Vec::new(),
                active: None,
                messages: Vec::new(),
                stats: rules.game_stats().clone(),
            },
            table_cards: TableCards::new(),
            glides: Vec::new(),
            waiting: VecDeque::new(),
            moving: None,
            pause: 0.0,
        };
        playback.catch_up(rules);
        playback
    }

    /// True while there is still something to show: events, moving cards or result numbers.
    /// The rules are further than the table then.
    pub fn is_running(&self) -> bool {
        !self.waiting.is_empty()
            || self.moving.is_some()
            || self.table_cards.is_moving()
            || !self.glides.is_empty()
    }

    /// The chips as the player sees them: without the results that are still on their way,
    /// so the total jumps when a number arrives.
    pub fn shown_chips(&self) -> u32 {
        let in_flight: u32 = self.glides.iter().map(|glide| glide.payout).sum();
        self.shown.chips.saturating_sub(in_flight)
    }

    /// Takes the events of a new action. The messages of the last one disappear.
    pub fn play(&mut self, events: Vec<Event>) {
        self.shown.messages.clear();
        self.waiting.extend(events);
        self.pause = 0.0;
        // The chip lands on the oval first. The last chance has no flying chip yet.
        if let Some(Event::BetPlaced {
            last_chance: false, ..
        }) = self.waiting.front()
        {
            self.pause = FLIGHT;
        }
    }

    /// Lets time pass: moves the cards and the numbers, and shows the next events when their
    /// moment has come.
    pub fn update(&mut self, seconds: f32, rules: &Blackjack, texts: &Texts) {
        let seconds = seconds * SPEED;
        self.table_cards.update(seconds);
        for glide in &mut self.glides {
            glide.progress += seconds / GLIDE;
        }
        self.glides.retain(|glide| glide.progress < 1.0);
        self.pause = (self.pause - seconds).max(0.0);
        while self.pause == 0.0 && !self.table_cards.is_moving() {
            // The cards of the event have landed: now its texts.
            if let Some(event) = self.moving.take() {
                self.pause = pause_after(&event);
                self.show(event, rules, texts);
                continue;
            }
            let Some(event) = self.waiting.pop_front() else {
                break;
            };
            self.move_cards(&event, rules);
            self.moving = Some(event);
        }
        if !self.is_running() {
            self.catch_up(rules);
        }
    }

    /// Shows everything that is left at once: the cards jump to their places, the numbers
    /// arrive, all texts are there.
    pub fn finish(&mut self, rules: &Blackjack, texts: &Texts) {
        loop {
            self.table_cards.finish();
            if let Some(event) = self.moving.take() {
                self.show(event, rules, texts);
            }
            let Some(event) = self.waiting.pop_front() else {
                break;
            };
            self.move_cards(&event, rules);
            self.moving = Some(event);
        }
        self.glides.clear();
        self.pause = 0.0;
        self.catch_up(rules);
        // If that collected the cards, they are on the pile at once, too.
        self.table_cards.finish();
    }

    /// Shows one message in place of the ones before.
    pub fn say(&mut self, message: String) {
        self.shown.messages = vec![message];
    }

    /// Everything is shown: takes over exactly what the rules say now. That also clears the
    /// table for the next round, which has no event of its own.
    fn catch_up(&mut self, rules: &Blackjack) {
        // After NextRound or NewGame the rules hold no cards anymore: they go to the pile.
        if rules.hands().is_empty()
            && rules.dealer().cards().is_empty()
            && self.table_cards.lie_on_table()
        {
            self.table_cards.collect();
        }
        let shown = &mut self.shown;
        shown.table = rules.table();
        shown.chips = rules.chips();
        shown.dealer = rules.dealer().clone();
        shown.hole_hidden = rules.dealer_hole_hidden();
        shown.stats.clone_from(rules.game_stats());
        shown.active = match rules.phase() {
            Phase::PlayerTurn { hand } => Some(hand),
            _ => None,
        };
        // The rules know nothing about the result texts, so each hand keeps its own.
        let results: Vec<Option<String>> = shown.hands.drain(..).map(|hand| hand.result).collect();
        for (index, player) in rules.hands().iter().enumerate() {
            shown.hands.push(ShownHand {
                hand: player.hand.clone(),
                bet: player.bet,
                result: results.get(index).cloned().flatten(),
            });
        }
    }

    /// Starts the cards of one event moving; its texts follow once they lie still.
    fn move_cards(&mut self, event: &Event, rules: &Blackjack) {
        let cards = &mut self.table_cards;
        match event {
            Event::Dealt { player, .. } => {
                // The dealer draws only later, so these are exactly the two dealt cards.
                let dealer = rules.dealer().cards();
                let player = player.cards();
                let first = Place::Player { hand: 0, index: 0 };
                let second = Place::Player { hand: 0, index: 1 };
                // As in a casino: player, dealer, player, and the dealer's hole card face down.
                cards.deal(player[0], first, true, false);
                cards.deal(dealer[0], Place::Dealer(0), true, false);
                cards.deal(player[1], second, true, false);
                cards.deal(dealer[1], Place::Dealer(1), false, false);
            }
            Event::Hit { hand, hands } => deal_last(cards, *hand, hands, false),
            // The card of a double lies across the hand.
            Event::Doubled { hand, hands, .. } => deal_last(cards, *hand, hands, true),
            Event::Split { hand, hands, .. } => {
                cards.split(*hand, hands.len());
                // Then each of the two hands gets its second card.
                for hand in [*hand, *hand + 1] {
                    let place = Place::Player { hand, index: 1 };
                    cards.deal(hands[hand].cards()[1], place, true, false);
                }
            }
            Event::DealerReveals { .. } | Event::BlackjackSettled { .. } => {
                cards.flip(Place::Dealer(1));
            }
            Event::DealerDraws { dealer } => {
                let index = dealer.cards().len() - 1;
                cards.deal(dealer.cards()[index], Place::Dealer(index), true, false);
            }
            _ => {}
        }
    }

    /// Starts a hand's result number on its way; a push sends none.
    fn glide(&mut self, hand: usize, hands: usize, bet: u32, payout: u32, texts: &Texts) {
        let (name, chips) = match payout.cmp(&bet) {
            std::cmp::Ordering::Greater => ("gain", payout - bet),
            std::cmp::Ordering::Less => ("loss", bet - payout),
            std::cmp::Ordering::Equal => return,
        };
        self.glides.push(Glide {
            text: texts.with(name, &[("chips", chips.into())]),
            win: payout > bet,
            hand,
            hands,
            payout,
            progress: 0.0,
        });
    }

    /// Changes the table the way one event says.
    fn show(&mut self, event: Event, rules: &Blackjack, texts: &Texts) {
        let shown = &mut self.shown;
        match event {
            Event::Reshuffled => self.say(texts.get("reshuffled")),
            Event::BetPlaced {
                bet,
                chips_left,
                last_chance,
            } => {
                shown.chips = chips_left;
                // The bet is already there, the cards follow with `Dealt`.
                shown.hands = vec![ShownHand {
                    hand: Hand::new(),
                    bet,
                    result: None,
                }];
                let name = if last_chance {
                    "last-chance"
                } else {
                    "bet-placed"
                };
                let values = [("bet", bet.into()), ("left", chips_left.into())];
                self.say(texts.with(name, &values));
            }
            Event::Dealt { player, .. } => {
                shown.set_cards(vec![player]);
                // The dealer draws only later, so these are exactly the two dealt cards.
                shown.dealer = rules.dealer().clone();
                shown.hole_hidden = true;
            }
            Event::InsuranceNotAffordable => self.say(texts.get("insurance-not-affordable")),
            Event::InsuranceTaken { cost, chips_left } => {
                shown.chips = chips_left;
                let values = [("cost", cost.into()), ("left", chips_left.into())];
                self.say(texts.with("insurance-taken", &values));
            }
            Event::InsuranceWon { amount } => {
                self.say(texts.with("insurance-won", &[("chips", amount.into())]));
            }
            Event::InsuranceLost { cost } => {
                self.say(texts.with("insurance-lost", &[("cost", cost.into())]));
            }
            Event::BlackjackSettled {
                outcome,
                bet,
                payout,
                dealer,
            } => {
                shown.reveal(dealer);
                self.glide(0, 1, bet, payout, texts);
                self.shown.messages.push(match outcome {
                    Outcome::Push => texts.get("blackjack-push"),
                    Outcome::Blackjack => {
                        texts.with("blackjack-win", &[("chips", (payout - bet).into())])
                    }
                    _ => texts.with("blackjack-lose", &[("chips", bet.into())]),
                });
            }
            Event::Hit { hands, .. } => shown.set_cards(hands),
            Event::Bust { .. } => self.say(texts.get("bust")),
            Event::TwentyOne { .. } => self.say(texts.get("twenty-one")),
            // Nothing new on the table; what follows shows enough.
            Event::Stood { .. } | Event::Surrendered { .. } => {}
            Event::Doubled { hand, bet, hands } => {
                // The second half of the doubled bet was just taken from the chips.
                shown.chips -= bet / 2;
                shown.hands[hand].bet = bet;
                shown.set_cards(hands);
                self.say(texts.with("doubled", &[("bet", bet.into())]));
            }
            Event::Split {
                hand,
                chips_left,
                hands,
                aces,
            } => {
                shown.chips = chips_left;
                // The new hand lies right next to the old one and has the same bet.
                let new_hand = ShownHand {
                    hand: Hand::new(),
                    bet: shown.hands[hand].bet,
                    result: None,
                };
                shown.hands.insert(hand + 1, new_hand);
                shown.set_cards(hands);
                self.say(texts.with("split", &[("left", chips_left.into())]));
                if aces {
                    self.shown.messages.push(texts.get("split-aces"));
                }
            }
            Event::NextHand { hand, .. } => {
                shown.active = Some(hand);
                self.say(texts.with("next-hand", &[("hand", (hand + 1).into())]));
            }
            Event::DealerReveals { dealer } => {
                shown.reveal(dealer);
                shown.messages.clear();
            }
            Event::DealerDraws { dealer } => shown.dealer = dealer,
            Event::DealerBust => self.say(texts.get("dealer-bust")),
            Event::HandSettled {
                hand,
                of,
                outcome,
                bet,
                payout,
            } => {
                let result = result_text(outcome, bet, payout, texts);
                self.glide(hand, of, bet, payout, texts);
                let shown = &mut self.shown;
                // One hand: the result stands in the middle. Several: each has its own.
                if of == 1 {
                    shown.messages.push(result);
                } else {
                    shown.active = None;
                    shown.hands[hand].result = Some(result);
                }
            }
            Event::RoundEnded { chips } => shown.chips = chips,
            Event::TableUnlocked { table } => {
                let text = texts.with("table-unlocked", &[("table", table.into())]);
                shown.messages.push(text);
                // The hint comes once, after the last table that opened.
                if !matches!(self.waiting.front(), Some(Event::TableUnlocked { .. })) {
                    shown.messages.push(texts.get("press-t"));
                }
            }
            Event::MovedToTable { table } => {
                shown.table = table;
                let text = texts.with("moved-to-table", &[("table", table.into())]);
                shown.messages.push(text);
            }
        }
    }
}

impl Shown {
    /// Gives every hand its new cards; the bets stay.
    fn set_cards(&mut self, hands: Vec<Hand>) {
        for (shown, hand) in self.hands.iter_mut().zip(hands) {
            shown.hand = hand;
        }
    }

    /// The dealer turns over the second card; the player's turn is over.
    fn reveal(&mut self, dealer: Hand) {
        self.dealer = dealer;
        self.hole_hidden = false;
        self.active = None;
    }
}

/// Deals the newest card of hand `hand` (after a hit or a double).
fn deal_last(cards: &mut TableCards, hand: usize, hands: &[Hand], sideways: bool) {
    let held = hands[hand].cards();
    let index = held.len() - 1;
    cards.deal(held[index], Place::Player { hand, index }, true, sideways);
}

/// The pause after an event, in seconds.
fn pause_after(event: &Event) -> f32 {
    match event {
        // A card has landed; its movement was most of the wait.
        Event::Dealt { .. } | Event::DealerReveals { .. } | Event::DealerDraws { .. } => CARD_PAUSE,
        // Something to read.
        Event::InsuranceNotAffordable
        | Event::InsuranceTaken { .. }
        | Event::InsuranceWon { .. }
        | Event::InsuranceLost { .. }
        | Event::Bust { .. }
        | Event::TwentyOne { .. }
        | Event::Doubled { .. }
        | Event::Split { .. }
        | Event::DealerBust => PAUSE,
        // The rest belongs together with the event that follows.
        _ => 0.0,
    }
}

/// How one hand ended; `payout` is what the player gets back.
fn result_text(outcome: Outcome, bet: u32, payout: u32, texts: &Texts) -> String {
    match outcome {
        Outcome::Win | Outcome::Blackjack => texts.with("win", &[("chips", (payout - bet).into())]),
        Outcome::Push => texts.get("push"),
        Outcome::Surrender => texts.with("surrendered", &[("chips", payout.into())]),
        Outcome::Loss => texts.with("lose", &[("chips", bet.into())]),
    }
}
