//! The cards on the table as the player sees them: where each one lies, and how it gets there.
//!
//! The rules only say which cards a hand holds. Here every card is a thing of its own with a
//! place and a `Mover`, so it can slide out of the shoe, turn over, move aside at a split and
//! go to the discard pile. New cards come one after the other, like from a dealer's hand.

use std::collections::VecDeque;
use std::f32::consts::{FRAC_PI_2, PI};

use blackjack::card::{Card, Rank, Suit};
use blackjack::shoe::Shoe;
use loadoutlab_engine::glam::Quat;
use loadoutlab_engine::{Move, Mover, Object, Pose};

use crate::cards::{self, Cards};
use crate::dealing_shoe::Stock;
use crate::shuffling::Shuffling;
use crate::{dealing_shoe, layout};

/// Seconds for a card to slide out of the shoe and to its place.
const SLIDE: f32 = 0.45;

/// Seconds for a card to turn over.
const FLIP: f32 = 0.15;

/// Seconds for the hands to move apart after a split.
pub(crate) const REARRANGE: f32 = 0.3;

/// Seconds for a card to slide through the gap back into the shoe.
const SLIDE_IN: f32 = 0.25;

/// Seconds for all cards to slide to the discard pile, or to the gap of the shoe.
const COLLECT: f32 = 0.45;

/// How much higher a card is in the middle of turning over: half its width, so its edge never
/// cuts into the table.
const FLIP_LIFT: f32 = cards::WIDTH / 2.0;

/// How much higher cards fly when they leave the table: a bit more than half their length. The
/// sideways card of a double also tips over its short side.
const COLLECT_LIFT: f32 = cards::LENGTH / 2.0 + 0.006;

/// Where a card lies.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Place {
    /// The dealer's card number `index` (counted from 0).
    Dealer(usize),
    /// Card number `index` of the player's hand number `hand` (both counted from 0).
    Player { hand: usize, index: usize },
    /// On its way to the discard pile; it disappears once it is there.
    Discard,
    /// On its way back into the shoe; it disappears once it is there.
    Shoe,
}

/// One card on the table.
struct TableCard {
    /// Which card it is.
    card: Card,
    /// Its number among all cards dealt so far. The shoe has every card six times, so this
    /// tells the engine which of them it is.
    number: usize,
    /// Where it lies, or where it is going.
    place: Place,
    /// Lies across its hand: the card of a double.
    sideways: bool,
    /// Where it is now and the movements still to come.
    mover: Mover,
}

/// What a card does when its turn comes.
enum Step {
    /// A new card slides out of the shoe to `place`; there it turns face up if `face_up`.
    Deal {
        card: Card,
        place: Place,
        face_up: bool,
        sideways: bool,
    },
    /// The card at this place turns face up where it lies.
    Flip(Place),
}

/// All cards on the table, and the ones still waiting for their turn.
pub struct TableCards {
    /// The cards that are on the table or on their way.
    cards: Vec<TableCard>,
    /// How many hands the player has; all hands lie centered (see `layout::player_card`).
    hands: usize,
    /// Steps that wait until every card lies still.
    waiting: VecDeque<Step>,
    /// How many cards were dealt so far.
    dealt: usize,
    /// How many cards the shoe and the holder show. A card counts there while it isn't here.
    pub stock: Stock,
    /// The cards that are being shuffled, or on their way from the holder back into the shoe.
    pub shuffling: Option<Shuffling>,
}

impl TableCards {
    /// An empty table.
    pub fn new() -> TableCards {
        TableCards {
            cards: Vec::new(),
            hands: 1,
            waiting: VecDeque::new(),
            dealt: 0,
            stock: Stock::default(),
            shuffling: None,
        }
    }

    /// A new card from the shoe for `place`. It lands face down and turns face up there if
    /// `face_up`; a `sideways` card lies across its hand.
    pub fn deal(&mut self, card: Card, place: Place, face_up: bool, sideways: bool) {
        self.waiting.push_back(Step::Deal {
            card,
            place,
            face_up,
            sideways,
        });
    }

    /// The face-down card at `place` turns face up, after the cards before it.
    pub fn flip(&mut self, place: Place) {
        self.waiting.push_back(Step::Flip(place));
    }

    /// Hand `hand` was split, so the player has `hands` hands now: the hands after it move one
    /// on, its second card becomes the first card of the new hand, and all hands slide to
    /// their new places together.
    pub fn split(&mut self, hand: usize, hands: usize) {
        for card in &mut self.cards {
            if let Place::Player { hand: h, index } = &mut card.place {
                if *h > hand {
                    *h += 1;
                } else if *h == hand && *index == 1 {
                    *h = hand + 1;
                    *index = 0;
                }
            }
        }
        self.hands = hands;
        // First where every card has to go, then the movements; `pose` needs the whole table.
        let targets: Vec<Pose> = self
            .cards
            .iter()
            .map(|card| self.pose(card.place, card.sideways, true))
            .collect();
        for (card, target) in self.cards.iter_mut().zip(targets) {
            if matches!(card.place, Place::Player { .. }) {
                card.mover.push(Move::to(target, REARRANGE));
            }
        }
    }

