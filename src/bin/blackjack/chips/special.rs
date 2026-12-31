//! The two special chips: gold for the all-in and purple for insurance. They lie ready on the
//! player's side, at the left edge, with a word on them. As a bet they show their amount.

use loadoutlab_engine::glam::{Vec2, Vec3};
use loadoutlab_engine::{Engine, Pose};

use super::motion::{self, Motion};
use super::settling::{self, Bet, SettledChip, into_the_tray};
use super::{GOLD, HEIGHT, LIFT, PURPLE, chip_entry, hits_chip};
use crate::chip_tray::Rows;
use crate::layout;

/// How a chip lies ready.
#[derive(Clone, Copy, PartialEq)]
pub enum Ready {
    /// Flat on the cloth.
    Flat,
    /// Under the mouse: slightly lifted, like the five betting chips.
    Hover,
    /// Chosen by the player, or offered by the game: upright, facing the player.
    Raised,
}

/// Where a special chip is.
#[derive(Clone, Copy, PartialEq)]
enum State {
    /// At its place on the player's side, or a new one on its way there.
    Ready(Ready),
    /// On the table as a bet, or on its way there.
    Placed,
    /// The bet is settled. The next round gets a new one.
    Gone,
}

/// The gold or the purple chip.
pub struct SpecialChip {
    /// `GOLD` or `PURPLE`: which places are its own.
    slot: usize,
    state: State,
    /// Where it is right now; it moves like the five betting chips.
    motion: Motion,
    /// The latest bet with it.
    amount: Option<u32>,
    /// Its way to the player or the dealer once the bet is settled, together with the chip the
    /// dealer pays with.
    settled: Vec<SettledChip>,
}

impl SpecialChip {
    /// The gold chip: all the money of the player on the oval.
    pub fn gold() -> SpecialChip {
        SpecialChip::new(GOLD)
    }

    /// The purple chip: the insurance, right of the oval.
    pub fn purple() -> SpecialChip {
        SpecialChip::new(PURPLE)
    }

    fn new(slot: usize) -> SpecialChip {
        SpecialChip {
            slot,
            state: State::Ready(Ready::Flat),
            motion: Motion::resting(slot, false),
            amount: None,
            settled: Vec::new(),
        }
    }

    /// How the chip should lie at its place now. Nothing happens while it is a bet.
    pub fn wait(&mut self, ready: Ready) {
        if matches!(self.state, State::Ready(_)) {
            self.state = State::Ready(ready);
        }
    }

    /// The player bets `amount` with it: it flies to its spot within `FLIGHT`.
    pub fn place(&mut self, amount: u32) {
        self.state = State::Placed;
        self.amount = Some(amount);
        // The flight starts right where the chip is.
        self.move_own(0.0, 1.0);
    }

    /// The amount of the bet while the chip lies on the table.
    pub fn bet(&self) -> Option<u32> {
        self.amount.filter(|_| self.state == State::Placed)
    }

    /// The bet is settled and `payout` comes back for it. A lost chip goes into the dealer's tray;
    /// otherwise it goes to the player, together with one for the winnings, after both have lain
    /// there for `rest` seconds.
    pub fn settle(&mut self, rows: &mut Rows, payout: u32, rest: f32) {
        let Some(amount) = self.bet() else {
            return;
        };
        let place = self.motion.end();
        let bet = Bet {
            color: self.slot,
            place: place.position,
            stakes: &[place],
            amount,
        };
        settling::settle(&mut self.settled, rows, &bet, payout, rest);
        self.state = State::Gone;
    }

    /// The settled bet and the chip the dealer paid with.
    pub fn settled(&self) -> &[SettledChip] {
        &self.settled
    }

    /// The table is cleared for the next round: a new chip slides in for one that is gone.
    pub fn refill(&mut self) {
        self.settled.clear();
        self.replace();
    }

    /// A new chip slides in for one that is gone.
    fn replace(&mut self) {
        if self.state == State::Gone {
            self.state = State::Ready(Ready::Flat);
            self.motion = Motion::away(self.slot);
        }
    }

    /// The player leaves the table: the dealer takes the bet of an unfinished round, and a new
    /// chip slides in.
    pub fn leave(&mut self, rows: &Rows) {
        if self.state == State::Placed {
            into_the_tray(&mut self.settled, rows, self.slot, &[self.motion.pose], 0.0);
            self.state = State::Gone;
        }
        self.replace();
    }

    /// Lets time pass. Only the ways over the table follow the `speed` of the game; choosing a
    /// chip always feels the same.
    pub fn update(&mut self, rows: &mut Rows, seconds: f32, speed: f32) {
        self.move_own(seconds, speed);
        settling::move_on(&mut self.settled, rows, seconds * speed);
        // Nothing clears the table after the player has left it.
        if matches!(self.state, State::Ready(_)) {
            self.settled.retain(|chip| chip.mover.is_moving());
        }
    }

