//! The cards on the table as the player sees them: where each one lies, and how it gets there.
//!
//! The rules only say which cards a hand holds. Here every card is a thing of its own with a
//! place and a `Mover`, so it can slide out of the shoe, turn over, move aside at a split and
//! go to the discard pile. New cards come one after the other, like from a dealer's hand.

use std::collections::VecDeque;
use std::f32::consts::{FRAC_PI_2, PI};

use blackjack::card::{Card, Rank, Suit};
use loadoutlab_engine::glam::Quat;
use loadoutlab_engine::{Move, Mover, Object, Pose};

use crate::cards::{self, Cards};
use crate::layout;

/// Seconds for a card to slide from the shoe to its place.
const SLIDE: f32 = 0.3;

/// Seconds for a card to turn over.
const FLIP: f32 = 0.15;

/// Seconds for the hands to move apart after a split.
pub(crate) const REARRANGE: f32 = 0.3;

/// Seconds for all cards to slide to the discard pile.
const COLLECT: f32 = 0.35;

/// How much higher a card is in the middle of turning over: half its width, so its edge never
/// cuts into the table.
const FLIP_LIFT: f32 = cards::WIDTH / 2.0;

/// Where a card lies.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Place {
    /// The dealer's card number `index` (counted from 0).
    Dealer(usize),
    /// Card number `index` of the player's hand number `hand` (both counted from 0).
    Player { hand: usize, index: usize },
    /// On its way to the discard pile; it disappears once it is there.
    Discard,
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
}

impl TableCards {
    /// An empty table.
    pub fn new() -> TableCards {
        TableCards {
            cards: Vec::new(),
            hands: 1,
            waiting: VecDeque::new(),
            dealt: 0,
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
        let target = self.pose(Place::Discard, false, false);
        for card in &mut self.cards {
            card.place = Place::Discard;
            card.mover.push(Move::to(target, COLLECT).lifted(FLIP_LIFT));
        }
        self.hands = 1;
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

    /// True while cards lie on the table, not counting those on their way to the pile.
    pub fn lie_on_table(&self) -> bool {
        self.cards.iter().any(|card| card.place != Place::Discard)
    }

    /// True while a card moves or waits for its turn.
    pub fn is_moving(&self) -> bool {
        !self.waiting.is_empty() || self.cards.iter().any(|card| card.mover.is_moving())
    }

    /// Lets time pass. The next step starts once every card lies still.
    pub fn update(&mut self, seconds: f32) {
        for card in &mut self.cards {
            card.mover.update(seconds);
        }
        while !self.cards.iter().any(|card| card.mover.is_moving())
            && let Some(step) = self.waiting.pop_front()
        {
            self.start(step);
        }
        self.remove_collected();
    }

    /// Every card goes straight to where it is going, the waiting ones too.
    pub fn finish(&mut self) {
        loop {
            for card in &mut self.cards {
                card.mover.finish();
            }
            match self.waiting.pop_front() {
                Some(step) => self.start(step),
                None => break,
            }
        }
        self.remove_collected();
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
                // The card starts inside the shoe, so it seems to slide out from under it.
                let start = Pose::at(layout::shoe_start()).turned(face_down());
                let mut mover = Mover::new(start);
                let landed = self.pose(place, sideways, false);
                mover.push(Move::to(landed, SLIDE).lifted(layout::SLIDE_LIFT));
                if face_up {
                    let up = self.pose(place, sideways, true);
                    mover.push(Move::to(up, FLIP).lifted(FLIP_LIFT));
                }
                self.dealt += 1;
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

    /// Cards that have reached the discard pile disappear; the pile shows a back already.
    fn remove_collected(&mut self) {
        self.cards
            .retain(|card| card.place != Place::Discard || card.mover.is_moving());
    }

    /// How a card lies at `place`: face up or face down, along its hand or across it.
    fn pose(&self, place: Place, sideways: bool, face_up: bool) -> Pose {
        let position = match place {
            Place::Dealer(index) => layout::dealer_card(index),
            Place::Player { hand, index } => layout::player_card(self.hands, hand, index),
            Place::Discard => layout::discard_top(),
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
mod tests {
    use super::*;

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
}
