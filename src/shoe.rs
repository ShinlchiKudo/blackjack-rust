use rand::seq::SliceRandom;

use crate::card::{Card, Rank, Suit};

const DECKS: usize = 6;

/// The cut card lies this many cards before the end of the shoe (random, inclusive).
const CUT_MIN: usize = 52;
const CUT_MAX: usize = 104;

pub struct Shoe {
    cards: Vec<Card>,
    discard: Vec<Card>,
    /// Position of the cut card, counted from the end of the shoe.
    /// The cut card is reached when no more than `cut` cards are left.
    cut: usize,
}

impl Shoe {
    pub fn new() -> Shoe {
        let mut cards = Vec::with_capacity(DECKS * 52);

        for _ in 0..DECKS {
            for suit in Suit::ALL {
                for rank in Rank::ALL {
                    cards.push(Card { rank, suit });
                }
            }
        }

        let mut shoe = Shoe {
            cards,
            discard: Vec::new(),
            cut: 0,
        };
        shoe.shuffle_and_cut();
        shoe
    }

    /// Shuffles the cards in the shoe and places the cut card at a new random position.
    fn shuffle_and_cut(&mut self) {
        self.cards.shuffle(&mut rand::rng());
        self.cut = rand::random_range(CUT_MIN..=CUT_MAX);
    }

    pub fn draw(&mut self) -> Card {
        self.cards.pop().expect("The shoe is empty!")
    }

    #[allow(dead_code)] // for later (graphics) and tests
    pub fn cards_left(&self) -> usize {
        self.cards.len()
    }

    #[allow(dead_code)] // for later (graphics) and tests
    pub fn discarded(&self) -> usize {
        self.discard.len()
    }

    /// True once the cut card was reached. Checked before a round, never during one.
    pub fn needs_reshuffle(&self) -> bool {
        self.cards.len() <= self.cut
    }

    /// Puts the used cards of a round on the discard pile.
    pub fn discard(&mut self, cards: Vec<Card>) {
        self.discard.extend(cards);
    }

    /// Puts the discard pile back into the shoe, shuffles everything and places a new cut card.
    pub fn reshuffle(&mut self) {
        self.cards.append(&mut self.discard);
        self.shuffle_and_cut();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const TOTAL: usize = DECKS * 52;

    #[test]
    fn new_shoe_has_312_cards() {
        let shoe = Shoe::new();
        assert_eq!(shoe.cards_left(), TOTAL);
        assert_eq!(shoe.discarded(), 0);
    }

    #[test]
    fn cut_is_in_range() {
        for _ in 0..1000 {
            let shoe = Shoe::new();
            assert!((CUT_MIN..=CUT_MAX).contains(&shoe.cut));
        }
    }

    #[test]
    fn reshuffle_brings_all_cards_back() {
        let mut shoe = Shoe::new();
        while !shoe.needs_reshuffle() {
            let card = shoe.draw();
            shoe.discard(vec![card]);
        }
        assert_eq!(shoe.cards_left() + shoe.discarded(), TOTAL);

        shoe.reshuffle();
        assert_eq!(shoe.cards_left(), TOTAL);
        assert_eq!(shoe.discarded(), 0);
        assert!(!shoe.needs_reshuffle());
    }
}
