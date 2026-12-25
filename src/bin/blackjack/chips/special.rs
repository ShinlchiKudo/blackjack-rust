//! The two special chips: gold for the all-in and purple for insurance. They always lie ready
//! at the dealer, without a number. The dealer puts one on the table when the player bets it.

use std::f32::consts::PI;

use loadoutlab_engine::glam::{Quat, Vec2, Vec3};
use loadoutlab_engine::{Engine, Move, Mover, Pose};

use super::settling::{ARC, LOSE, SettledChip, at_dealer, pay};
use super::{FLIGHT, HEIGHT, LIFT, RADIUS, chip_entry, hits_chip};
use crate::layout;

/// How far an offered chip leans towards the player, so its number can be read.
const LEAN: f32 = PI / 6.0;
/// The space between the cloth and the lowest point of an offered chip, in meters.
const CLEARANCE: f32 = 0.003;
/// Seconds to rise or to sink back.
const RISE: f32 = 0.15;
/// Seconds for a new chip to come from the dealer after a win.
const ARRIVE: f32 = 0.45;

/// How a chip lies ready at the dealer.
#[derive(Clone, Copy, PartialEq)]
pub enum Ready {
    /// Flat on the cloth, without a number.
    Flat,
    /// Under the mouse: slightly lifted, like the five betting chips.
    Hover,
    /// The game asks whether the player wants it: raised, with this number on it.
    Offered(u32),
}

/// Where a special chip is.
#[derive(Clone, Copy, PartialEq)]
enum State {
    /// At its place at the dealer, or a new one on its way there.
    Ready(Ready),
    /// On the table as a bet, or on its way there.
    Placed,
    /// Lost, on its way back to the dealer.
    Lost,
    /// The player has it. The next round gets a new one.
    Gone,
}

/// The gold or the purple chip.
pub struct SpecialChip {
    /// Where it lies ready.
    home: Vec3,
    /// Where it lies as a bet.
    spot: Vec3,
    state: State,
    /// The number on it, if it has one.
    amount: Option<u32>,
    /// Where it is, and the ways it still has to go.
    mover: Mover,
    /// What goes to the player once the bet is settled.
    settled: Vec<SettledChip>,
}

impl SpecialChip {
    /// The gold chip: all chips of the player on the oval.
    pub fn gold() -> SpecialChip {
        SpecialChip::new(layout::GOLD_CHIP, layout::bet_place(1, 0))
    }

    /// The purple chip: the insurance, right of the oval.
    pub fn purple() -> SpecialChip {
        SpecialChip::new(layout::PURPLE_CHIP, layout::INSURANCE)
    }

    fn new(home: Vec3, spot: Vec3) -> SpecialChip {
        let middle = Vec3::Y * (HEIGHT / 2.0);
        SpecialChip {
            home: home + middle,
            spot: spot + middle,
            state: State::Ready(Ready::Flat),
            amount: None,
            mover: Mover::new(Pose::at(home + middle)),
            settled: Vec::new(),
        }
    }

    /// How the chip should lie at the dealer now. Nothing happens while it is a bet.
    pub fn wait(&mut self, ready: Ready) {
        let State::Ready(now) = self.state else {
            return;
        };
        // The mouse doesn't hurry a new chip that is still on its way.
        let arriving = now == Ready::Flat && self.mover.is_moving();
        if ready == now || ready == Ready::Hover && arriving {
            return;
        }
        self.state = State::Ready(ready);
        self.amount = match ready {
            Ready::Offered(amount) => Some(amount),
            Ready::Flat | Ready::Hover => None,
        };
        self.go(Move::to(self.ready_pose(ready), RISE));
    }

    /// The player bets `amount` with it: the dealer puts it on the table within `FLIGHT`.
    pub fn place(&mut self, amount: u32) {
        self.state = State::Placed;
        self.amount = Some(amount);
        self.go(Move::to(Pose::at(self.spot), FLIGHT).lifted(ARC));
    }

    /// The amount of the bet while the chip lies on the table.
    pub fn bet(&self) -> Option<u32> {
        self.amount.filter(|_| self.state == State::Placed)
    }

