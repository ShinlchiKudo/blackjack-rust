//! The chips at the end of a round: the dealer pays, takes the bet or gives it back.

use loadoutlab_engine::glam::Vec3;
use loadoutlab_engine::{Move, Mover, Pose};

use super::stakes;
use crate::layout;
use crate::playback::NEXT_HAND;

/// Seconds for the dealer's chip to fly to its place beside the bet.
const PAY: f32 = 0.45;
/// Seconds the bet and the dealer's chip lie there together.
pub const REST: f32 = 0.15;
/// Seconds for a chip to slide to the player.
const COLLECT: f32 = 0.50;
/// Seconds for a lost bet to fly to the dealer.
const LOSE: f32 = 0.45;
/// From the bet to the dealer's chip: the chips are 40 mm wide, so 5 mm stay free.
const BESIDE: Vec3 = Vec3::new(0.045, 0.0, 0.0);
/// How much higher a chip is halfway, in meters, so it passes above the cards.
pub(super) const ARC: f32 = 0.020;

/// A chip of a settled hand on its way.
pub struct SettledChip {
    /// What the dealer pays with it. None is the bet itself, which keeps its value.
    pub paid: Option<u32>,
    /// Where it is, and the ways it still has to go.
    pub mover: Mover,
}

/// Where the player takes and hands out the chip for `place`: beyond the leather rim, below the
/// lower edge of the picture. The chips of a doubled bet stay one behind the other on the
/// whole way.
pub(super) fn at_player(place: Vec3) -> Pose {
    let way = layout::PLAYER_SIDE - layout::BETTING_SPOT.z;
    Pose::at(place + Vec3::new(0.0, layout::OVER_RIM, way))
}

/// Where the dealer takes and hands out the chip for `place`: above the upper edge.
fn at_dealer(place: Vec3) -> Pose {
    Pose::at(Vec3::new(place.x, 0.15, place.z - 0.37))
}

/// The way from `place` to the player.
fn to_player(place: Vec3) -> Move {
    Move::to(at_player(place), COLLECT).lifted(ARC)
}

/// The chips that move when hand `hand` of `hands` is settled. `stakes` are the places of the
/// chips the player bet on it, and `payout` is what comes back for the whole `bet`. A win lies
/// there for `rest` seconds.
pub fn settle(
    hands: usize,
    hand: usize,
    stakes: &[Pose],
    bet: u32,
    payout: u32,
    rest: f32,
) -> Vec<SettledChip> {
    let turn = NEXT_HAND * hand as f32;
    pay(stakes::place(hands, hand), stakes, turn, bet, payout, rest)
}

/// The dealer takes the bets at `stakes`, because the player leaves the table in the middle of
/// a round. The main menu shows more of the room behind the table, so these chips fly higher
/// than a lost bet: above the eyes of both views, where neither can see them.
pub fn take_away(stakes: Vec<Pose>) -> impl Iterator<Item = SettledChip> {
    let eyes = layout::MENU_EYE.y.max(layout::CAMERA_EYE.y);
    stakes.into_iter().map(move |pose| {
        let mut mover = Mover::new(pose);
        let away = pose.position + Vec3::new(0.0, eyes + 0.05, -0.60);
        mover.push(Move::to(Pose::at(away), LOSE));
        SettledChip { paid: None, mover }
    })
}

