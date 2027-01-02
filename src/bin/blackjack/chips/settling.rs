//! The chips at the end of a round: the dealer pays, takes the bet or gives it back.

use loadoutlab_engine::glam::Vec3;
use loadoutlab_engine::{Move, Mover, Pose};

use crate::chip_tray::{Rows, way_in, way_out};
use crate::layout;

/// Seconds for a chip to come out of the tray and fly to its place beside the bet.
const PAY: f32 = 0.60;
/// Seconds the bet and the dealer's chip lie there together.
pub const REST: f32 = 0.15;
/// Seconds for a chip to slide to the player.
const COLLECT: f32 = 0.50;
/// Seconds for a lost bet to fly into the tray.
const LOSE: f32 = 0.60;
/// Seconds between two chips that go into the same row, so they never touch on their way.
const NEXT_CHIP: f32 = 0.12;
/// Seconds until every chip of a lost hand stands in the tray.
pub const ALL_IN_TRAY: f32 = LOSE + NEXT_CHIP;
/// Seconds for a chip to slide the last bit up to its row.
const SLIDE: f32 = 0.08;
/// From the bet to the dealer's chip: the chips are 40 mm wide, so 5 mm stay free.
const BESIDE: Vec3 = Vec3::new(0.045, 0.0, 0.0);
/// How much higher a chip is halfway to the player, in meters, so it passes above the cards.
pub(super) const ARC: f32 = 0.020;

/// Where a settled chip goes.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Goal {
    /// To the player, out of the picture.
    Player,
    /// Into the row of this color in the dealer's tray.
    Tray(usize),
    /// It stands there now and is one of the row, so nothing of its own is left to draw.
    InTray,
}

/// A chip of a settled hand on its way.
pub struct SettledChip {
    /// What the dealer pays with it. None is the bet itself, which keeps its value.
    pub paid: Option<u32>,
    /// Where it is, and the ways it still has to go.
    pub mover: Mover,
    goal: Goal,
}

impl SettledChip {
    /// Where it is, until it is one of the chips in the tray.
    pub fn pose(&self) -> Option<Pose> {
        (self.goal != Goal::InTray).then(|| self.mover.pose())
    }
}

/// A bet that is settled now.
pub struct Bet<'a> {
    /// The color of its chips, and so the row of the tray they belong to.
    pub color: usize,
    /// Its middle.
    pub place: Vec3,
    /// Where its chips lie.
    pub stakes: &'a [Pose],
    /// What all of them are worth together.
    pub amount: u32,
}

/// Where the player takes and hands out the chip for `place`: beyond the leather rim, below the
/// lower edge of the picture. The chips of a doubled bet stay one behind the other on the
/// whole way.
pub(super) fn at_player(place: Vec3) -> Pose {
    let way = layout::PLAYER_SIDE - layout::BETTING_SPOT.z;
    Pose::at(place + Vec3::new(0.0, layout::OVER_RIM, way))
}

/// The way from `place` to the player.
fn to_player(place: Vec3) -> Move {
    Move::to(at_player(place), COLLECT).lifted(ARC)
}

/// The dealer settles `bet`: `payout` is what comes back for it. Its chips join `chips`. What the
/// dealer pays comes out of its row and lies beside the bet for `rest` seconds.
pub fn settle(chips: &mut Vec<SettledChip>, rows: &mut Rows, bet: &Bet, payout: u32, rest: f32) {
    // The dealer adds the winnings to the bet. On a surrender half the bet comes back.
    let paid = if payout > bet.amount {
        payout - bet.amount
    } else if payout < bet.amount {
        payout
    } else {
        0
    };
    // First the dealer pays, then the bet leaves, too.
    let wait = if paid > 0 { PAY + rest } else { 0.0 };
    let from_tray = (paid > 0).then(|| rows.take(bet.color));

    if payout < bet.amount {
        into_the_tray(chips, rows, bet.color, bet.stakes, wait);
    } else {
        for &pose in bet.stakes {
            let mut mover = Mover::new(pose);
            mover.push(Move::to(pose, wait));
            mover.push(to_player(pose.position));
            chips.push(SettledChip {
                paid: None,
                mover,
                goal: Goal::Player,
            });
        }
    }

    if let Some(start) = from_tray {
        let beside = Pose::at(bet.place + BESIDE);
        let mut mover = Mover::new(start);
        mover.push(Move::to(beside, PAY).through(way_out(start, beside)));
        mover.push(Move::to(beside, rest));
        mover.push(to_player(beside.position));
        chips.push(SettledChip {
            paid: Some(paid),
            mover,
            goal: Goal::Player,
        });
    }
}