    /// All cards slide together to the discard pile, turning face down on the way. The next
    /// round starts with one hand again.
    pub fn collect(&mut self) {
        for (index, card) in self.cards.iter_mut().enumerate() {
            // Each one lies on the one before, and the first one on the pile.
            let target = dealing_shoe::on_top_of(self.stock.used + index + 1).turned(face_down());
            let way = dealing_shoe::way_into_the_holder(card.mover.end(), target);
            card.place = Place::Discard;
            card.mover
                .push(Move::to(target, COLLECT).through(way).lifted(COLLECT_LIFT));
        }
        self.hands = 1;
    }

    /// All cards slide together back into the shoe, turning face down on the way, and the used ones
    /// from the holder, too. `shoe` is the new one. After a new game and for the decoration of the
    /// menu, because no card is used then.
    pub fn back_into_the_shoe(&mut self, shoe: &Shoe) {
        let mut way: Vec<Pose> = dealing_shoe::way_back()
            .into_iter()
            .map(|pose| pose.turned(face_down()))
            .collect();
        let first = way.pop().expect("the way has several poses");
        for card in &mut self.cards {
            card.place = Place::Shoe;
            card.mover.push(Move::to(way[0], COLLECT).lifted(COLLECT_LIFT));
            card.mover.push(Move::to(first, SLIDE_IN).through(way.clone()));
        }
        self.hands = 1;
        if self.stock.used > 0 {
            let left = self.stock.left + self.cards.len();
            self.shuffling = Some(Shuffling::back(self.stock, left, shoe.cut()));
        }
        self.count(shoe);
    }

    /// Shuffles the used cards and the rest from the shoe, the way the player sees it. `shoe` is
    /// already shuffled.
    pub fn shuffle(&mut self, shoe: &Shoe) {
        self.shuffling = Some(Shuffling::new(self.stock, shoe.cut()));
        self.count(shoe);
    }

    /// Takes over the numbers of the rules. They count a card as soon as it leaves the table, but
    /// here it only counts once it has arrived.
    pub fn count(&mut self, shoe: &Shoe) {
        let coming = |to: Place| self.cards.iter().filter(|card| card.place == to).count();
        let shuffled = self.shuffling.as_ref().map_or(0, Shuffling::cards);
        self.stock = Stock {
            left: shoe
                .cards_left()
                .saturating_sub(coming(Place::Shoe) + shuffled),
            cut: shoe.cut(),
            used: shoe.discarded().saturating_sub(coming(Place::Discard)),
        };
    }

    /// Cards that have arrived in the shoe or in the holder disappear and count there from now on.
    fn put_away(&mut self) {
        let stock = &mut self.stock;
        self.cards.retain(|card| {
            if card.mover.is_moving() {
                return true;
            }
            match card.place {
                Place::Shoe => stock.left += 1,
                Place::Discard => stock.used += 1,
                Place::Dealer(_) | Place::Player { .. } => return true,
            }
            false
        });
    }

    /// A finished Blackjack for the main menu; it has nothing to do with the player's game.
    pub fn deal_decoration(&mut self) {
        for (index, (rank, suit)) in [(Rank::Ace, Suit::Spades), (Rank::King, Suit::Hearts)]
            .into_iter()
            .enumerate()
        {
            let place = Place::Player { hand: 0, index };
            self.deal(Card { rank, suit }, place, true, false);
        }
    }

    /// True while cards lie on the table, not counting those on their way to the pile or the shoe.
    pub fn lie_on_table(&self) -> bool {
        let leaves = |place| matches!(place, Place::Discard | Place::Shoe);
        self.cards.iter().any(|card| !leaves(card.place))
    }

    /// True while a card moves or waits for its turn.
    pub fn is_moving(&self) -> bool {
        !self.waiting.is_empty() || self.is_under_way()
    }

    /// True while a card moves.
    fn is_under_way(&self) -> bool {
        self.shuffling.is_some() || self.cards.iter().any(|card| card.mover.is_moving())
    }

    /// The shuffled cards are in the shoe and count there from now on.
    fn end_shuffling(&mut self) {
        if let Some(shuffling) = self.shuffling.take() {
            self.stock.left += shuffling.cards();
        }
    }

