use rand::rngs::StdRng;
use rand::seq::SliceRandom;
use rand::{RngExt, SeedableRng};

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
    /// The shoe's own random generator, so a game can be replayed with a seed.
    rng: StdRng,
}

impl Shoe {
    /// A shuffled shoe with fresh randomness from the system.
    pub fn new() -> Shoe {
        Shoe::with_rng(rand::make_rng())
    }

    /// A shuffled shoe that always comes out the same for the same seed
    /// (to replay a game, for example when hunting a bug).
    pub fn seeded(seed: u64) -> Shoe {
        Shoe::with_rng(StdRng::seed_from_u64(seed))
    }

    fn with_rng(rng: StdRng) -> Shoe {
        let mut shoe = Shoe {
            cards: full_decks(),
            discard: Vec::new(),
            cut: 0,
            rng,
        };
        shoe.shuffle_and_cut();
        shoe
    }

    /// A shoe that deals exactly these cards in this order, without shuffling (for tests).
    #[cfg(test)]
    pub(crate) fn stacked(cards: &[Card]) -> Shoe {
        let mut cards = cards.to_vec();
        cards.reverse(); // draw() takes cards from the end
        Shoe {
            cards,
            discard: Vec::new(),
            cut: 0,
            rng: StdRng::seed_from_u64(0),
        }
    }

    /// Shuffles the cards in the shoe and places the cut card at a new random position.
    fn shuffle_and_cut(&mut self) {
        self.cards.shuffle(&mut self.rng);
        self.cut = self.rng.random_range(CUT_MIN..=CUT_MAX);
    }

    /// Draws the next card. If the shoe is ever empty in the middle of a round
    /// (only possible in an extreme round), the discard pile is shuffled back in first,
    /// so the game never crashes here.
    pub fn draw(&mut self) -> Card {
        if self.cards.is_empty() {
            self.reshuffle();
        }
        if self.cards.is_empty() {
            // Only a stacked test shoe without a discard pile gets here.
            self.cards = full_decks();
            self.shuffle_and_cut();
        }
        self.cards.pop().expect("the shoe was just refilled")
    }

    pub fn cards_left(&self) -> usize {
        self.cards.len()
    }

    pub fn discarded(&self) -> usize {
        self.discard.len()
    }

    /// How many cards are behind the cut card. Once no more are left, the shoe is shuffled.
    pub fn cut(&self) -> usize {
        self.cut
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

impl Default for Shoe {
    fn default() -> Shoe {
        Shoe::new()
    }
}

/// All cards of 6 decks, not shuffled yet.
fn full_decks() -> Vec<Card> {
    let mut cards = Vec::with_capacity(DECKS * 52);
    for _ in 0..DECKS {
        for suit in Suit::ALL {
            for rank in Rank::ALL {
                cards.push(Card { rank, suit });
            }
        }
    }
    cards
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

    #[test]
    fn same_seed_same_cards() {
        let mut a = Shoe::seeded(42);
        let mut b = Shoe::seeded(42);
        for _ in 0..20 {
            assert_eq!(a.draw(), b.draw());
        }
    }

    #[test]
    fn empty_shoe_refills_from_discard_pile() {
        let ace = Card { rank: Rank::Ace, suit: Suit::Spades };
        let king = Card { rank: Rank::King, suit: Suit::Hearts };
        let mut shoe = Shoe::stacked(&[ace, king]);
        assert_eq!(shoe.draw(), ace);
        assert_eq!(shoe.draw(), king);
        shoe.discard(vec![ace, king]);

        // Empty now: the next draw shuffles the discard pile back in instead of crashing.
        let card = shoe.draw();
        assert!(card == ace || card == king);
        assert_eq!(shoe.discarded(), 0);
    }

    #[test]
    fn completely_empty_shoe_never_crashes() {
        let mut shoe = Shoe::stacked(&[]);
        shoe.draw();
        assert_eq!(shoe.cards_left(), TOTAL - 1);
    }
}