/// The dealer takes the bets at `stakes` after `wait` seconds and puts them into the row of their
/// `color`, one after the other.
pub fn into_the_tray(
    chips: &mut Vec<SettledChip>,
    rows: &Rows,
    color: usize,
    stakes: &[Pose],
    wait: f32,
) {
    for (number, &pose) in stakes.iter().enumerate() {
        let coming = chips.iter().filter(|chip| chip.goal == Goal::Tray(color));
        let place = rows.landing(color, coming.count());
        let mut mover = Mover::new(pose);
        mover.push(Move::to(pose, wait + NEXT_CHIP * number as f32));
        mover.push(Move::to(place, LOSE).through(way_in(pose, place)));
        chips.push(SettledChip {
            paid: None,
            mover,
            goal: Goal::Tray(color),
        });
    }
}

/// Lets time pass. A chip that has arrived in the tray becomes one of its row.
pub fn move_on(chips: &mut [SettledChip], rows: &mut Rows, seconds: f32) {
    for chip in chips {
        chip.mover.update(seconds);
        let Goal::Tray(color) = chip.goal else {
            continue;
        };
        if chip.mover.is_moving() {
            continue;
        }
        let front = rows.front(color);
        if chip.mover.pose() == front {
            rows.add(color);
            chip.goal = Goal::InTray;
        } else {
            // The row is full, or it got shorter meanwhile.
            chip.mover.push(Move::to(front, SLIDE));
        }
    }
}

