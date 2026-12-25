//! The bets on the table during a round: one chip per hand, and a second one after a double.

use loadoutlab_engine::glam::Vec3;
use loadoutlab_engine::{Move, Mover, Pose};

use super::HEIGHT;
use super::settling::{ARC, at_player};
use crate::layout;
use crate::table_cards::REARRANGE;

/// Seconds for a new chip to get from the player to its place. The hands of a split need the
/// same time to move apart, so the chip has landed before the next card leaves the shoe.
pub(crate) const ADD: f32 = REARRANGE;

/// How far the two chips of a doubled bet lie from the middle, one towards the dealer and one
/// towards the player: the chips are 40 mm wide, so 2 mm stay free between them.
const APART: Vec3 = Vec3::new(0.0, 0.0, 0.021);

/// One chip of a bet.
struct Stake {
    /// The hand it belongs to, counted from 0.
    hand: usize,
    /// From the middle of the bet to this chip.
    offset: Vec3,
    /// Where it is, and the ways it still has to go.
    mover: Mover,
}

/// All bets on the table. Every chip shows the bet of the start of the round.
pub struct Stakes {
    chips: Vec<Stake>,
    /// How many hands the player has; the bets lie in front of them.
    hands: usize,
}

impl Stakes {
    /// A table without bets.
    pub fn new() -> Stakes {
        Stakes {
            chips: Vec::new(),
            hands: 1,
        }
    }

    /// A new round: the bet has landed on the oval.
    pub fn place(&mut self) {
        self.hands = 1;
        self.chips = vec![Stake {
            hand: 0,
            offset: Vec3::ZERO,
            mover: Mover::new(Pose::at(place(1, 0))),
        }];
    }

    /// The chip of hand `hand` makes room towards the dealer, and a second one joins it.
    pub fn double(&mut self, hand: usize) {
        for chip in self.chips.iter_mut().filter(|chip| chip.hand == hand) {
            chip.offset = -APART;
        }
        self.arrange();
        self.add(hand, APART);
    }

    /// Hand `hand` was split, so the player has `hands` hands now: every bet follows its hand,
    /// and the new hand right after it gets a chip of its own.
    pub fn split(&mut self, hand: usize, hands: usize) {
        for chip in self.chips.iter_mut().filter(|chip| chip.hand > hand) {
            chip.hand += 1;
        }
        self.hands = hands;
        self.arrange();
        self.add(hand + 1, Vec3::ZERO);
    }

    /// Hand `hand` is settled: its chips aren't bets anymore. Returns where they lie.
    pub fn take(&mut self, hand: usize) -> Vec<Pose> {
        self.chips
            .extract_if(.., |chip| chip.hand == hand)
            .map(|chip| chip.mover.end())
            .collect()
    }

    /// Lets time pass.
    pub fn update(&mut self, seconds: f32) {
        for chip in &mut self.chips {
            chip.mover.update(seconds);
        }
    }

    /// Every chip goes straight to its place.
    pub fn finish(&mut self) {
        for chip in &mut self.chips {
            chip.mover.finish();
        }
    }

    /// True while a chip is on its way.
    pub fn is_moving(&self) -> bool {
        self.chips.iter().any(|chip| chip.mover.is_moving())
    }

    /// True when no bet lies on the table.
    pub fn is_empty(&self) -> bool {
        self.chips.is_empty()
    }

    /// Where every chip is right now.
    pub fn poses(&self) -> impl Iterator<Item = Pose> {
        self.chips.iter().map(|chip| chip.mover.pose())
    }

    /// A chip from the player for hand `hand`.
    fn add(&mut self, hand: usize, offset: Vec3) {
        let target = place(self.hands, hand) + offset;
        let mut mover = Mover::new(at_player(target));
        mover.push(Move::to(Pose::at(target), ADD).lifted(ARC));
        self.chips.push(Stake {
            hand,
            offset,
            mover,
        });
    }

    /// The chips on the table slide to where they belong now.
    fn arrange(&mut self) {
        for chip in &mut self.chips {
            let target = place(self.hands, chip.hand) + chip.offset;
            chip.mover.push(Move::to(Pose::at(target), ADD));
        }
    }
}

/// The middle of the bet of hand `hand`, at the height of a chip lying on the cloth.
pub(super) fn place(hands: usize, hand: usize) -> Vec3 {
    layout::bet_place(hands, hand) + Vec3::Y * (HEIGHT / 2.0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::chips::RADIUS;

    /// Where all chips lie once they stopped, from left to right.
    fn places(stakes: &mut Stakes) -> Vec<Vec3> {
        stakes.finish();
        let mut places: Vec<Vec3> = stakes.poses().map(|pose| pose.position).collect();
        places.sort_by(|a, b| (a.x, a.z).partial_cmp(&(b.x, b.z)).unwrap());
        places
    }

    #[test]
    fn a_double_lies_one_behind_the_other_in_the_oval() {
        let mut stakes = Stakes::new();
        stakes.place();
        let middle = places(&mut stakes)[0];
        stakes.double(0);
        assert_eq!(places(&mut stakes), [middle - APART, middle + APART]);
        let edge = middle + APART + Vec3::Z * RADIUS;
        assert!(edge.z < layout::BETTING_SPOT.z + layout::BETTING_LENGTH / 2.0);
    }

    #[test]
    fn every_bet_follows_its_hand_when_another_one_is_split() {
        let mut stakes = Stakes::new();
        stakes.place();
        stakes.split(0, 2);
        stakes.double(1);
        stakes.split(0, 3);
        let doubled = place(3, 2);
        let expected = [place(3, 0), place(3, 1), doubled - APART, doubled + APART];
        assert_eq!(places(&mut stakes), expected);
        assert_eq!(stakes.take(2).len(), 2);
        assert_eq!(places(&mut stakes), expected[..2]);
    }

    #[test]
    fn new_chips_have_landed_when_the_next_card_may_come() {
        let mut stakes = Stakes::new();
        stakes.place();
        stakes.split(0, 2);
        stakes.update(ADD / 2.0);
        assert!(stakes.is_moving());
        stakes.update(ADD / 2.0);
        assert!(!stakes.is_moving());
    }
}