    /// The bet is settled and `payout` comes back for it. A lost chip returns to its place at
    /// the dealer; otherwise it goes to the player, together with one for the winnings.
    pub fn settle(&mut self, payout: u32) {
        let Some(bet) = self.bet() else {
            return;
        };
        let lost = payout < bet;
        // On a surrender the bet is lost, too, but half of it comes back as a new chip.
        let own = [self.mover.end()];
        let stakes = if lost { &[] } else { &own[..] };
        self.settled = pay(self.spot, stakes, 0.0, bet, payout);
        if lost {
            self.state = State::Lost;
            self.go(Move::to(Pose::at(self.home), LOSE).lifted(ARC));
        } else {
            self.state = State::Gone;
        }
    }

    /// The table is cleared for the next round: if the player has the chip, a new one comes.
    pub fn refill(&mut self) {
        self.settled.clear();
        if self.state == State::Gone {
            self.lie_ready();
            self.mover = Mover::new(at_dealer(self.home));
            self.mover.push(Move::to(Pose::at(self.home), ARRIVE));
        }
    }

    /// Lets time pass.
    pub fn update(&mut self, seconds: f32) {
        self.mover.update(seconds);
        for chip in &mut self.settled {
            chip.mover.update(seconds);
        }
        self.arrive();
    }

    /// Every chip goes straight to where it is going.
    pub fn finish(&mut self) {
        self.mover.finish();
        for chip in &mut self.settled {
            chip.mover.finish();
        }
        self.arrive();
    }

    /// True while a bet is on its way. The game doesn't wait for a chip that only lies ready.
    pub fn is_moving(&self) -> bool {
        matches!(self.state, State::Placed | State::Lost) && self.mover.is_moving()
            || self.settled.iter().any(|chip| chip.mover.is_moving())
    }

    /// Everything to draw: each chip with its number.
    pub fn chips(&self) -> impl Iterator<Item = (Option<u32>, Pose)> {
        let own = (self.state != State::Gone).then(|| (self.amount, self.mover.pose()));
        let settled = self
            .settled
            .iter()
            .map(|chip| (chip.paid.or(self.amount), chip.mover.pose()));
        own.into_iter().chain(settled)
    }

    /// True when the chip lies ready at this point of the screen and no label covers it.
    pub fn is_at(&self, engine: &Engine, point: Vec2) -> bool {
        engine.label_at(point).is_none()
            && engine
                .point_at_height(point, 0.0)
                .is_some_and(|floor| self.is_hit(floor))
    }

    /// The same for the point where the look of the player meets the table.
    fn is_hit(&self, floor: Vec3) -> bool {
        // Its place counts as well, so a raised chip doesn't sink away from the mouse.
        let eye = layout::CAMERA_EYE;
        let ray = |y| floor.lerp(eye, y / eye.y);
        let low = self.home.y - HEIGHT / 2.0;
        matches!(self.state, State::Ready(_))
            && (chip_entry(eye, floor, self.mover.pose()).is_some()
                || hits_chip(ray(low), ray(low + HEIGHT + LIFT), self.home))
    }

    /// Replaces the ways the chip still had to go.
    fn go(&mut self, way: Move) {
        self.mover = Mover::new(self.mover.pose());
        self.mover.push(way);
    }

    /// A lost chip that is back at the dealer lies ready again.
    fn arrive(&mut self) {
        if self.state == State::Lost && !self.mover.is_moving() {
            self.lie_ready();
        }
    }

    fn lie_ready(&mut self) {
        self.state = State::Ready(Ready::Flat);
        self.amount = None;
    }