/// Every chip is where it is going at once.
pub fn finish(chips: &mut [SettledChip], rows: &mut Rows) {
    for chip in chips {
        chip.mover.finish();
        if let Goal::Tray(color) = chip.goal {
            rows.add(color);
            chip.goal = Goal::InTray;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cards;
    use crate::chips::{GOLD, HEIGHT, PURPLE, RADIUS, amounts, stakes};
    use crate::dealing_shoe::{hits_the_holder, hits_the_shoe};
    use crate::furniture::clears_rim;
    use crate::{chip_tray, dealer, sign};
    use blackjack::payout::{Outcome, payout};
    use loadoutlab_engine::glam::Vec2;

    const GREEN: usize = 2;

    /// Every hand of every split: how many hands there are, and which one it is.
    fn all_hands() -> impl Iterator<Item = (usize, usize)> {
        (1..=4).flat_map(|hands| (0..hands).map(move |hand| (hands, hand)))
    }

    /// The two chips of a doubled bet around this place.
    fn pair(middle: Vec3) -> [Pose; 2] {
        [-0.021, 0.021].map(|z| Pose::at(middle + Vec3::Z * z))
    }

    /// Settles a bet of 100 with these chips.
    fn settled(rows: &mut Rows, color: usize, stakes: &[Pose], payout: u32) -> Vec<SettledChip> {
        let middle = stakes.iter().map(|pose| pose.position).sum::<Vec3>();
        let bet = Bet {
            color,
            place: middle / stakes.len() as f32,
            stakes,
            amount: 100,
        };
        let mut chips = Vec::new();
        settle(&mut chips, rows, &bet, payout, REST);
        chips
    }

    /// The chips of one green chip with a bet of 100, after `seconds`; none for one in the tray.
    fn after(payout: u32, seconds: f32) -> Vec<(Option<u32>, Option<Vec3>)> {
        let mut rows = Rows::new();
        let stakes = [Pose::at(stakes::place(1, 0))];
        let mut chips = settled(&mut rows, GREEN, &stakes, payout);
        move_on(&mut chips, &mut rows, seconds);
        let place = |chip: &SettledChip| chip.pose().map(|pose| pose.position);
        chips.iter().map(|chip| (chip.paid, place(chip))).collect()
    }

    fn is_with_player(place: Vec3) -> bool {
        place.z > 0.25
    }

    #[test]
    fn a_win_lies_beside_the_bet_before_both_go_to_the_player() {
        for (payout, winnings) in [(200, 100), (250, 150)] {
            let [(None, Some(bet)), (Some(paid), Some(added))] =
                after(payout, PAY + REST / 2.0)[..]
            else {
                panic!("a win needs the bet and one chip from the dealer");
            };
            assert_eq!(paid, winnings);
            assert!((added - bet).distance(BESIDE) < 1e-6);
            let end = after(payout, 2.0);
            assert!(end.iter().all(|chip| is_with_player(chip.1.unwrap())));
        }
    }

    #[test]
    fn a_surrender_takes_the_bet_and_gives_half_of_it_back() {
        // Half of it lies beside the bet, before the bet leaves.
        let both = after(50, PAY + REST / 2.0);
        assert!(both.iter().all(|chip| chip.1.unwrap().y < HEIGHT));
        let [(None, None), (Some(50), Some(back))] = after(50, 2.0)[..] else {
            panic!("a surrender needs the bet and half of it");
        };
        assert!(is_with_player(back));
    }

    #[test]
    fn only_the_bet_moves_on_a_loss_or_a_push() {
        let [(None, None)] = after(0, 2.0)[..] else {
            panic!("a lost bet ends in the tray");
        };
        let [(None, Some(back))] = after(100, 2.0)[..] else {
            panic!("the dealer pays nothing for a push");
        };
        assert!(is_with_player(back));
    }

    #[test]
    fn the_rows_change_with_the_chips() {
        let bet = [Pose::at(stakes::place(1, 0))];
        let doubled = pair(stakes::place(1, 0));
        let cases: [(&[Pose], u32, usize, usize); 5] = [
            // What comes back, how many chips the row has at once and at the end, of 12.
            (&bet, 0, 12, 13),
            (&bet, 100, 12, 12),
            (&bet, 200, 11, 11),
            (&bet, 50, 11, 12),
            (&doubled, 0, 12, 14),
        ];
        for (stakes, payout, at_once, at_the_end) in cases {
            for skipped in [false, true] {
                let mut rows = Rows::all(12);
                let mut chips = settled(&mut rows, GREEN, stakes, payout);
                assert_eq!(rows.count(GREEN), at_once);
                if skipped {
                    finish(&mut chips, &mut rows);
                } else {
                    (0..250).for_each(|_| move_on(&mut chips, &mut rows, 0.01));
                }
                assert!(chips.iter().all(|chip| !chip.mover.is_moving()));
                assert_eq!(rows.count(GREEN), at_the_end, "{payout}, {skipped}");
                // A chip counts only once, however often time passes.
                move_on(&mut chips, &mut rows, 1.0);
                finish(&mut chips, &mut rows);
                assert_eq!(rows.count(GREEN), at_the_end);
            }
        }
    }

    #[test]
    fn a_full_row_swallows_the_chips_one_after_the_other() {
        let mut rows = Rows::all(24);
        let mut chips = settled(&mut rows, GREEN, &pair(stakes::place(1, 0)), 0);
        let mut seen = Vec::new();
        for _ in 0..200 {
            move_on(&mut chips, &mut rows, 0.01);
            assert_eq!(rows.count(GREEN), 24);
            seen.push(chips.iter().filter(|chip| chip.pose().is_some()).count());
        }
        seen.dedup();
        assert_eq!(seen, [2, 1, 0]);
    }

    #[test]
    fn a_chip_slides_up_to_a_row_that_got_shorter() {
        let mut rows = Rows::all(12);
        let mut chips = settled(&mut rows, GREEN, &[Pose::at(stakes::place(1, 0))], 0);
        move_on(&mut chips, &mut rows, LOSE / 2.0);
        rows.take(GREEN);
        move_on(&mut chips, &mut rows, LOSE / 2.0);
        // Here is a gap, so it isn't one of the row yet.
        assert!(chips[0].mover.is_moving() && rows.count(GREEN) == 11);
        move_on(&mut chips, &mut rows, SLIDE);
        assert!(chips[0].pose().is_none() && rows.count(GREEN) == 12);
    }

    #[test]
    fn a_double_goes_to_the_player_as_a_pair() {
        let doubled = pair(stakes::place(2, 1));
        for payout in [100, 200] {
            let mut rows = Rows::new();
            let mut chips = settled(&mut rows, GREEN, &doubled, payout);
            for _ in 0..200 {
                move_on(&mut chips, &mut rows, 0.01);
                let [back, front] = [0, 1].map(|i| chips[i].mover.pose().position);
                // Less than a chip's width would push one through the other.
                assert!(front.distance(back) > 2.0 * RADIUS);
            }
        }
    }

    #[test]
    fn every_payout_has_its_number() {
        let known: Vec<u32> = amounts().collect();
        for amount in (1..=10).flat_map(blackjack::table::bets) {
            let results = [
                (amount, Outcome::Win),
                (amount, Outcome::Blackjack),
                (amount, Outcome::Surrender),
                (amount * 2, Outcome::Win),
            ];
            for (amount, outcome) in results {
                let place = stakes::place(1, 0);
                let bet = Bet {
                    color: GREEN,
                    place,
                    stakes: &[Pose::at(place)],
                    amount,
                };
                let mut chips = Vec::new();
                let back = payout(outcome, amount);
                settle(&mut chips, &mut Rows::new(), &bet, back, REST);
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
    fn chips_of_the_player_go_beyond_the_edge_of_the_picture() {
        for (hands, hand) in all_hands() {
            for offset in [-0.021, 0.0, 0.021] {
                let place = stakes::place(hands, hand) + Vec3::Z * offset;
                let far = at_player(place).position - Vec3::Z * RADIUS;
                assert!(height_in_picture(far + Vec3::Y * HEIGHT / 2.0) < -1.0);
            }
        }
    }

    /// Points all over a chip: on both faces, at the edge, halfway and in the middle.
    fn points(chip: Pose) -> impl Iterator<Item = Vec3> {
        let rings = [(RADIUS, 16_u8), (RADIUS / 2.0, 8), (0.0, 1)];
        rings.into_iter().flat_map(move |(radius, count)| {
            (0..count).flat_map(move |number| {
                let angle = std::f32::consts::TAU * f32::from(number) / f32::from(count);
                let way = Vec2::from_angle(angle) * radius;
                [-HEIGHT / 2.0, HEIGHT / 2.0]
                    .map(|y| chip.position + chip.rotation * Vec3::new(way.x, y, way.y))
            })
        })
    }

    /// True when one chip is in the other. Chips that only touch are fine.
    fn overlap(one: Pose, other: Pose) -> bool {
        points(one).any(|point| {
            let place = other.rotation.inverse() * (point - other.position);
            let gap = 1e-4;
            place.y.abs() < HEIGHT / 2.0 - gap
                && Vec2::new(place.x, place.z).length() < RADIUS - gap
        })
    }

    /// What this point of a chip is in, if it isn't free.
    fn obstacle(point: Vec3, rows: &Rows) -> Option<&'static str> {
        // Behind the edge of the dealer's first card may lie up to twelve cards.
        let before_tray = layout::CHIP_TRAY.z..layout::dealer_card(0).z + cards::LENGTH / 2.0;
        let over_cards =
            before_tray.contains(&point.z) && (-0.05..0.27).contains(&point.x) && point.y < 0.0065;
        let in_sign = sign::room_above(point, Vec2::ZERO).is_some_and(|room| room < 0.0);
        [
            (point.y < 0.0, "table"),
            (over_cards, "cards"),
            (in_sign, "sign"),
            (hits_the_shoe(point), "shoe"),
            (hits_the_holder(point), "holder"),
            (dealer::hits_a_hand(point), "hand of the dealer"),
            (chip_tray::is_inside(point, rows), "tray"),
        ]
        .into_iter()
        .find_map(|(hit, name)| hit.then_some(name))
    }

    /// Plays everything to its end. No chip may be in anything else, or in another one.
    fn check_the_ways(mut chips: Vec<SettledChip>, mut rows: Rows) {
        while chips.iter().any(|chip| chip.mover.is_moving()) {
            move_on(&mut chips, &mut rows, 0.02);
            let poses: Vec<Pose> = chips.iter().filter_map(SettledChip::pose).collect();
            for (number, &pose) in poses.iter().enumerate() {
                let place = pose.position;
                // Where the way to the player begins is the matter of another test.
                if place.z < layout::BETTING_SPOT.z + 0.03 {
                    let hit = points(pose).find_map(|point| obstacle(point, &rows));
                    assert_eq!(hit, None, "{place}");
                }
                for &other in &poses[..number] {
                    assert!(!overlap(pose, other), "{place} and {}", other.position);
                }
            }
        }
    }

    #[test]
    fn chips_touch_nothing_on_their_way_from_and_to_the_tray() {
        // With 22 both chips of a double still find room; a full row has a test of its own.
        for count in [5, 14, 22] {
            for (hands, hand) in all_hands() {
                let middle = stakes::place(hands, hand);
                for color in 0..GOLD {
                    for payout in [0, 50, 200] {
                        for stakes in [&[Pose::at(middle)][..], &pair(middle)] {
                            let mut rows = Rows::all(count);
                            let chips = settled(&mut rows, color, stakes, payout);
                            check_the_ways(chips, rows);
                        }
                    }
                }
            }
            // The gold chip is always a single hand, and the purple one lies beside the oval.
            let insurance = layout::INSURANCE.with_y(stakes::place(1, 0).y);
            for (color, place) in [(GOLD, stakes::place(1, 0)), (PURPLE, insurance)] {
                for payout in [0, 50, 200] {
                    let mut rows = Rows::all(count);
                    let chips = settled(&mut rows, color, &[Pose::at(place)], payout);
                    check_the_ways(chips, rows);
                }
            }
        }
    }

    #[test]
    fn all_bets_of_a_left_round_go_into_the_tray_without_touching() {
        for hands in 1..=4 {
            let bets = (0..hands).flat_map(|hand| pair(stakes::place(hands, hand)));
            let bets: Vec<Pose> = bets.collect();
            for color in 0..GOLD {
                let rows = Rows::all(9);
                let mut chips = Vec::new();
                into_the_tray(&mut chips, &rows, color, &bets, 0.0);
                assert_eq!(chips.len(), 2 * hands);
                check_the_ways(chips, rows);
            }
        }
    }

    #[test]
    fn chips_on_their_way_to_the_player_clear_the_rim() {
        for (hands, hand) in all_hands() {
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
    fn chips_pass_above_the_cards_of_the_player() {
        // The nearest edge of the cards: the fifth one.
        let player = layout::player_card(1, 0, 4).z - cards::LENGTH / 2.0;
        for payout in [50, 100, 200] {
            for step in 0..200 {
                for place in after(payout, step as f32 * 0.01)
                    .into_iter()
                    .filter_map(|c| c.1)
                {
                    if place.z + RADIUS > player {
                        // Five cards on top of each other are 3 mm high.
                        assert!(is_with_player(place) || place.y - HEIGHT / 2.0 > 0.003);
                    }
                }
            }
        }
    }
}
