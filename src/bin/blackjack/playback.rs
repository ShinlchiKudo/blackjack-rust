//! Playback: shows what happened, one event after the other.
//!
//! The rules work out a whole step at once: right after "Stand" the dealer has already drawn
//! and the chips are already paid. The player should see that card by card. So playback keeps
//! its own picture of the table (`Shown`) and lets it catch up with the rules event by event.

use std::collections::VecDeque;

use blackjack::hand::Hand;
use blackjack::payout::Outcome;
use blackjack::rules::{Blackjack, Event, Phase};
use loadoutlab_engine::Texts;

/// The pause after something the player should see before it goes on, in seconds.
const PAUSE: f32 = 0.7;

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

/// Plays the events of the rules at a speed the player can follow.
pub struct Playback {
    /// What is on the table right now.
    pub shown: Shown,
    /// The events the player hasn't seen yet.
    waiting: VecDeque<Event>,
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
            },
            waiting: VecDeque::new(),
            pause: 0.0,
        };
        playback.catch_up(rules);
        playback
    }

    /// True while there is still something to show. The rules are further than the table then.
    pub fn is_running(&self) -> bool {
        !self.waiting.is_empty()
    }

    /// Takes the events of a new action. The messages of the last one disappear.
    pub fn play(&mut self, events: Vec<Event>) {
        self.shown.messages.clear();
        self.waiting.extend(events);
        self.pause = 0.0;
    }

    /// Lets time pass: shows the next events when their moment has come.
    pub fn update(&mut self, seconds: f32, rules: &Blackjack, texts: &Texts) {
        self.pause = (self.pause - seconds).max(0.0);
        while self.pause == 0.0
            && let Some(event) = self.waiting.pop_front()
        {
            self.pause = pause_after(&event);
            self.show(event, rules, texts);
        }
        if self.waiting.is_empty() {
            self.catch_up(rules);
        }
    }

    /// Shows everything that is left at once.
    pub fn finish(&mut self, rules: &Blackjack, texts: &Texts) {
        while let Some(event) = self.waiting.pop_front() {
            self.show(event, rules, texts);
        }
        self.pause = 0.0;
        self.catch_up(rules);
    }

    /// Shows one message in place of the ones before.
    pub fn say(&mut self, message: String) {
        self.shown.messages = vec![message];
    }

    /// Everything is shown: takes over exactly what the rules say now. That also clears the
    /// table for the next round, which has no event of its own.
    fn catch_up(&mut self, rules: &Blackjack) {
        let shown = &mut self.shown;
        shown.table = rules.table();
        shown.chips = rules.chips();
        shown.dealer = rules.dealer().clone();
        shown.hole_hidden = rules.dealer_hole_hidden();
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
                shown.messages.push(match outcome {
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

/// The pause after an event, in seconds.
fn pause_after(event: &Event) -> f32 {
    match event {
        // Something to look at or to read.
        Event::Dealt { .. }
        | Event::InsuranceNotAffordable
        | Event::InsuranceTaken { .. }
        | Event::InsuranceWon { .. }
        | Event::InsuranceLost { .. }
        | Event::Bust { .. }
        | Event::TwentyOne { .. }
        | Event::Doubled { .. }
        | Event::Split { .. }
        | Event::DealerReveals { .. }
        | Event::DealerDraws { .. }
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
