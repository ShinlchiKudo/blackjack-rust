use std::fmt;

use crate::card::{Card, Rank};

#[derive(Debug, Clone, Default)]
pub struct Hand {
    cards: Vec<Card>,
}

impl Hand {
    pub fn new() -> Hand {
        Hand { cards: Vec::new() }
    }

    pub fn add(&mut self, card: Card) {
        self.cards.push(card);
    }

    pub fn cards(&self) -> &[Card] {
        &self.cards
    }

    /// A pair of the same rank (Queen + Queen, not Queen + King).
    pub fn is_pair(&self) -> bool {
        self.cards.len() == 2 && self.cards[0].rank == self.cards[1].rank
    }

    /// Takes the second card away for a split; the hand keeps its first card.
    pub fn split_off(&mut self) -> Card {
        self.cards.pop().expect("Can't split an empty hand")
    }

    /// Gives the cards away (for the discard pile) and leaves the hand empty.
    pub fn take_cards(&mut self) -> Vec<Card> {
        std::mem::take(&mut self.cards)
    }

    /// Total plus whether an Ace still counts as 11.
    fn total_and_soft(&self) -> (u32, bool) {
        let mut total: u32 = self.cards.iter().map(|c| c.rank.value()).sum();
        let mut aces_as_11 = self.cards.iter().filter(|c| c.rank == Rank::Ace).count();

        while total > 21 && aces_as_11 > 0 {
            total -= 10;
            aces_as_11 -= 1;
        }

        (total, aces_as_11 > 0)
    }

    /// Best total: Aces count as 11, or 1 if 11 would put the hand over 21.
    pub fn total(&self) -> u32 {
        self.total_and_soft().0
    }

    /// True when an Ace still counts as 11 (e.g. Ace + 6 = soft 17).
    #[allow(dead_code)] // for later (e.g. showing "soft 17")
    pub fn is_soft(&self) -> bool {
        self.total_and_soft().1
    }

    /// Exactly 2 cards worth 21.
    pub fn is_blackjack(&self) -> bool {
        self.cards.len() == 2 && self.total() == 21
    }

    pub fn is_bust(&self) -> bool {
        self.total() > 21
    }

    /// Only the first card with its value, e.g. "Four of Spades (4)".
    pub fn first_card_text(&self) -> String {
        match self.cards.first() {
            Some(card) => format!("{} ({})", card, card.rank.value()),
            None => String::new(),
        }
    }
}

impl fmt::Display for Hand {
    /// "Ace of Spades, King of Hearts (21)"
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let cards: Vec<String> = self.cards.iter().map(|c| c.to_string()).collect();
        write!(f, "{} ({})", cards.join(", "), self.total())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::card::Suit;

    fn hand(ranks: &[Rank]) -> Hand {
        let mut hand = Hand::new();
        for &rank in ranks {
            hand.add(Card { rank, suit: Suit::Spades });
        }
        hand
    }

    #[test]
    fn ace_ace_nine_is_21() {
        let h = hand(&[Rank::Ace, Rank::Ace, Rank::Nine]);
        assert_eq!(h.total(), 21);
        assert!(h.is_soft());
        assert!(!h.is_blackjack());
    }

    #[test]
    fn ace_king_is_blackjack() {
        let h = hand(&[Rank::Ace, Rank::King]);
        assert_eq!(h.total(), 21);
        assert!(h.is_blackjack());
    }

    #[test]
    fn three_card_21_is_not_blackjack() {
        let h = hand(&[Rank::Seven, Rank::Seven, Rank::Seven]);
        assert_eq!(h.total(), 21);
        assert!(!h.is_blackjack());
    }

    #[test]
    fn soft_and_hard_17() {
        assert!(hand(&[Rank::Ace, Rank::Six]).is_soft());
        let hard = hand(&[Rank::Ace, Rank::Six, Rank::Ten]);
        assert_eq!(hard.total(), 17);
        assert!(!hard.is_soft());
    }

    #[test]
    fn bust() {
        let h = hand(&[Rank::King, Rank::Queen, Rank::Two]);
        assert_eq!(h.total(), 22);
        assert!(h.is_bust());
        assert!(!hand(&[Rank::King, Rank::Ace]).is_bust());
    }

    #[test]
    fn pairs() {
        assert!(hand(&[Rank::Queen, Rank::Queen]).is_pair());
        assert!(hand(&[Rank::Ace, Rank::Ace]).is_pair());
        assert!(!hand(&[Rank::Queen, Rank::King]).is_pair());
        assert!(!hand(&[Rank::Seven, Rank::Seven, Rank::Seven]).is_pair());
    }

    #[test]
    fn split_off_leaves_first_card() {
        let mut h = hand(&[Rank::Eight, Rank::Eight]);
        let card = h.split_off();
        assert_eq!(card.rank, Rank::Eight);
        assert_eq!(h.cards().len(), 1);
        assert_eq!(h.total(), 8);
    }

    #[test]
    fn display() {
        let mut h = Hand::new();
        h.add(Card { rank: Rank::Ace, suit: Suit::Spades });
        h.add(Card { rank: Rank::King, suit: Suit::Hearts });
        assert_eq!(h.to_string(), "Ace of Spades, King of Hearts (21)");
        assert_eq!(h.first_card_text(), "Ace of Spades (11)");
    }
}