/// The same as `settle` for any bet: `place` is its middle, and its chips wait `turn` seconds.
pub(super) fn pay(
    place: Vec3,
    stakes: &[Pose],
    turn: f32,
    bet: u32,
    payout: u32,
    rest: f32,
) -> Vec<SettledChip> {
    // The dealer adds the winnings to the bet. On a surrender half the bet comes back.
    let paid = if payout > bet {
        payout - bet
    } else if payout < bet {
        payout
    } else {
        0
    };
    let mut chips = Vec::new();

    for &pose in stakes {
        let mut mover = Mover::new(pose);
        if payout < bet {
            mover.push(Move::to(pose, turn));
            mover.push(Move::to(at_dealer(pose.position), LOSE).lifted(ARC));
        } else {
            let wait = if paid > 0 { PAY + rest } else { 0.0 };
            mover.push(Move::to(pose, turn + wait));
            mover.push(to_player(pose.position));
        }
        chips.push(SettledChip { paid: None, mover });
    }

    if paid > 0 {
        let beside = place + BESIDE;
        let mut mover = Mover::new(at_dealer(beside));
        mover.push(Move::to(at_dealer(beside), turn));
        mover.push(Move::to(Pose::at(beside), PAY).lifted(ARC));
        mover.push(Move::to(Pose::at(beside), rest));
        mover.push(to_player(beside));
        chips.push(SettledChip {
            paid: Some(paid),
            mover,
        });
    }
    chips
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cards;
    use crate::chips::{HEIGHT, RADIUS, amounts};
    use crate::furniture::clears_rim;
    use crate::sign::room_above;
    use blackjack::payout::{Outcome, payout};
    use loadoutlab_engine::glam::Vec2;

    #[test]
    fn bets_of_a_left_round_end_above_the_eyes_of_both_views() {
        let mut chips: Vec<SettledChip> = take_away(vec![bet_on_the_oval()]).collect();
        chips[0].mover.update(LOSE);
        assert!(!chips[0].mover.is_moving());
        let eyes = layout::MENU_EYE.y.max(layout::CAMERA_EYE.y);
        assert!(chips[0].mover.pose().position.y > eyes);
    }

    /// Where the bet of a single hand lies.
    fn bet_on_the_oval() -> Pose {
        Pose::at(stakes::place(1, 0))
    }

    /// The chips of one hand with a bet of 100, after `seconds`.
    fn after(payout: u32, seconds: f32) -> Vec<(Option<u32>, Vec3)> {
        let mut chips = settle(1, 0, &[bet_on_the_oval()], 100, payout, REST);
        for chip in &mut chips {
            chip.mover.update(seconds);
        }
        chips
            .iter()
            .map(|chip| (chip.paid, chip.mover.pose().position))
            .collect()
    }

    fn is_with_player(place: Vec3) -> bool {
        place.z > 0.25
    }

    #[test]
    fn a_win_lies_beside_the_bet_before_both_go_to_the_player() {
        for (payout, winnings) in [(200, 100), (250, 150)] {
            let [(None, bet), (Some(paid), added)] = after(payout, PAY + REST / 2.0)[..] else {
                panic!("a win needs the bet and one chip from the dealer");
            };
            assert_eq!(paid, winnings);
            assert_eq!(added - bet, BESIDE);
            assert!(after(payout, 2.0).iter().all(|chip| is_with_player(chip.1)));
        }
    }

    #[test]
    fn a_surrender_takes_the_bet_and_gives_half_of_it_back() {
        let [(None, bet), (Some(50), back)] = after(50, 2.0)[..] else {
            panic!("a surrender needs the bet and half of it");
        };
        assert!(!is_with_player(bet) && is_with_player(back));
    }

    #[test]
    fn only_the_bet_moves_on_a_loss_or_a_push() {
        for (payout, comes_back) in [(0, false), (100, true)] {
            let [(None, bet)] = after(payout, 2.0)[..] else {
                panic!("the dealer pays nothing here");
            };
            assert_eq!(is_with_player(bet), comes_back);
        }
    }

    #[test]
    fn a_later_hand_waits_for_its_turn_and_a_double_moves_as_a_pair() {
        let middle = stakes::place(2, 1);
        let pair = [-0.021, 0.021].map(|z| Pose::at(middle + Vec3::Z * z));
        for payout in [0, 200, 400] {
            let mut chips = settle(2, 1, &pair, 200, payout, REST);
            let bets = |chips: &[SettledChip]| [0, 1].map(|i| chips[i].mover.pose());
            for chip in &mut chips {
                chip.mover.update(NEXT_HAND);
            }
            assert_eq!(bets(&chips), pair);
            for _ in 0..200 {
                for chip in &mut chips {
                    chip.mover.update(0.01);
                }
                let [back, front] = bets(&chips).map(|pose| pose.position);
                // Less than a chip's width would push one through the other.
                assert!(front.distance(back) > 2.0 * RADIUS);
            }
        }
    }

    #[test]
    fn every_payout_has_its_number() {
        let known: Vec<u32> = amounts().collect();
        for bet in (1..=10).flat_map(blackjack::table::bets) {
            let results = [
                (bet, Outcome::Win),
                (bet, Outcome::Blackjack),
                (bet, Outcome::Surrender),
                (bet * 2, Outcome::Win),
            ];
            for (bet, outcome) in results {
                let chips = settle(1, 0, &[bet_on_the_oval()], bet, payout(outcome, bet), REST);
                // Prepared at the start, so no payout has to wait for its number.
                assert!(known.contains(&chips[1].paid.unwrap()));
            }
        }
    }

    /// How far up a point is in the picture from the seat: 1 is its upper edge, -1 the lower.
    fn height_in_picture(point: Vec3) -> f32 {
        let eye = layout::CAMERA_EYE;
        let forward = (layout::CAMERA_TARGET - eye).normalize();
        let up = forward.cross(Vec3::Y).cross(forward).normalize();
        let ray = point - eye;
        ray.dot(up) / ray.dot(forward) / 22.5_f32.to_radians().tan()
    }

    #[test]
    fn chips_come_and_go_beyond_the_edges_of_the_picture() {
        for (hands, hand) in (1..=4).flat_map(|hands| (0..hands).map(move |hand| (hands, hand))) {
            for offset in [-0.021, 0.0, 0.021] {
                let place = stakes::place(hands, hand) + Vec3::Z * offset;
                let far = at_player(place).position - Vec3::Z * RADIUS;
                assert!(height_in_picture(far + Vec3::Y * HEIGHT / 2.0) < -1.0);
                let near = at_dealer(place).position + Vec3::Z * RADIUS;
                assert!(height_in_picture(near - Vec3::Y * HEIGHT / 2.0) > 1.0);
            }
        }
    }

    #[test]
    fn chips_fly_over_the_sign_with_the_bet() {
        let reach = Vec2::splat(RADIUS);
        for (hands, hand) in (1..=4).flat_map(|hands| (0..hands).map(move |hand| (hands, hand))) {
            let middle = stakes::place(hands, hand);
            let pair = [-0.021, 0.0, 0.021].map(|z| Pose::at(middle + Vec3::Z * z));
            // Lost bets on their way to the dealer, and what the dealer pays.
            for payout in [0, 200] {
                let mut chips = settle(hands, hand, &pair, 100, payout, REST);
                for _ in 0..600 {
                    for chip in &mut chips {
                        chip.mover.update(0.005);
                        let place = chip.mover.pose().position;
                        let room = room_above(place, reach);
                        assert!(
                            room.is_none_or(|room| room > HEIGHT),
                            "{hands} {hand}: {place}"
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn chips_on_their_way_to_the_player_clear_the_rim() {
        for (hands, hand) in (1..=4).flat_map(|hands| (0..hands).map(move |hand| (hands, hand))) {
            let mut mover = Mover::new(Pose::at(stakes::place(hands, hand)));
            mover.push(to_player(mover.pose().position));
            while mover.is_moving() {
                mover.update(0.005);
                let place = mover.pose().position;
                assert!(clears_rim(place, RADIUS, HEIGHT), "{hands} {hand}: {place}");
            }
        }
    }

    #[test]
    fn chips_pass_above_the_cards() {
        // The nearest edges of the cards: the dealer's first one, and the fifth of the player.
        let dealer = layout::dealer_card(0).z + cards::LENGTH / 2.0;
        let player = layout::player_card(1, 0, 4).z - cards::LENGTH / 2.0;
        for payout in [0, 50, 100, 200] {
            for step in 0..150 {
                for (_, place) in after(payout, step as f32 * 0.01) {
                    if place.z - RADIUS < dealer || place.z + RADIUS > player {
                        // Five cards on top of each other are 3 mm high.
                        assert!(is_with_player(place) || place.y - HEIGHT / 2.0 > 0.003);
                    }
                }
            }
        }
    }
}
