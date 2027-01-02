//! Playback: shows what happened, one event after the other.
//!
//! The rules work out a whole step at once: right after "Stand" the dealer has already drawn
//! and the chips are already paid. The player should see that card by card. So playback keeps
//! its own picture of the table (`Shown`) and lets it catch up with the rules event by event.
//!
//! Every event comes in two steps: first its cards move (`TableCards`), and once they lie
//! still the texts change. So a total or "21! Stand" appears when the card has landed. Only a new
//! bet counts from the first step on, because its chip comes before the card.

use std::collections::VecDeque;
use std::mem;

use blackjack::hand::Hand;
use blackjack::payout::{Outcome, insurance_payout};
use blackjack::rules::{Blackjack, Event, Phase};
use blackjack::stats::Stats;
use blackjack::table;
use loadoutlab_engine::Pose;
use loadoutlab_engine::glam::Vec3;

use crate::chip_tray::Rows;
use crate::chips::FLIGHT;
use crate::chips::settling::{self, ALL_IN_TRAY, Bet, REST, SettledChip};
use crate::chips::special::SpecialChip;
use crate::chips::stakes::{self, ADD, Stakes};
use crate::shuffling::Shuffling;
use crate::table_cards::{Place, TableCards};
use crate::texts::Texts;

/// The pause after a message the player should read before it goes on, in seconds.
const PAUSE: f32 = 0.7;

/// The pause after a card has landed; the movement itself is most of the wait.
const CARD_PAUSE: f32 = 0.2;

/// Seconds for a result number to glide away from its hand.
const GLIDE: f32 = 0.8;

/// Seconds until "Push!" has faded away, and when it starts to fade. The next round waits for
/// it: no number flies then, so nothing else tells the player how the round ended. The dealer's
/// Blackjack stands on the sign just as long.
pub const WORD_TIME: f32 = 2.0;
pub const PUSH_FADES: f32 = 1.5;

/// Seconds the chips of a Blackjack lie on the table: long enough to read "BlackJack!".
const BLACKJACK_REST: f32 = 1.0;

/// Seconds until the news about the tables disappears. The next bet clears it earlier.
const NEWS_TIME: f32 = 5.0;

/// Seconds between the hands of a split: each one is settled shortly after the one before.
const NEXT_HAND: f32 = 0.3;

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
    /// How long the sign has said that the dealer has Blackjack, in seconds.
    pub dealer_blackjack: Option<f32>,
    /// The messages at the left edge of the table, one per line.
    pub messages: Vec<String>,
    /// What became of the insurance. It stands where the question for it stood.
    pub insurance: Option<String>,
    /// News about the tables, one per line. It stays when the next round starts, but only for
    /// `NEWS_TIME`.
    pub notices: Vec<String>,
    /// The statistics of this game as the player has seen them: the rules count a round at
    /// once, these only once everything of it is shown.
    pub stats: Stats,
}

/// What slides out of the bet when its hand is settled. All other hands only have a number.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Word {
    /// "Push!": it stays there and fades away.
    Push,
    /// "BlackJack!": it goes to the player together with the chips.
    Blackjack,
}

/// One hand of the player on the table.
pub struct ShownHand {
    /// Its cards.
    pub hand: Hand,
    /// The chips bet on it.
    pub bet: u32,
    /// The word for its result, and how long it has been there, in seconds.
    pub word: Option<(Word, f32)>,
}

/// Which bet a result number belongs to.
#[derive(Clone, Copy)]
pub enum Source {
    /// Hand `hand` of `hands`, counted from 0, to know where that hand lies.
    Hand { hand: usize, hands: usize },
    /// The purple chip.
    Insurance,
}

/// The result of a bet on its way: a win flies up into the total, a loss sinks and fades.
pub struct Glide {
    /// What it says, for example "+$100" or "−$100".
    pub text: String,
    /// True for a win, false for a loss.
    pub win: bool,
    /// The bet it comes from.
    pub from: Source,
    /// What the total gets once the number has arrived: the chips that come back.
    payout: u32,
    /// How far it is: 0 at the start, 1 at the end.
    pub progress: f32,
}

/// Plays the events of the rules at a speed the player can follow.
pub struct Playback {
    /// How fast cards and chips move and how short the pauses are: 1.0 is normal.
    pub speed: f32,
    /// What is on the table right now.
    pub shown: Shown,
    /// The cards as they lie and move.
    pub table_cards: TableCards,
    /// The result numbers on their way.
    pub glides: Vec<Glide>,
    /// The bets on the table, from the landing on the oval until their hand is settled.
    pub stakes: Stakes,
    /// The color of the bets: 0 to 4 for the five chips. In an all-in the gold chip is the bet.
    pub color: usize,
    /// The chips of the settled hands. They stay out of sight until the cards are collected.
    pub settled: Vec<SettledChip>,
    /// The chips in the dealer's tray. They stay as they are when the player leaves the table.
    pub rows: Rows,
    /// The gold chip: it lies ready on the player's side, or it is the bet of an all-in.
    pub gold: SpecialChip,
    /// The purple chip: it lies ready on the player's side, or it is the insurance.
    pub purple: SpecialChip,
    /// The events the player hasn't seen yet.
    waiting: VecDeque<Event>,
    /// The event whose cards are moving; its texts follow once they lie still.
    moving: Option<Event>,
    /// Seconds until the next event.
    pause: f32,
    /// Seconds until the news about the tables disappears.
    news_left: f32,
}

impl Playback {
    /// Starts with the table as the rules have it.
    pub fn new(rules: &Blackjack) -> Playback {
        let mut playback = Playback {
            speed: 1.0,
            shown: Shown {
                table: rules.table(),
                chips: rules.chips(),
                dealer: Hand::new(),
                hole_hidden: false,
                hands: Vec::new(),
                active: None,
                dealer_blackjack: None,
                messages: Vec::new(),
                insurance: None,
                notices: Vec::new(),
                stats: rules.game_stats().clone(),
            },
            table_cards: TableCards::new(),
            glides: Vec::new(),
            stakes: Stakes::new(),
            color: 0,
            settled: Vec::new(),
            rows: Rows::new(),
            gold: SpecialChip::gold(),
            purple: SpecialChip::purple(),
            waiting: VecDeque::new(),
            moving: None,
            pause: 0.0,
            news_left: 0.0,
        };
        playback.catch_up(rules);
        playback
    }