    fn ready_pose(&self, ready: Ready) -> Pose {
        match ready {
            Ready::Flat => Pose::at(self.home),
            Ready::Hover => Pose::at(self.home + Vec3::Y * LIFT),
            Ready::Offered(_) => {
                let height = CLEARANCE + RADIUS * LEAN.sin();
                Pose::at(self.home + Vec3::Y * height).turned(Quat::from_rotation_x(LEAN))
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cards;

    fn seen(chip: &SpecialChip) -> Vec<(Option<u32>, Vec3)> {
        chip.chips()
            .map(|(amount, pose)| (amount, pose.position))
            .collect()
    }

    #[test]
    fn only_an_offered_chip_has_a_number() {
        let mut chip = SpecialChip::purple();
        let flat = seen(&chip);
        assert_eq!(flat, [(None, chip.home)]);
        chip.wait(Ready::Offered(50));
        chip.finish();
        let [(Some(50), raised)] = seen(&chip)[..] else {
            panic!("the offered chip shows the price");
        };
        assert!(raised.y > chip.home.y);
        // The player says no.
        chip.wait(Ready::Flat);
        chip.finish();
        assert_eq!(seen(&chip), flat);
    }

    #[test]
    fn a_lost_chip_lies_ready_again() {
        let mut chip = SpecialChip::gold();
        chip.place(1000);
        chip.finish();
        assert_eq!(seen(&chip), [(Some(1000), chip.spot)]);
        chip.settle(0);
        assert!(chip.is_moving());
        chip.update(LOSE);
        assert!(!chip.is_moving());
        assert_eq!(seen(&chip), [(None, chip.home)]);
        chip.refill();
        assert_eq!(seen(&chip), [(None, chip.home)]);
    }

    #[test]
    fn a_win_goes_to_the_player_and_the_next_round_gets_a_new_chip() {
        let mut chip = SpecialChip::purple();
        chip.place(50);
        chip.settle(150);
        let amounts: Vec<_> = chip.chips().map(|chip| chip.0).collect();
        assert_eq!(amounts, [Some(50), Some(100)]);
        chip.finish();
        assert!(seen(&chip).iter().all(|(_, place)| place.z > 0.25));
        chip.refill();
        // It comes from the dealer, and the game doesn't wait for it.
        assert_eq!(seen(&chip), [(None, at_dealer(chip.home).position)]);
        assert!(!chip.is_moving());
        chip.update(ARRIVE);
        assert_eq!(seen(&chip), [(None, chip.home)]);
    }

    #[test]
    fn half_of_a_surrendered_all_in_comes_back() {
        let mut chip = SpecialChip::gold();
        chip.place(1000);
        chip.settle(500);
        chip.finish();
        let [(None, own), (Some(500), half)] = seen(&chip)[..] else {
            panic!("the lost chip and half of the bet");
        };
        assert_eq!(own, chip.home);
        assert!(half.z > 0.25);
    }

    #[test]
    fn the_mouse_finds_a_chip_only_while_it_lies_ready() {
        let eye = layout::CAMERA_EYE;
        let floor = |point: Vec3| eye + (point - eye) * (eye.y / (eye.y - point.y));
        let mut chip = SpecialChip::gold();
        assert!(chip.is_hit(floor(chip.home)));
        assert!(!chip.is_hit(floor(SpecialChip::purple().home)));
        chip.wait(Ready::Offered(1000));
        chip.finish();
        assert!(chip.is_hit(floor(chip.mover.pose().position)));
        chip.place(1000);
        assert!(!chip.is_hit(floor(chip.home)));
    }

    #[test]
    fn the_insurance_never_touches_the_bet_the_oval_or_the_cards() {
        let bet = layout::bet_place(1, 0) + Vec3::Y * (HEIGHT / 2.0);
        let card = layout::dealer_card(0);
        let edge = layout::BETTING_SPOT.x + layout::BETTING_WIDTH / 2.0;
        let mut chip = SpecialChip::purple();
        assert!(chip.spot.x - RADIUS > edge);
        // To the table, lost and back, and to the table and won.
        for payout in [0, 150] {
            chip.place(50);
            for step in 0..200 {
                if step == 50 {
                    chip.settle(payout);
                }
                for (_, place) in seen(&chip) {
                    let away = place - bet;
                    let apart = away.x.hypot(away.z) > 2.0 * RADIUS || away.y > HEIGHT;
                    assert!(apart, "through the bet at {place}");
                    let over_card = (place.x - card.x).abs() < cards::WIDTH / 2.0 + RADIUS
                        && (place.z - card.z).abs() < cards::LENGTH / 2.0 + RADIUS;
                    assert!(!over_card || place.y - HEIGHT / 2.0 > 0.003);
                }
                chip.update(0.01);
            }
        }
    }
}