    /// Moves the chip itself, without those that are settled.
    fn move_own(&mut self, seconds: f32, speed: f32) {
        let state = match self.state {
            State::Ready(Ready::Flat) => motion::State::Flat,
            State::Ready(Ready::Hover) => motion::State::Hover,
            State::Ready(Ready::Raised) => motion::State::Selected,
            State::Placed => motion::State::Placed,
            State::Gone => motion::State::Away,
        };
        let travels = self.state == State::Placed || self.motion.is_traveling();
        let own_speed = if travels { speed } else { 1.0 };
        self.motion.update(self.slot, state, seconds * own_speed);
    }

    /// Every chip goes straight to where it is going.
    pub fn finish(&mut self, rows: &mut Rows) {
        settling::finish(&mut self.settled, rows);
        self.update(rows, f32::INFINITY, 1.0);
    }

    /// True while a bet is on its way. The game doesn't wait for a chip that only lies ready.
    pub fn is_moving(&self) -> bool {
        self.state == State::Placed && self.motion.is_moving()
            || self.settled.iter().any(|chip| chip.mover.is_moving())
    }

    /// Everything to draw: each chip with its number among them, which it keeps on its whole way,
    /// and its amount. Without one it is no bet and shows its word.
    pub fn chips(&self) -> impl Iterator<Item = (usize, Option<u32>, Pose)> {
        let own = (self.state != State::Gone).then(|| (0, self.bet(), self.motion.pose));
        let settled = self.settled.iter().enumerate().filter_map(|(i, chip)| {
            let amount = chip.paid.or(self.amount);
            chip.pose().map(|pose| (i + 1, amount, pose))
        });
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
        let home = motion::home(self.slot);
        matches!(self.state, State::Ready(_))
            && (chip_entry(eye, floor, self.motion.pose).is_some()
                || hits_chip(ray(home.y), ray(home.y + HEIGHT + LIFT), home))
    }
}

#[cfg(test)]
mod tests {
    use super::super::settling::REST;
    use super::super::{FLIGHT, RADIUS};
    use super::*;
    use crate::cards;

    fn seen(chip: &SpecialChip) -> Vec<(Option<u32>, Vec3)> {
        chip.chips()
            .map(|(_, amount, pose)| (amount, pose.position))
            .collect()
    }

    /// Where a chip of this slot lies ready.
    fn home(slot: usize) -> Vec3 {
        motion::home(slot) + Vec3::Y * (HEIGHT / 2.0)
    }

    #[test]
    fn only_a_bet_shows_a_number() {
        let mut rows = Rows::new();
        let mut chip = SpecialChip::purple();
        assert_eq!(seen(&chip), [(None, home(PURPLE))]);
        chip.wait(Ready::Raised);
        chip.finish(&mut rows);
        let [(None, raised)] = seen(&chip)[..] else {
            panic!("the raised chip still shows its word");
        };
        assert!(raised.y > home(PURPLE).y + RADIUS / 2.0);
        // The player says no.
        chip.wait(Ready::Flat);
        chip.finish(&mut rows);
        assert_eq!(seen(&chip), [(None, home(PURPLE))]);
        chip.place(50);
        chip.finish(&mut rows);
        let spot = layout::INSURANCE + Vec3::Y * (HEIGHT / 2.0);
        assert_eq!(seen(&chip), [(Some(50), spot)]);
    }

    #[test]
    fn a_lost_chip_goes_into_the_tray_and_a_new_one_comes_from_the_player() {
        let mut rows = Rows::new();
        let mut chip = SpecialChip::gold();
        chip.wait(Ready::Raised);
        chip.finish(&mut rows);
        chip.place(1000);
        assert!(chip.is_moving());
        chip.finish(&mut rows);
        chip.settle(&mut rows, 0, REST);
        assert!(chip.is_moving() && chip.bet().is_none());
        chip.finish(&mut rows);
        // Now it is one of the chips in the tray.
        assert!(seen(&chip).is_empty());
        assert_eq!(rows.count(GOLD), Rows::new().count(GOLD) + 1);
        chip.refill();
        let [(None, new)] = seen(&chip)[..] else {
            panic!("a new chip without a number");
        };
        assert!(new.z > home(GOLD).z + 0.2);
        // The game doesn't wait for it.
        assert!(!chip.is_moving());
        chip.update(&mut rows, 1.0, 1.0);
        chip.update(&mut rows, 1.0, 1.0);
        assert_eq!(seen(&chip), [(None, home(GOLD))]);
    }

    #[test]
    fn a_win_goes_to_the_player_and_the_next_round_gets_a_new_chip() {
        let mut rows = Rows::new();
        let mut chip = SpecialChip::purple();
        chip.place(50);
        chip.settle(&mut rows, 150, REST);
        let amounts: Vec<_> = chip.chips().map(|chip| chip.1).collect();
        assert_eq!(amounts, [Some(50), Some(100)]);
        chip.finish(&mut rows);
        assert!(seen(&chip).iter().all(|(_, place)| place.z > 0.25));
        chip.refill();
        chip.finish(&mut rows);
        assert_eq!(seen(&chip), [(None, home(PURPLE))]);
    }