    /// The table as the main menu shows it, with a Blackjack as decoration. The first `update`
    /// at the table puts it back into the shoe.
    pub fn for_menu(rules: &Blackjack) -> Playback {
        let mut playback = Playback::new(rules);
        playback.table_cards.deal_decoration();
        playback.table_cards.finish();
        playback
    }

    /// A new game starts from the main menu, with the same tray.
    pub fn start_over(&mut self, rules: &Blackjack) {
        self.finish_in_menu();
        let rows = self.rows.clone();
        *self = Playback::for_menu(rules);
        self.rows = rows;
    }

    /// The player leaves the table for the main menu, and `rules` is what they come back to.
    /// The dealer takes the bets of an unfinished round, collects the cards and lays out the
    /// decoration. From now on `move_in_menu` counts instead of `update`.
    pub fn leave(&mut self, rules: &Blackjack) {
        let mut old = mem::replace(self, Playback::new(rules));
        self.rows = old.rows;
        self.color = old.color;
        self.settled = old.settled;
        let hands = 0..old.shown.hands.len();
        let bets: Vec<Pose> = hands.flat_map(|hand| old.stakes.take(hand)).collect();
        settling::into_the_tray(&mut self.settled, &self.rows, self.color, &bets, 0.0);
        old.gold.leave(&self.rows);
        old.purple.leave(&self.rows);
        self.gold = old.gold;
        self.purple = old.purple;
        self.table_cards = old.table_cards;
        // The save knows no shoe, so all cards are in it again.
        self.table_cards.back_into_the_shoe(rules.shoe());
        self.table_cards.deal_decoration();
    }

    /// Lets time pass in the main menu: things still move, but nothing is decided or said.
    pub fn move_in_menu(&mut self, seconds: f32) {
        self.move_things(seconds, 1.0);
        // Nobody sees them anymore, and in the menu no next round clears the table.
        self.settled.retain(|chip| chip.mover.is_moving());
    }

    /// Everything that moves in the main menu lies still at once.
    pub fn finish_in_menu(&mut self) {
        self.table_cards.finish();
        settling::finish(&mut self.settled, &mut self.rows);
        self.settled.clear();
        self.gold.finish(&mut self.rows);
        self.purple.finish(&mut self.rows);
    }

    /// Moves the cards, the chips and the numbers at this `speed`.
    fn move_things(&mut self, seconds: f32, speed: f32) {
        self.gold.update(&mut self.rows, seconds, speed);
        self.purple.update(&mut self.rows, seconds, speed);
        let seconds = seconds * speed;
        self.table_cards.update(seconds);
        self.stakes.update(seconds);
        settling::move_on(&mut self.settled, &mut self.rows, seconds);
        for glide in &mut self.glides {
            glide.progress += seconds / GLIDE;
        }
        self.glides.retain(|glide| glide.progress < 1.0);
    }

    /// True while there is still something to show: events, moving cards or chips, or result
    /// numbers. The rules are further than the table then.
    pub fn is_running(&self) -> bool {
        !self.waiting.is_empty()
            || self.moving.is_some()
            || self.table_cards.is_moving()
            || !self.glides.is_empty()
            || self.stakes.is_moving()
            || self.settled.iter().any(|chip| chip.mover.is_moving())
            || self.gold.is_moving()
            || self.purple.is_moving()
    }

    /// True from the end of the last round until the shuffling has been seen for a moment. The next
    /// round starts by itself, so a click that was meant to start it comes too late, and it would
    /// skip all of the shuffling.
    pub fn shuffling_begins(&self) -> bool {
        let mut events = self.waiting.iter().chain(&self.moving);
        let shuffling = self.table_cards.shuffling.as_ref();
        events.any(|event| matches!(event, Event::Reshuffled))
            || shuffling.is_some_and(Shuffling::begins)
    }

    /// The whole bet of this round while at least one of its chips still lies there.
    pub fn bet_on_the_table(&self) -> Option<u32> {
        let lies_there = !self.stakes.is_empty() || self.gold.bet().is_some();
        // The gold chip counts as placed while it still flies; then there are no hands yet.
        (lies_there && !self.shown.hands.is_empty()).then(|| self.shown.stake())
    }

    /// False until every "Push!" has faded away and the sign with the dealer's Blackjack could
    /// be read.
    pub fn words_are_read(&self) -> bool {
        let pushes = self.shown.hands.iter().filter_map(|hand| match hand.word {
            Some((Word::Push, seconds)) => Some(seconds),
            // It leaves with the chips, and the game waits for them anyway.
            Some((Word::Blackjack, _)) | None => None,
        });
        pushes
            .chain(self.shown.dealer_blackjack)
            .all(|seconds| seconds >= WORD_TIME)
    }

    /// Where the bet of a single settled hand is, until it has arrived at the player or the
    /// dealer.
    pub fn leaving_bet(&self) -> Option<Vec3> {
        let mut chips = self.settled.iter().chain(self.gold.settled());
        let bet = chips.find(|chip| chip.paid.is_none() && chip.mover.is_moving())?;
        Some(bet.mover.pose().position)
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
        self.shown.insurance = None;
        self.shown.dealer_blackjack = None;
        self.waiting.extend(events);
        // The chip of a new bet lands first, then come the cards.
        self.pause = match self.waiting.front() {
            Some(Event::BetPlaced { bet, all_in, .. }) => {
                if *all_in {
                    self.gold.place(*bet);
                }
                FLIGHT
            }
            Some(Event::InsuranceTaken { cost, .. }) => {
                self.purple.place(*cost);
                FLIGHT
            }
            Some(Event::Doubled { hand, .. }) => {
                self.stakes.double(*hand);
                ADD
            }
            // The chip of a split flies while the two hands move apart (see `move_cards`).
            _ => 0.0,
        };
    }