    /// Lets time pass. The next step starts once every card lies still.
    pub fn update(&mut self, seconds: f32) {
        for card in &mut self.cards {
            card.mover.update(seconds);
        }
        if let Some(shuffling) = &mut self.shuffling
            && !shuffling.update(seconds)
        {
            self.end_shuffling();
        }
        while !self.is_under_way()
            && let Some(step) = self.waiting.pop_front()
        {
            self.start(step);
        }
        self.put_away();
    }

    /// Every card goes straight to where it is going, the waiting ones too.
    pub fn finish(&mut self) {
        self.end_shuffling();
        loop {
            for card in &mut self.cards {
                card.mover.finish();
            }
            match self.waiting.pop_front() {
                Some(step) => self.start(step),
                None => break,
            }
        }
        self.put_away();
    }

    /// The objects of all cards, where they are right now.
    pub fn objects(&self, cards: &Cards) -> Vec<Object> {
        self.cards
            .iter()
            .flat_map(|card| {
                let thing = ("card", card.number);
                cards.objects(card.card, card.mover.matrix(), Some(thing))
            })
            .collect()
    }

    /// Starts one step: a card comes out of the shoe, or turns over.
    fn start(&mut self, step: Step) {
        match step {
            Step::Deal {
                card,
                place,
                face_up,
                sideways,
            } => {
                let start = dealing_shoe::first_card().turned(face_down());
                let mut mover = Mover::new(start);
                let up = self.pose(place, sideways, true);
                let way = dealing_shoe::way_out(up)
                    .into_iter()
                    .map(|pose| pose.turned(face_down()));
                let landed = self.pose(place, sideways, false);
                mover.push(Move::to(landed, SLIDE).through(way.collect()));
                if face_up {
                    mover.push(Move::to(up, FLIP).lifted(FLIP_LIFT));
                }
                self.dealt += 1;
                self.stock.left = self.stock.left.saturating_sub(1);
                self.cards.push(TableCard {
                    card,
                    number: self.dealt,
                    place,
                    sideways,
                    mover,
                });
            }
            Step::Flip(place) => {
                let Some(index) = self.cards.iter().position(|card| card.place == place) else {
                    return;
                };
                let up = self.pose(place, self.cards[index].sideways, true);
                self.cards[index]
                    .mover
                    .push(Move::to(up, FLIP).lifted(FLIP_LIFT));
            }
        }
    }

    /// How a card lies at `place`: face up or face down, along its hand or across it.
    fn pose(&self, place: Place, sideways: bool, face_up: bool) -> Pose {
        let position = match place {
            Place::Dealer(index) => layout::dealer_card(index),
            Place::Player { hand, index } => layout::player_card(self.hands, hand, index),
            // These two have ways of their own, see `dealing_shoe`.
            Place::Discard => layout::DISCARD_PILE,
            Place::Shoe => layout::SHOE,
        };
        let mut pose = Pose::at(position);
        if sideways {
            pose = pose.turned(Quat::from_rotation_y(FRAC_PI_2));
        }
        if !face_up {
            pose = pose.turned(face_down());
        }
        pose
    }
}

/// A card lying face down: half a turn around its long side, as in `cards.rs`.
fn face_down() -> Quat {
    Quat::from_rotation_z(PI)
}

#[cfg(test)]
use loadoutlab_engine::glam;