    #[test]
    fn half_of_a_surrendered_all_in_comes_back() {
        let mut rows = Rows::new();
        let mut chip = SpecialChip::gold();
        chip.place(1000);
        chip.settle(&mut rows, 500, REST);
        chip.finish(&mut rows);
        let [(Some(500), half)] = seen(&chip)[..] else {
            panic!("half of the bet, and the lost chip is in the tray");
        };
        assert!(half.z > 0.25);
        // One chip came out and one went in.
        assert_eq!(rows, Rows::new());
    }

    #[test]
    fn leaving_the_table_takes_the_bet_and_brings_a_new_chip() {
        let mut rows = Rows::new();
        let mut chip = SpecialChip::gold();
        chip.place(1000);
        chip.finish(&mut rows);
        chip.leave(&rows);
        assert_eq!(chip.chips().count(), 2);
        for _ in 0..200 {
            chip.update(&mut rows, 0.02, 1.0);
        }
        assert_eq!(seen(&chip), [(None, home(GOLD))]);
        // Without a bet nothing changes.
        chip.leave(&rows);
        assert_eq!(seen(&chip), [(None, home(GOLD))]);
    }

    #[test]
    fn only_the_ways_over_the_table_follow_the_speed() {
        let mut rows = Rows::new();
        let mut raised = |speed| {
            let mut chip = SpecialChip::gold();
            chip.wait(Ready::Raised);
            chip.update(&mut rows, 0.1, speed);
            seen(&chip)
        };
        assert_eq!(raised(1.0), raised(3.0));
        let mut chip = SpecialChip::gold();
        chip.place(1000);
        chip.update(&mut rows, FLIGHT * 0.6, 2.0);
        assert!(!chip.is_moving());
    }

    #[test]
    fn the_mouse_finds_a_chip_only_while_it_lies_ready() {
        let mut rows = Rows::new();
        let eye = layout::CAMERA_EYE;
        let floor = |point: Vec3| eye + (point - eye) * (eye.y / (eye.y - point.y));
        let mut chip = SpecialChip::gold();
        assert!(chip.is_hit(floor(home(GOLD))));
        assert!(!chip.is_hit(floor(home(PURPLE))));
        chip.wait(Ready::Raised);
        chip.finish(&mut rows);
        // The raised chip and the place below it.
        assert!(chip.is_hit(floor(chip.motion.pose.position)));
        assert!(chip.is_hit(floor(home(GOLD))));
        chip.place(1000);
        assert!(!chip.is_hit(floor(home(GOLD))));
    }

    #[test]
    fn the_chips_lie_clear_of_each_other_and_of_four_hands() {
        assert!(home(GOLD).distance(home(PURPLE)) > 2.0 * RADIUS + 0.005);
        // The card farthest to the left on the player's side.
        let card = layout::player_card(4, 0, 0);
        for slot in [GOLD, PURPLE] {
            let right = home(slot).x + RADIUS;
            assert!(right + 0.005 < card.x - cards::WIDTH / 2.0);
        }
    }

    #[test]
    fn the_insurance_never_touches_the_bet_the_oval_or_the_cards() {
        let mut rows = Rows::new();
        let bet = layout::bet_place(1, 0) + Vec3::Y * (HEIGHT / 2.0);
        let cards_beside = [
            layout::dealer_card(0),
            layout::dealer_card(1),
            layout::player_card(1, 0, 0),
            layout::player_card(1, 0, 1),
        ];
        let edge = layout::BETTING_SPOT.x + layout::BETTING_WIDTH / 2.0;
        assert!(layout::INSURANCE.x - RADIUS > edge);
        // To the table, lost and away, and to the table and won.
        for payout in [0, 150] {
            let mut chip = SpecialChip::purple();
            chip.wait(Ready::Raised);
            chip.finish(&mut rows);
            chip.place(50);
            for step in 0..200 {
                if step == 50 {
                    chip.settle(&mut rows, payout, REST);
                }
                for (.., pose) in chip.chips() {
                    let place = pose.position;
                    // The lowest point of a chip that isn't flat yet.
                    let up = pose.rotation * Vec3::Y;
                    let low = place.y - RADIUS * up.x.hypot(up.z) - HEIGHT / 2.0 * up.y.abs();
                    let away = place - bet;
                    let apart = away.x.hypot(away.z) > 2.0 * RADIUS || low > bet.y + HEIGHT / 2.0;
                    assert!(apart, "through the bet at {place}");
                    for card in cards_beside {
                        let over_card = (place.x - card.x).abs() < cards::WIDTH / 2.0 + RADIUS
                            && (place.z - card.z).abs() < cards::LENGTH / 2.0 + RADIUS;
                        assert!(!over_card || low > 0.002, "through a card at {place}");
                    }
                }
                chip.update(&mut rows, 0.01, 1.0);
            }
        }
    }
}
