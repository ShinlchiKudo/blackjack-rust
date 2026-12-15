use rand::seq::SliceRandom;

use crate::card::{Card, Rank, Suit};

const DECKS: usize = 6;

pub struct Shoe {
    cards: Vec<Card>,
}

impl Shoe {
    pub fn new() -> Shoe {
        let mut cards = Vec::new();

        for _ in 0..DECKS {
            for suit in Suit::ALL {
                for rank in Rank::ALL {
                    cards.push(Card { rank, suit });
                }
            }
        }

        cards.shuffle(&mut rand::rng());

        Shoe { cards }
    }

    pub fn draw(&mut self) -> Card {
        self.cards.pop().expect("The shoe is empty!")
    }

    pub fn cards_left(&self) -> usize {
        self.cards.len()
    }
}