#[cfg(test)]
impl TableCards {
    /// True when the card at `place` shows its back.
    pub fn shows_its_back(&self, place: Place) -> bool {
        let card = self.cards.iter().find(|card| card.place == place);
        card.is_some_and(|card| (card.mover.pose().rotation * glam::Vec3::Y).y < 0.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{chip_tray, dealer};
    use loadoutlab_engine::glam::Vec3;

    /// Many points of a card.
    fn points(pose: Pose) -> impl Iterator<Item = Vec3> {
        (0..25).map(move |number| {
            let part = Vec3::new((number % 5) as f32, 0.0, (number / 5) as f32) / 4.0;
            let size = Vec3::new(cards::WIDTH, 0.0, cards::LENGTH);
            let corner = (part - Vec3::splat(0.5)).with_y(0.0) * size;
            pose.position + pose.rotation * corner
        })
    }

    #[test]
    fn the_same_card_twice_is_two_things() {
        let mut table = TableCards::new();
        let card = Card {
            rank: Rank::Ace,
            suit: Suit::Spades,
        };
        for index in 0..2 {
            table.deal(card, Place::Player { hand: 0, index }, true, false);
        }
        table.finish();
        let numbers = |table: &TableCards| -> Vec<usize> {
            table.cards.iter().map(|card| card.number).collect()
        };
        assert_eq!(numbers(&table), [1, 2]);
        // Numbers are never used again, also not after the cards are gone.
        table.collect();
        table.finish();
        table.deal(card, Place::Dealer(0), true, false);
        table.finish();
        assert_eq!(numbers(&table), [3]);
    }

    #[test]
    fn cards_that_leave_never_touch_the_table_or_the_glass() {
        let place = |number: usize| match number {
            0..5 => Place::Dealer(number),
            _ => Place::Player {
                hand: (number - 5) / 4,
                index: (number - 5) % 4,
            },
        };
        let card = Card {
            rank: Rank::Two,
            suit: Suit::Clubs,
        };
        for (used, into_the_shoe) in [(0, true), (0, false), (100, false), (250, false)] {
            let mut table = TableCards::new();
            table.hands = 4;
            table.stock.used = used;
            for place in (0..21).map(place) {
                // The third card can be the one of a double.
                let sideways = matches!(place, Place::Player { index: 2, .. });
                table.deal(card, place, true, sideways);
            }
            table.finish();
            if into_the_shoe {
                table.back_into_the_shoe(&Shoe::new());
            } else {
                table.collect();
            }
            while table.is_moving() {
                table.update(0.01);
                for card in &table.cards {
                    for point in points(card.mover.pose()) {
                        assert!(point.y > 0.0, "{point} is below the table");
                        assert!(!dealing_shoe::hits_the_holder(point), "{point}, {used}");
                        assert!(!chip_tray::hits(point), "{point}, {used}");
                    }
                }
            }
        }
    }

    #[test]
    fn no_card_goes_through_the_hands_of_the_dealer() {
        let card = Card {
            rank: Rank::Two,
            suit: Suit::Clubs,
        };
        let player = (0..4).flat_map(|hand| (0..5).map(move |index| Place::Player { hand, index }));
        let places = (0..12).map(Place::Dealer).chain(player);
        for place in places {
            for (sideways, into_the_shoe) in [(false, false), (false, true), (true, false)] {
                // Only the player doubles, and only then a card lies across.
                if sideways && matches!(place, Place::Dealer(_)) {
                    continue;
                }
                let mut table = TableCards::new();
                table.hands = 4;
                table.stock.used = 200;
                table.deal(card, place, true, sideways);
                let mut lies = false;
                while table.is_moving() || !lies {
                    if !table.is_moving() {
                        lies = true;
                        if into_the_shoe {
                            table.back_into_the_shoe(&Shoe::new());
                        } else {
                            table.collect();
                        }
                    }
                    table.update(0.01);
                    for card in &table.cards {
                        for point in points(card.mover.pose()) {
                            assert!(!dealer::hits_a_hand(point), "{place:?}: {point}");
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn shuffled_cards_count_once_they_are_in_the_shoe() {
        let shoe = Shoe::new();
        let mut table = TableCards::new();
        table.stock = Stock {
            left: 81,
            cut: 90,
            used: 231,
        };
        table.shuffle(&shoe);
        assert_eq!((table.stock.left, table.stock.used), (0, 0));
        // The next card has to wait for it.
        table.deal_decoration();
        table.update(2.0);
        assert!(table.is_moving() && table.cards.is_empty());
        assert!(table.shuffling.is_some());
        table.update(5.0);
        assert!(table.shuffling.is_none());
        assert_eq!((table.stock.left, table.stock.used), (311, 0));
        assert_eq!(table.stock.cut, shoe.cut());
        // Skipping it ends in the same place.
        table.finish();
        table.shuffle(&shoe);
        table.finish();
        assert!(!table.is_moving());
        assert_eq!(table.stock.left, 312);
    }

    #[test]
    fn a_card_counts_where_it_is() {
        let shoe = Shoe::new();
        let mut table = TableCards::new();
        table.count(&shoe);
        assert_eq!((table.stock.left, table.stock.used), (312, 0));
        table.deal_decoration();
        // The second card waits in the shoe until the first one lies on the table.
        table.update(0.0);
        assert_eq!(table.stock.left, 311);
        table.finish();
        assert_eq!(table.stock.left, 310);
        // On its way a card is in none of the two.
        table.collect();
        table.update(COLLECT / 2.0);
        assert!(!table.lie_on_table());
        assert_eq!((table.stock.left, table.stock.used), (310, 0));
        table.finish();
        assert_eq!((table.stock.left, table.stock.used), (310, 2));
        // The rules have all cards in the shoe again, and it shows them once the last one is in.
        table.deal_decoration();
        table.finish();
        table.back_into_the_shoe(&shoe);
        assert_eq!((table.stock.left, table.stock.used), (308, 0));
        table.update(COLLECT + SLIDE_IN / 2.0);
        assert!(table.is_moving());
        table.update(SLIDE_IN);
        // The two from the holder need a bit longer.
        assert!(table.is_moving() && table.cards.is_empty());
        assert_eq!(table.stock.left, 310);
        table.update(0.5);
        assert!(!table.is_moving());
        assert_eq!((table.stock.left, table.stock.cut), (312, shoe.cut()));
    }
}