    /// Lets time pass: moves the cards and the numbers, and shows the next events when their
    /// moment has come.
    pub fn update(&mut self, seconds: f32, rules: &Blackjack, texts: &Texts) {
        // Reading takes just as long when everything moves faster, so the speed doesn't count
        // here.
        for hand in &mut self.shown.hands {
            hand.word = hand.word.map(|(word, shown)| (word, shown + seconds));
        }
        let sign = &mut self.shown.dealer_blackjack;
        *sign = sign.map(|shown| shown + seconds);
        self.news_left = (self.news_left - seconds).max(0.0);
        if self.news_left == 0.0 {
            self.shown.notices.clear();
        }
        self.move_things(seconds, self.speed);
        self.pause = (self.pause - seconds * self.speed).max(0.0);
        while self.pause == 0.0 && !self.table_cards.is_moving() && !self.tray_is_covered() {
            // The cards of the event have landed: now its texts.
            if let Some(event) = self.moving.take() {
                self.pause = pause_after(&event, self.waiting.front());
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

    /// True while the chips of a settled hand can't come yet, because the hand of the dealer is still
    /// over the tray. It has just turned over the hole card.
    fn tray_is_covered(&self) -> bool {
        let next = self.moving.as_ref().or(self.waiting.front());
        let settles = matches!(
            next,
            Some(Event::HandSettled { .. } | Event::BlackjackSettled { .. })
        );
        settles && self.table_cards.dealer.cover_the_tray()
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
        self.stakes.finish();
        settling::finish(&mut self.settled, &mut self.rows);
        self.pause = 0.0;
        self.catch_up(rules);
        // If that collected the cards, they are on the pile at once, too.
        self.table_cards.finish();
        self.gold.finish(&mut self.rows);
        self.purple.finish(&mut self.rows);
    }

    /// Shows one message in place of the ones before.
    pub fn say(&mut self, message: String) {
        self.shown.messages = vec![message];
    }

    /// The settled chips are gone, and the two special ones lie ready again.
    fn clear_chips(&mut self) {
        self.settled.clear();
        self.gold.refill();
        self.purple.refill();
    }

    /// Everything is shown: takes over exactly what the rules say now. That also clears the
    /// table for the next round, which has no event of its own.
    fn catch_up(&mut self, rules: &Blackjack) {
        // After NextRound or NewGame the rules hold no cards anymore: they go to the pile.
        if rules.hands().is_empty()
            && rules.dealer().cards().is_empty()
            && self.table_cards.lie_on_table()
        {
            // No card is used yet: this is a new game, or the decoration of the main menu.
            if rules.shoe().discarded() == 0 {
                self.table_cards.back_into_the_shoe(rules.shoe());
            } else {
                self.table_cards.collect();
            }
            self.clear_chips();
        }
        self.table_cards.count(rules.shoe());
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
        // The rules know nothing about the words, so each hand keeps its own.
        let words: Vec<_> = shown.hands.drain(..).map(|hand| hand.word).collect();
        for (index, player) in rules.hands().iter().enumerate() {
            shown.hands.push(ShownHand {
                hand: player.hand.clone(),
                bet: player.bet,
                word: words.get(index).copied().flatten(),
            });
        }
    }

    /// Starts the cards of one event moving; its texts follow once they lie still. A new bet
    /// is already taken from the player's chips here.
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
            Event::Doubled { hand, bet, hands } => {
                deal_last(cards, *hand, hands, true);
                // The second half of the doubled bet has just landed.
                self.shown.chips -= bet / 2;
                self.shown.hands[*hand].bet = *bet;
            }
            Event::Split {
                hand,
                chips_left,
                hands,
                ..
            } => {
                cards.split(*hand, hands.len());
                self.stakes.split(*hand, hands.len());
                self.shown.chips = *chips_left;
                self.shown.split(*hand);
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
            // The rules have shuffled already. Here the cards of the round go to the used ones first.
            Event::Reshuffled => {
                cards.collect();
                self.shown.dealer = Hand::new();
                self.shown.hands.clear();
                self.clear_chips();
            }
            _ => {}
        }
    }

    /// Settles a hand: its chips, its result number and its word start on their way. A push has
    /// no number.
    fn glide(
        &mut self,
        (hand, hands): (usize, usize),
        outcome: Outcome,
        bet: u32,
        payout: u32,
        texts: &Texts,
    ) {
        let (word, rest) = match outcome {
            Outcome::Push => (Some(Word::Push), REST),
            // Reading takes just as long when the chips move faster.
            Outcome::Blackjack => (Some(Word::Blackjack), BLACKJACK_REST * self.speed),
            Outcome::Win | Outcome::Loss | Outcome::Surrender => (None, REST),
        };
        self.shown.hands[hand].word = word.map(|word| (word, 0.0));
        // The rules name the new total only after the last hand, and that comes later.
        self.shown.chips += payout;
        if self.gold.bet().is_some() {
            // An all-in is always a single hand: nothing is left for a split.
            self.gold.settle(&mut self.rows, payout, rest);
        } else {
            let bet = Bet {
                color: self.color,
                place: stakes::place(hands, hand),
                stakes: &self.stakes.take(hand),
                amount: bet,
            };
            settling::settle(&mut self.settled, &mut self.rows, &bet, payout, rest);
        }
        if payout != bet {
            self.send_number(Source::Hand { hand, hands }, bet, payout, texts);
        }
    }

    /// Settles the insurance: `payout` comes back for it, nothing when it is lost.
    fn settle_insurance(&mut self, payout: u32, texts: &Texts) {
        if let Some(cost) = self.purple.bet() {
            self.purple.settle(&mut self.rows, payout, REST);
            self.shown.chips += payout;
            self.send_number(Source::Insurance, cost, payout, texts);
        }
    }

    /// Sends off the number of a bet that was won or lost.
    fn send_number(&mut self, from: Source, bet: u32, payout: u32, texts: &Texts) {
        let win = payout > bet;
        let name = if win { "gain" } else { "loss" };
        self.glides.push(Glide {
            text: texts.with(name, &[("chips", payout.abs_diff(bet).into())]),
            win,
            from,
            payout,
            progress: 0.0,
        });
    }

    /// Changes the table the way one event says.
    fn show(&mut self, event: Event, rules: &Blackjack, texts: &Texts) {
        let shown = &mut self.shown;
        match event {
            Event::Reshuffled => {
                self.table_cards.shuffle(rules.shoe());
                self.say(texts.get("reshuffled"));
            }
            Event::BetPlaced {
                bet,
                chips_left,
                all_in,
            } => {
                shown.chips = chips_left;
                // The bet is already there, the cards follow with `Dealt`.
                shown.hands = vec![ShownHand {
                    hand: Hand::new(),
                    bet,
                    word: None,
                }];
                // In an all-in the gold chip lies on the oval instead.
                if !all_in {
                    let bets = table::bets(shown.table);
                    self.color = bets.iter().position(|&b| b == bet).unwrap_or(0);
                    self.stakes.place();
                }
            }
            Event::Dealt { player, .. } => {
                shown.set_cards(vec![player]);
                // The dealer draws only later, so these are exactly the two dealt cards.
                shown.dealer = rules.dealer().clone();
                shown.hole_hidden = true;
            }
            Event::InsuranceNotAffordable => {
                shown.insurance = Some(texts.get("insurance-not-affordable"));
            }
            Event::InsuranceTaken { cost, chips_left } => {
                shown.chips = chips_left;
                let values = [("cost", cost.into()), ("left", chips_left.into())];
                shown.insurance = Some(texts.with("insurance-taken", &values));
            }
            // First the dealer turns over the card, so the player sees why: the insurance is
            // paid with `BlackjackSettled`, which always follows.
            Event::InsuranceWon { .. } => {}
            Event::InsuranceLost { .. } => {
                self.settle_insurance(0, texts);
                self.shown.insurance = Some(texts.get("insurance-lost"));
            }
            Event::BlackjackSettled {
                outcome,
                bet,
                payout,
                dealer,
            } => {
                shown.reveal(dealer);
                // When the player doesn't win with a Blackjack, the dealer has one.
                shown.dealer_blackjack = (outcome != Outcome::Blackjack).then_some(0.0);
                self.glide((0, 1), outcome, bet, payout, texts);
                // A lost insurance is long gone, so this one is won.
                if let Some(cost) = self.purple.bet() {
                    self.settle_insurance(insurance_payout(cost), texts);
                    self.shown.insurance = Some(texts.get("insurance-won"));
                }
            }
            // Cards and chips show what happened.
            Event::Hit { hands, .. }
            | Event::Doubled { hands, .. }
            | Event::Split { hands, .. } => shown.set_cards(hands),
            Event::TwentyOne { .. } => self.say(texts.get("twenty-one")),
            // Nothing new on the table; what follows shows enough. A total over 21 is red.
            Event::Stood { .. }
            | Event::Surrendered { .. }
            | Event::Bust { .. }
            | Event::DealerBust => {}
            Event::NextHand { hand, .. } => {
                shown.active = Some(hand);
                // "21! Stand" belonged to the hand before.
                shown.messages.clear();
            }
            Event::DealerReveals { dealer } => {
                shown.reveal(dealer);
                shown.messages.clear();
            }
            Event::DealerDraws { dealer } => shown.dealer = dealer,
            Event::HandSettled {
                hand,
                of,
                outcome,
                bet,
                payout,
            } => {
                shown.active = None;
                self.glide((hand, of), outcome, bet, payout, texts);
            }
            Event::RoundEnded { chips } => shown.chips = chips,
            Event::TableUnlocked { table } => {
                let text = texts.with("table-unlocked", &[("table", table.into())]);
                shown.notices.push(text);
                self.news_left = NEWS_TIME;
                // The hint comes once, after the last table that opened.
                if !matches!(self.waiting.front(), Some(Event::TableUnlocked { .. })) {
                    shown.notices.push(texts.get("press-t"));
                }
            }
            Event::MovedToTable { table } => {
                shown.table = table;
                let text = texts.with("moved-to-table", &[("table", table.into())]);
                shown.notices.push(text);
                self.news_left = NEWS_TIME;
            }
        }
    }
}

impl Shown {
    /// Everything the player has bet this round.
    pub fn stake(&self) -> u32 {
        self.hands.iter().map(|hand| hand.bet).sum()
    }

    /// Hand `hand` is taken apart: its second card starts a new hand right next to it, with
    /// the same bet.
    fn split(&mut self, hand: usize) {
        let old = &mut self.hands[hand];
        let mut new_hand = ShownHand {
            hand: Hand::new(),
            bet: old.bet,
            word: None,
        };
        new_hand.hand.add(old.hand.split_off());
        self.hands.insert(hand + 1, new_hand);
    }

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

/// The pause after an event, in seconds; `next` is the one that follows.
fn pause_after(event: &Event, next: Option<&Event>) -> f32 {
    match event {
        // One hand after the other.
        Event::HandSettled { bet, payout, .. } => match next {
            // The chip for the next hand comes out of the row this bet goes into.
            Some(Event::HandSettled {
                bet: next_bet,
                payout: next_payout,
                ..
            }) if payout < bet && next_payout > next_bet => ALL_IN_TRAY,
            Some(Event::HandSettled { .. }) => NEXT_HAND,
            _ => 0.0,
        },
        // A card has landed; its movement was most of the wait.
        Event::Dealt { .. }
        | Event::Doubled { .. }
        | Event::Split { .. }
        | Event::DealerReveals { .. }
        | Event::DealerDraws { .. } => CARD_PAUSE,
        // Something to read: a message, or a total that has turned red.
        Event::InsuranceNotAffordable
        | Event::InsuranceTaken { .. }
        | Event::InsuranceLost { .. }
        | Event::Bust { .. }
        | Event::TwentyOne { .. }
        | Event::DealerBust => PAUSE,
        // The rest belongs together with the event that follows.
        _ => 0.0,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use blackjack::card::{Card, Rank, Suit};
    use blackjack::rules::Action;
    use std::f32::consts::TAU;

    use crate::dealer;
    use crate::keys::Keys;
    use crate::settings::Language;

    fn english() -> Texts {
        Texts::load(Language::English, &Keys::default())
    }

    /// A table with a bet of 100, as the player sees it before the first card.
    fn table_with_a_bet() -> (Blackjack, Texts, Playback) {
        let texts = english();
        let rules = Blackjack::new("Flo", Stats::default());
        let mut playback = Playback::new(&rules);
        let bet = Event::BetPlaced {
            bet: 100,
            chips_left: 900,
            all_in: false,
        };
        playback.show(bet, &rules, &texts);
        (rules, texts, playback)
    }

    #[test]
    fn leaving_a_round_clears_the_table_and_lays_out_the_decoration() {
        let (rules, _, mut playback) = table_with_a_bet();
        assert_eq!(playback.bet_on_the_table(), Some(100));
        playback.leave(&rules);
        assert!(playback.stakes.is_empty() && playback.shown.stake() == 0);
        assert_eq!(playback.bet_on_the_table(), None);
        assert_eq!(playback.settled.len(), 1);
        for _ in 0..200 {
            playback.move_in_menu(0.02);
        }
        assert!(playback.settled.is_empty());
        assert!(playback.table_cards.lie_on_table() && !playback.table_cards.is_moving());
    }

    #[test]
    fn a_click_ends_everything_that_moves_in_the_menu() {
        let (rules, _, mut playback) = table_with_a_bet();
        playback.leave(&rules);
        playback.finish_in_menu();
        assert!(playback.settled.is_empty() && !playback.gold.is_moving());
        assert!(playback.table_cards.lie_on_table() && !playback.table_cards.is_moving());
    }

    #[test]
    fn the_decoration_is_collected_before_the_first_bet() {
        let texts = english();
        let rules = Blackjack::new("Flo", Stats::default());
        let mut playback = Playback::for_menu(&rules);
        assert!(playback.table_cards.lie_on_table() && !playback.table_cards.is_moving());
        playback.update(0.01, &rules, &texts);
        assert!(playback.is_running());
        for _ in 0..100 {
            playback.update(0.02, &rules, &texts);
        }
        assert!(!playback.is_running() && !playback.table_cards.lie_on_table());
        // It came out of the shoe and is in it again, so the holder stays empty.
        let stock = playback.table_cards.stock;
        assert_eq!((stock.left, stock.used), (312, 0));
    }

    #[test]
    fn the_shoe_and_the_holder_show_what_the_rules_count() {
        let texts = english();
        let mut rules = Blackjack::new("Flo", Stats::default());
        let mut playback = Playback::new(&rules);
        let mut shuffled = false;
        // The smallest bets, no matter how they end, until the cut card has been reached once.
        for turn in 0..2000 {
            let action = match rules.phase() {
                Phase::Betting if rules.is_last_chance() => Action::AllIn,
                Phase::Betting => Action::Bet(1),
                Phase::Insurance { .. } => Action::Insurance(false),
                Phase::PlayerTurn { .. } => Action::Stand,
                Phase::RoundOver => Action::NextRound,
                Phase::MoveDownOffer { .. } => Action::MoveDown(true),
                Phase::GameOver => Action::NewGame,
            };
            let used = playback.table_cards.stock.used;
            let events = rules.apply(action).expect("a step that is allowed");
            let shuffles = events.contains(&Event::Reshuffled);
            playback.play(events);
            if shuffles {
                // First the cards of the round go to the used ones, only then all are in the shoe.
                playback.update(0.02, &rules, &texts);
                assert!(playback.table_cards.is_moving() && !playback.table_cards.lie_on_table());
                assert_eq!(playback.table_cards.stock.used, used);
                // The totals of the round are gone, and the message comes with the shuffling.
                assert!(playback.shown.hands.is_empty() && playback.shown.messages.is_empty());
                playback.update(0.5, &rules, &texts);
                assert!(playback.table_cards.shuffling.is_some());
                assert!(playback.shuffling_begins());
                playback.update(1.0, &rules, &texts);
                assert!(!playback.shuffling_begins());
                assert_eq!(playback.shown.messages, [texts.get("reshuffled")]);
            }
            // Every other time the player watches it, otherwise a click shows the end at once.
            while turn % 2 == 0 && playback.is_running() {
                playback.update(0.02, &rules, &texts);
            }
            playback.finish(&rules, &texts);
            let (stock, shoe) = (playback.table_cards.stock, rules.shoe());
            assert_eq!(
                (stock.left, stock.cut, stock.used),
                (shoe.cards_left(), shoe.cut(), shoe.discarded())
            );
            shuffled |= shuffles;
            if shuffled {
                break;
            }
        }
        assert!(shuffled);
    }

    #[test]
    fn the_total_counts_the_hole_card_only_when_it_is_turned_over() {
        let texts = english();
        let mut rules = Blackjack::new("Flo", Stats::default());
        let mut playback = Playback::new(&rules);
        // How many finished rounds left the card face down, and how many didn't.
        let mut rounds = [0, 0];
        for turn in 0..2000 {
            let action = match rules.phase() {
                Phase::Betting if rules.is_last_chance() => Action::AllIn,
                Phase::Betting => Action::Bet(1),
                Phase::Insurance { .. } => Action::Insurance(false),
                Phase::PlayerTurn { .. } if rules.can_surrender() && turn % 3 == 0 => {
                    Action::Surrender
                }
                Phase::PlayerTurn { .. } if turn % 2 == 0 => Action::Hit,
                Phase::PlayerTurn { .. } => Action::Stand,
                Phase::RoundOver => Action::NextRound,
                Phase::MoveDownOffer { .. } => Action::MoveDown(true),
                Phase::GameOver => Action::NewGame,
            };
            playback.play(rules.apply(action).expect("a step that is allowed"));
            playback.finish(&rules, &texts);
            if playback.shown.dealer.cards().is_empty() {
                continue;
            }
            let hidden = playback.table_cards.shows_its_back(Place::Dealer(1));
            assert_eq!(playback.shown.hole_hidden, hidden, "after {action:?}");
            if matches!(rules.phase(), Phase::RoundOver | Phase::GameOver) {
                rounds[usize::from(hidden)] += 1;
            }
        }
        assert!(rounds.iter().all(|&count| count > 50), "{rounds:?}");
    }

    #[test]
    fn only_a_push_has_a_text() {
        for (outcome, payout, push) in [
            (Outcome::Win, 200, false),
            (Outcome::Loss, 0, false),
            (Outcome::Surrender, 50, false),
            (Outcome::Push, 100, true),
        ] {
            let (rules, texts, mut playback) = table_with_a_bet();
            let settled = Event::HandSettled {
                hand: 0,
                of: 1,
                outcome,
                bet: 100,
                payout,
            };
            playback.show(settled, &rules, &texts);
            let word = playback.shown.hands[0].word;
            assert_eq!(word, push.then_some((Word::Push, 0.0)));
            assert_eq!(playback.bet_on_the_table(), None);
            // Without a text there is a number on its way, and never both.
            assert_eq!(playback.glides.is_empty(), push);
            assert!(playback.shown.messages.is_empty());
        }
    }

    #[test]
    fn the_round_waits_until_its_chips_have_arrived() {
        let (mut rules, texts, mut playback) = table_with_a_bet();
        // The cards lie there until the next round, and "Push!" belongs to its hand.
        rules.apply(Action::Bet(1)).expect("a bet");
        // A push has no number, so only its chip is on the way.
        let settled = Event::HandSettled {
            hand: 0,
            of: 1,
            outcome: Outcome::Push,
            bet: 100,
            payout: 100,
        };
        playback.show(settled, &rules, &texts);
        assert!(playback.is_running());
        playback.update(1.0, &rules, &texts);
        assert!(!playback.is_running());
        // The chip is back, but "Push!" stays a little longer.
        assert!(!playback.words_are_read());
        playback.update(WORD_TIME - 1.0, &rules, &texts);
        assert!(playback.words_are_read());
    }

    #[test]
    fn the_hand_of_the_dealer_is_gone_before_the_chips_come() {
        // The five colors and the gold chip of an all-in, each with and without a Blackjack.
        for (color, with_blackjack) in (0..6).flat_map(|color| [(color, false), (color, true)]) {
            let (mut rules, texts, mut playback) = table_with_a_bet();
            playback.stakes.finish();
            playback.color = color;
            if color == 5 {
                playback.stakes.take(0);
                playback.gold.place(100);
            }
            // The dealer has two cards, and the second one is face down.
            rules.apply(Action::Bet(1)).expect("a bet");
            let dealer = hands(&["82"]).remove(0);
            for (index, &card) in dealer.cards().iter().enumerate() {
                let place = Place::Dealer(index);
                playback.table_cards.deal(card, place, index == 0, false);
            }
            playback.table_cards.finish();
            let (bet, payout) = (100, 200);
            playback.play(if with_blackjack {
                let outcome = Outcome::Blackjack;
                vec![Event::BlackjackSettled {
                    outcome,
                    bet,
                    payout,
                    dealer,
                }]
            } else {
                let (hand, of, outcome) = (0, 1, Outcome::Win);
                let settled = Event::HandSettled {
                    hand,
                    of,
                    outcome,
                    bet,
                    payout,
                };
                vec![Event::DealerReveals { dealer }, settled]
            });
            let (mut time, mut paid) = (0.0, None);
            while playback.is_running() {
                playback.update(0.01, &rules, &texts);
                time += 0.01;
                let settled = playback.settled.iter().chain(playback.gold.settled());
                let wrists = playback.table_cards.dealer.wrists();
                for chip in settled.filter(|chip| chip.paid.is_some()) {
                    paid = paid.or(Some(time));
                    let Some(pose) = chip.pose() else { continue };
                    for angle in (0..12).map(|number| number as f32 / 12.0 * TAU) {
                        let edge = Vec3::new(angle.cos(), 0.0, angle.sin()) * 0.02;
                        let point = pose.position + pose.rotation * edge;
                        let far = dealer::from_hands(wrists, point);
                        assert!(far > 0.0, "{color}, {with_blackjack}: {point} at {time}");
                    }
                }
            }
            // It only waits until the hand is gone.
            assert!(paid.is_some_and(|paid| paid < 0.9), "{paid:?}");
        }
    }

    /// A table with as many hands as there are payouts, and with their results still to come: every
    /// hand has a bet of 100, and this comes back for it.
    fn split_table(payouts: &[u32]) -> (Blackjack, Texts, Playback) {
        let (rules, texts, mut playback) = table_with_a_bet();
        playback.shown.set_cards(hands(&["88"]));
        for hand in 1..payouts.len() {
            playback.shown.split(hand - 1);
            playback.shown.hands[hand - 1].hand = hands(&["88"])[0].clone();
            playback.shown.hands[hand].hand = hands(&["88"])[0].clone();
            playback.stakes.split(hand - 1, hand + 1);
        }
        playback.stakes.finish();
        let settled = |(hand, &payout): (usize, &u32)| Event::HandSettled {
            hand,
            of: payouts.len(),
            outcome: match payout {
                0 => Outcome::Loss,
                100 => Outcome::Push,
                _ => Outcome::Win,
            },
            bet: 100,
            payout,
        };
        playback.play(payouts.iter().enumerate().map(settled).collect());
        (rules, texts, playback)
    }

    #[test]
    fn hands_are_settled_one_after_the_other() {
        let (rules, texts, mut playback) = split_table(&[0, 100, 200]);
        let words = |playback: &Playback| {
            let words = playback.shown.hands.iter().map(|hand| hand.word.is_some());
            words.collect::<Vec<bool>>()
        };
        playback.update(0.0, &rules, &texts);
        assert_eq!((playback.settled.len(), words(&playback)[1]), (1, false));
        // The bets of the others still lie there, and the sign counts them.
        assert!(playback.bet_on_the_table().is_some());
        playback.update(NEXT_HAND, &rules, &texts);
        assert_eq!((playback.settled.len(), words(&playback)[1]), (2, true));
        playback.update(NEXT_HAND, &rules, &texts);
        // The win of the last hand comes with a chip from the dealer.
        assert_eq!(playback.settled.len(), 4);
        assert_eq!(playback.bet_on_the_table(), None);
        // What has arrived counts at once: here nothing yet, except the bet of the push.
        assert_eq!(playback.shown_chips(), 1000);
    }

    #[test]
    fn a_win_after_a_loss_waits_until_the_row_is_complete() {
        let (rules, texts, mut playback) = split_table(&[0, 200]);
        let full = Rows::new().count(playback.color);
        let mut counts = Vec::new();
        while playback.is_running() && counts.len() < 500 {
            playback.update(0.01, &rules, &texts);
            counts.push(playback.rows.count(playback.color));
            if playback.settled.is_empty() {
                break;
            }
        }
        counts.dedup();
        assert_eq!(counts, [full, full + 1, full]);
    }

    #[test]
    fn a_click_leaves_the_same_tray_as_watching() {
        let cases: [&[u32]; 5] = [&[0], &[200], &[0, 200], &[200, 0], &[200, 0, 0, 200]];
        for payouts in cases {
            let (rules, texts, mut watched) = split_table(payouts);
            let (.., mut skipped) = split_table(payouts);
            let (.., mut late) = split_table(payouts);
            (0..400).for_each(|_| watched.update(0.01, &rules, &texts));
            skipped.finish(&rules, &texts);
            late.update(0.5, &rules, &texts);
            late.finish(&rules, &texts);
            assert!(!watched.is_running() && !skipped.is_running() && !late.is_running());
            assert_eq!(watched.rows, skipped.rows);
            assert_eq!(watched.rows, late.rows);
        }
    }

    #[test]
    fn the_tray_knows_the_color_of_every_bet() {
        for number in 1..=5 {
            let texts = english();
            let mut rules = Blackjack::new("Flo", Stats::default());
            let mut playback = Playback::new(&rules);
            playback.play(rules.apply(Action::Bet(number)).unwrap());
            while playback.is_running() {
                playback.update(0.02, &rules, &texts);
            }
            assert_eq!(playback.color, number - 1);
        }
    }

    #[test]
    fn the_tray_stays_when_the_player_leaves_and_starts_a_new_game() {
        let (rules, _, mut playback) = table_with_a_bet();
        let color = playback.color;
        let before = playback.rows.count(color);
        playback.leave(&rules);
        // Right away: the bet is still on its way, but it must not get lost.
        playback.start_over(&rules);
        assert_eq!(playback.rows.count(color), before + 1);
        assert!(playback.settled.is_empty());
    }

    /// A round that ends with a Blackjack right after the cards.
    fn blackjack(outcome: Outcome, payout: u32) -> Event {
        Event::BlackjackSettled {
            outcome,
            bet: 100,
            payout,
            dealer: Hand::new(),
        }
    }

    #[test]
    fn a_blackjack_can_be_read_before_it_leaves_with_the_chips() {
        for speed in [0.5, 1.0, 3.0] {
            let (mut rules, texts, mut playback) = table_with_a_bet();
            rules.apply(Action::Bet(1)).expect("a bet");
            playback.speed = speed;
            playback.show(blackjack(Outcome::Blackjack, 250), &rules, &texts);
            let word = playback.shown.hands[0].word;
            assert_eq!(word, Some((Word::Blackjack, 0.0)));
            assert!(playback.shown.messages.is_empty());
            assert_eq!(playback.shown.dealer_blackjack, None);
            let start = playback.leaving_bet().expect("the bet is on the oval");
            playback.update(BLACKJACK_REST, &rules, &texts);
            assert_eq!(playback.leaving_bet(), Some(start));
            while playback.leaving_bet().is_some() {
                playback.update(0.01, &rules, &texts);
            }
            // Nothing else is left to wait for.
            assert!(!playback.is_running() && playback.words_are_read());
        }
    }

    #[test]
    fn the_sign_shows_the_blackjack_of_the_dealer_long_enough() {
        for (outcome, payout) in [(Outcome::Loss, 0), (Outcome::Push, 100)] {
            let (mut rules, texts, mut playback) = table_with_a_bet();
            rules.apply(Action::Bet(1)).expect("a bet");
            playback.show(blackjack(outcome, payout), &rules, &texts);
            // The amount is gone, so the sign is free.
            assert_eq!(playback.bet_on_the_table(), None);
            assert_eq!(playback.shown.dealer_blackjack, Some(0.0));
            assert!(playback.shown.messages.is_empty());
            playback.update(WORD_TIME - 0.1, &rules, &texts);
            assert!(!playback.words_are_read());
            playback.update(0.2, &rules, &texts);
            assert!(playback.words_are_read());
            playback.play(Vec::new());
            assert_eq!(playback.shown.dealer_blackjack, None);
        }
    }

    #[test]
    fn the_speed_shortens_the_ways_but_not_the_time_to_read() {
        /// Seconds until a new bet lies on the oval.
        fn time_to_bet(speed: f32) -> f32 {
            let texts = english();
            let rules = Blackjack::new("Flo", Stats::default());
            let mut playback = Playback::new(&rules);
            playback.speed = speed;
            playback.play(vec![Event::BetPlaced {
                bet: 100,
                chips_left: 900,
                all_in: false,
            }]);
            let mut time = 0.0;
            while playback.is_running() {
                playback.update(0.001, &rules, &texts);
                time += 0.001;
            }
            time
        }
        let normal = time_to_bet(1.0);
        assert!((time_to_bet(2.0) - normal / 2.0).abs() < 0.01);
        assert!((time_to_bet(0.5) - normal * 2.0).abs() < 0.01);

        let (mut rules, texts, mut playback) = table_with_a_bet();
        rules.apply(Action::Bet(1)).expect("a bet");
        playback.speed = 3.0;
        playback.shown.hands[0].word = Some((Word::Push, 0.0));
        playback.update(WORD_TIME - 0.1, &rules, &texts);
        assert!(!playback.words_are_read());
        playback.update(0.2, &rules, &texts);
        assert!(playback.words_are_read());
    }

    #[test]
    fn an_all_in_is_a_gold_chip_that_lands_before_the_cards_come() {
        let texts = english();
        let mut rules = Blackjack::new("Flo", Stats::default());
        let mut playback = Playback::new(&rules);
        playback.play(rules.apply(Action::AllIn).unwrap());
        playback.update(FLIGHT / 2.0, &rules, &texts);
        // The bet counts once the chip has landed, as with any other bet.
        assert_eq!(stake_and_chips(&playback), (0, 1000));
        assert_eq!(playback.bet_on_the_table(), None);
        assert!(playback.gold.is_moving() && !playback.table_cards.is_moving());
        playback.update(FLIGHT / 2.0, &rules, &texts);
        assert_eq!(stake_and_chips(&playback), (1000, 0));
        assert_eq!(playback.gold.bet(), Some(1000));
        assert_eq!(playback.bet_on_the_table(), Some(1000));
        assert!(playback.stakes.is_empty() && playback.table_cards.is_moving());
    }

    #[test]
    fn insurance_is_paid_after_the_card_is_turned_over() {
        let (rules, texts, mut playback) = table_with_a_bet();
        let taken = Event::InsuranceTaken {
            cost: 50,
            chips_left: 850,
        };
        playback.play(vec![
            taken,
            Event::InsuranceWon { amount: 100 },
            blackjack(Outcome::Loss, 0),
            Event::RoundEnded { chips: 1000 },
        ]);
        // The chip lies there and the player reads the message; nothing is paid yet.
        playback.update(FLIGHT, &rules, &texts);
        playback.update(PAUSE / 2.0, &rules, &texts);
        assert_eq!(
            playback.shown.insurance.as_deref(),
            Some("You take\ninsurance\nfor $50,\n$850 left.")
        );
        assert!(playback.shown.messages.is_empty() && playback.glides.is_empty());
        assert_eq!(
            (playback.purple.bet(), playback.shown_chips()),
            (Some(50), 850)
        );
        // Now the card turns over, and only then comes the money.
        playback.update(PAUSE / 2.0, &rules, &texts);
        assert!(playback.table_cards.is_moving() && playback.glides.is_empty());
        playback.update(0.2, &rules, &texts);
        let news = playback.shown.insurance.as_deref();
        assert_eq!(news, Some("Insurance\npays!"));
        assert!(playback.shown.dealer_blackjack.is_some());
        assert!(playback.shown.messages.is_empty());
        let numbers: Vec<&str> = playback.glides.iter().map(|g| g.text.as_str()).collect();
        assert_eq!(numbers, ["−$100", "+$100"]);
        // The 150 chips that come back are still on their way.
        assert_eq!(playback.shown_chips(), 850);
    }

    #[test]
    fn a_lost_insurance_goes_back_and_the_round_goes_on() {
        let (rules, texts, mut playback) = table_with_a_bet();
        let taken = Event::InsuranceTaken {
            cost: 50,
            chips_left: 850,
        };
        playback.play(vec![taken, Event::InsuranceLost { cost: 50 }]);
        playback.update(FLIGHT, &rules, &texts);
        playback.update(PAUSE, &rules, &texts);
        let news = playback.shown.insurance.as_deref();
        assert_eq!(news, Some("No\nBlackjack."));
        assert_eq!(playback.glides[0].text, "−$50");
        assert!(playback.purple.is_moving() && playback.purple.bet().is_none());
        assert_eq!(playback.shown_chips(), 850);
        // The bet of the round stays where it is.
        assert!(!playback.stakes.is_empty());
    }

    /// Hands with these cards, one text per hand: "88" is a pair of eights.
    fn hands(ranks: &[&str]) -> Vec<Hand> {
        let card = |c| Card {
            rank: if c == '8' { Rank::Eight } else { Rank::Two },
            suit: Suit::Hearts,
        };
        let hand = |text: &&str| {
            let mut hand = Hand::new();
            text.chars().for_each(|c| hand.add(card(c)));
            hand
        };
        ranks.iter().map(hand).collect()
    }

    /// What the player sees of the bets: all of them together, and the chips that are left.
    fn stake_and_chips(playback: &Playback) -> (u32, u32) {
        (playback.shown.stake(), playback.shown.chips)
    }

    #[test]
    fn a_split_counts_at_once_and_leaves_one_card_in_each_hand() {
        let (rules, texts, mut playback) = table_with_a_bet();
        playback.shown.set_cards(hands(&["88"]));
        let split = Event::Split {
            hand: 0,
            chips_left: 800,
            hands: hands(&["82", "82"]),
            aces: false,
        };
        playback.play(vec![split]);
        playback.update(0.0, &rules, &texts);
        assert_eq!(stake_and_chips(&playback), (200, 800));
        // The second cards are still in the shoe.
        let totals = playback.shown.hands.iter().map(|hand| hand.hand.total());
        assert_eq!(totals.collect::<Vec<u32>>(), [8, 8]);
    }

    #[test]
    fn a_double_counts_when_its_chip_has_landed_and_then_the_card_comes() {
        let (rules, texts, mut playback) = table_with_a_bet();
        playback.shown.set_cards(hands(&["82"]));
        let double = Event::Doubled {
            hand: 0,
            bet: 200,
            hands: hands(&["822"]),
        };
        playback.play(vec![double]);
        playback.update(ADD / 2.0, &rules, &texts);
        assert_eq!(stake_and_chips(&playback), (100, 900));
        assert!(playback.stakes.is_moving() && !playback.table_cards.is_moving());
        playback.update(ADD / 2.0, &rules, &texts);
        assert_eq!(stake_and_chips(&playback), (200, 800));
        assert!(!playback.stakes.is_moving() && playback.table_cards.is_moving());
    }

    #[test]
    fn news_about_a_table_outlasts_the_round_and_then_disappears() {
        let (rules, texts, mut playback) = table_with_a_bet();
        playback.show(Event::TableUnlocked { table: 2 }, &rules, &texts);
        // Starting a round usually brings no events.
        playback.play(Vec::new());
        assert_eq!(
            playback.shown.notices,
            ["New table unlocked: Table 2!", "Press T to change tables."]
        );
        playback.update(NEWS_TIME - 0.1, &rules, &texts);
        assert_eq!(playback.shown.notices.len(), 2);
        playback.update(0.2, &rules, &texts);
        assert!(playback.shown.notices.is_empty());
    }
}
