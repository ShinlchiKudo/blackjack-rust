//! The shuffling: all cards come together in the middle of the table, fall into each other, get the
//! cut card and go back into the shoe.
//!
//! The rules have shuffled long before; this only shows it. The cards move in small packets, and
//! where each one is depends on nothing but the time. When the used cards go back without being
//! shuffled, only the last part is played.

use loadoutlab_engine::glam::{Mat4, Quat, Vec3};
use loadoutlab_engine::{Pose, ease_in_out};

use crate::cards::WIDTH;
use crate::dealing_shoe::{self, CARD, CUT_CARD, CUT_CARD_OUT, Stock};
use crate::layout;

const PACKET: usize = 4;            // So many cards always stay together.
const ROUNDS: usize = 2;            // How often the two halves fall into each other.

// How long every part takes, in seconds. All of it together is about four seconds.
const GATHER: f32 = 0.8;            // Both piles come to the middle,
const LATER: f32 = 0.15;            // the one from the shoe a bit later, because it lands on top.
const LIFT: f32 = 0.3;              // The two halves go up,
const DROP: f32 = 0.5;              // fall down packet by packet,
const FALL: f32 = 0.14;             // each one so long,
const PUSH: f32 = 0.2;              // and are pushed together.
const CUT: f32 = 0.45;              // The cut card goes in,
const HOME: f32 = 0.95;             // and everything goes back into the shoe.
const MIXING: f32 = GATHER + ROUNDS as f32 * (LIFT + DROP + PUSH);
const HOME_STARTS: f32 = MIXING + CUT;
const WEIGHT: f32 = 0.35;           // The weight in the shoe makes room.

const HALF: f32 = 0.0375;           // How far from the middle each half lies at first.
const HOVER: f32 = 0.066;           // How high the halves are in the air: above the pile that grows below,
const TILT: f32 = 0.42;             // and how much their inner edges point up.
const APART: f32 = 0.002;           // The inner edges stay this far away from the middle.
const OVERLAP: f32 = 0.020;         // How much the fallen packets cover each other before the push.
const UNTIDY: f32 = 0.0012;         // And how far they lie off their places.
const OVER: f32 = 0.02;             // The upper half makes an arc above the lower one.

const BEND: f32 = 0.05;             // Curves start and end straight for about this long.
const PIECES: usize = 24;           // They are made of this many straight pieces.
const OUT: Vec3 = Vec3::new(0.0, 0.0, 0.10);        // Out of the holder, whose front is open.
const FROM_ABOVE: Vec3 = Vec3::new(0.0, 0.03, 0.0); // Piles land from above.
const ASIDE: Vec3 = Vec3::new(0.125, 0.0, 0.0);     // The cut card waits beside the piles.
const BESIDE: Vec3 = Vec3::new(0.085, 0.0, 0.0);    // It goes in from the side.

/// Where a pile is: its lowest card, and the way from each card to the next one above.
#[derive(Debug, Clone, Copy)]
pub struct Pile {
    pub bottom: Pose,
    pub step: Vec3,
}

impl Pile {
    /// A straight pile whose lowest card is here.
    pub fn new(bottom: Pose) -> Pile {
        let step = bottom.rotation * Vec3::Y * CARD;
        Pile { bottom, step }
    }

    /// A pile in the middle of the table, moved aside by this much.
    fn lying(aside: f32) -> Pile {
        Pile::new(Pose::at(layout::SHUFFLING + Vec3::X * aside))
    }

    /// One half in the air: `side` is -1 for the left one and 1 for the right one.
    fn hovering(side: f32) -> Pile {
        let aside = side * (WIDTH / 2.0 * TILT.cos() + APART);
        let place = layout::SHUFFLING + Vec3::new(aside, HOVER, 0.0);
        Pile::new(Pose::at(place).turned(Quat::from_rotation_z(-side * TILT)))
    }

    /// Where a card lies that has so many others below it.
    fn card(&self, below: f32) -> Pose {
        Pose {
            position: self.bottom.position + self.step * below,
            ..self.bottom
        }
    }

    /// Only the upper part of the pile, from this card on.
    fn from(&self, below: f32) -> Pile {
        Pile {
            bottom: self.card(below),
            ..*self
        }
    }

    /// Puts something that is as wide and long as a card here. Its height goes along the pile, so
    /// in the shoe it is as slanted as the cards there.
    pub fn matrix(&self) -> Mat4 {
        let turn = self.bottom.rotation;
        Mat4::from_cols(
            (turn * Vec3::X).extend(0.0),
            (self.step / CARD).extend(0.0),
            (turn * Vec3::Z).extend(0.0),
            self.bottom.position.extend(1.0),
        )
    }

    /// Part of the way from one pile to another.
    fn between(a: Pile, b: Pile, part: f32) -> Pile {
        let bottom = Pose::between(a.bottom, b.bottom, part);
        let step = a.step.lerp(b.step, part);
        // The cards in the shoe lean, so they are moved against each other. On the way there the
        // pile must stay just as thick.
        let thickness = step.dot(bottom.rotation * Vec3::Y);
        Pile {
            bottom,
            step: step * CARD / thickness,
        }
    }
}

/// The way of a pile: many places close together, each with how far it is from the start.
struct Way {
    places: Vec<(f32, Pile)>,
}

impl Way {
    /// First straight along `out`, last straight from the place that is `into` away from the end,
    /// and a soft curve from the one to the other. The pile turns in the curve.
    fn new(from: Pile, out: Vec3, to: Pile, into: Vec3) -> Way {
        let start = from.bottom.position + out;
        let end = to.bottom.position + into;
        let first_bend = start + out.normalize_or_zero() * BEND;
        let last_bend = end + into.normalize_or_zero() * BEND;

        let mut places = vec![(0.0, from)];
        let mut add = |pile: Pile| {
            let (length, last): (f32, Pile) = places[places.len() - 1];
            let step = last.bottom.position.distance(pile.bottom.position);
            places.push((length + step, pile));
        };
        for piece in 0..=PIECES {
            let part = piece as f32 / PIECES as f32;
            let [a, b, c] = [
                start.lerp(first_bend, part),
                first_bend.lerp(last_bend, part),
                last_bend.lerp(end, part),
            ];
            let mut pile = Pile::between(from, to, ease_in_out(part));
            pile.bottom.position = a.lerp(b, part).lerp(b.lerp(c, part), part);
            add(pile);
        }
        add(to);
        Way { places }
    }

    /// Where the pile is after this part of its way.
    fn at(&self, part: f32) -> Pile {
        let (length, end) = self.places[self.places.len() - 1];
        let gone = part * length;
        for pair in self.places.windows(2) {
            let [(before, a), (after, b)] = [pair[0], pair[1]];
            if gone < after {
                return Pile::between(a, b, (gone - before) / (after - before));
            }
        }
        end
    }
}

/// Where a packet is while two halves become one pile.
#[derive(Debug, Clone, Copy, Default)]
struct Round {
    right: bool,        // Which half it belongs to,
    in_half: usize,     // how many cards are below it there,
    in_whole: usize,    // and how many once the halves are one pile.
}

/// Some cards that always stay together.
#[derive(Debug, Clone, Default)]
struct Packet {
    cards: usize,
    group: usize,               // With which group it comes to the middle,
    in_group: usize,            // and how many cards of the group are below it.
    rounds: [Round; ROUNDS],
    in_pile: usize,             // How many cards are below it at the end.
}

/// Packets that come to the middle together.
struct Group {
    way: Way,
    cards: usize,
    starts: f32,
    ends: f32,
}

/// One packet to be drawn.
pub struct Part {
    pub pile: Pile,
    pub cards: usize,
    pub shows_back: bool,       // False if others lie exactly on top of it.
}

/// Cards on their way back into the shoe.
pub struct Shuffling {
    packets: Vec<Packet>,
    groups: Vec<Group>,
    home: Way,                          // The way of the whole pile into the shoe.
    cut: Option<usize>,                 // How many cards are below the cut card, if it is in this pile.
    cut_ways: Option<[Way; 2]>,         // Its ways out of the old pile and into the new one.
    weight: [f32; 2],                   // How many cards the weight stands behind, before and after.
    weight_starts: f32,
    time: f32,
}

impl Shuffling {
    /// Shuffles all cards of the shoe and the holder. Then `cut` cards are behind the cut card.
    pub fn new(stock: Stock, cut: usize) -> Shuffling {
        let all = stock.left + stock.used;
        let holder = dealing_shoe::in_the_holder();
        let rest = dealing_shoe::in_the_shoe(stock.left);

        // The used cards are the first packets, then come the ones from the shoe.
        let mut packets = Vec::new();
        for cards in [stock.used, stock.left] {
            packets.extend(packets_of(cards));
        }
        let half = packets.len().div_ceil(2);
        let mut order: Vec<usize> = (0..packets.len()).collect();
        for round in 0..ROUNDS {
            order = shuffle(&mut packets, &order, half, round);
        }

        // Packets with the same start and the same half stay together at first.
        let mut groups = Vec::new();
        let mut last = None;
        let mut below = 0;
        let mut first = 0;
        for (number, packet) in packets.iter_mut().enumerate() {
            let used = below < stock.used;
            let kind = (used, number < half);
            if last != Some(kind) {
                last = Some(kind);
                first = below;
                let to = Pile::lying(if number < half { -HALF } else { HALF });
                let to = to.from(packet.rounds[0].in_half as f32);
                let (from, out) = if used {
                    (holder.from(below as f32), OUT)
                } else {
                    (
                        rest.from((below - stock.used) as f32),
                        dealing_shoe::above_the_shoe(),
                    )
                };
                let starts = if used { 0.0 } else { LATER };
                groups.push(Group {
                    way: Way::new(from, out, to, FROM_ABOVE),
                    cards: 0,
                    starts,
                    ends: GATHER - LATER + starts,
                });
            }
            packet.group = groups.len() - 1;
            packet.in_group = below - first;
            groups[packet.group].cards += packet.cards;
            below += packet.cards;
        }

        // The old cut card comes from the shoe, too. It waits beside the piles until they are ready.
        let waits = Pile::new(Pose::at(layout::SHUFFLING + ASIDE));
        let height = Vec3::Y * (cut as f32 * CARD + 0.03);
        let cut_ways = [
            Way::new(
                rest.from(stock.left as f32 / 2.0),
                dealing_shoe::above_the_shoe(),
                waits,
                FROM_ABOVE,
            ),
            Way::new(waits, height, Pile::lying(0.0).from(cut as f32), BESIDE),
        ];
        Shuffling {
            packets: split_at(packets, cut),
            groups,
            home: Way::new(
                Pile::lying(0.0),
                FROM_ABOVE,
                dealing_shoe::in_the_shoe(all),
                dealing_shoe::above_the_shoe(),
            ),
            cut: (cut < all).then_some(cut),
            cut_ways: Some(cut_ways),
            weight: [stock.left as f32, all as f32],
            weight_starts: GATHER,
            time: 0.0,
        }
    }

    /// Only the used cards go from the holder back into the shoe, behind the `left` cards there.
    /// Then `cut` cards are behind the cut card.
    pub fn back(stock: Stock, left: usize, cut: usize) -> Shuffling {
        let all = left + stock.used;
        let mut packets = packets_of(stock.used);
        let mut below = 0;
        for packet in &mut packets {
            packet.in_pile = below;
            below += packet.cards;
        }
        let home = Way::new(
            dealing_shoe::in_the_holder(),
            OUT,
            dealing_shoe::in_the_shoe(all),
            dealing_shoe::above_the_shoe(),
        );
        Shuffling {
            packets: split_at(packets, cut),
            groups: Vec::new(),
            home,
            cut: (cut < stock.used).then_some(cut),
            cut_ways: None,
            weight: [stock.left as f32, all as f32],
            weight_starts: HOME_STARTS,
            time: HOME_STARTS,
        }
    }

    /// Lets time pass. False once all cards are in the shoe.
    pub fn update(&mut self, seconds: f32) -> bool {
        self.time += seconds;
        self.time < HOME_STARTS + HOME
    }

    /// How many cards are on their way.
    pub fn cards(&self) -> usize {
        self.packets.iter().map(|packet| packet.cards).sum()
    }

    /// How many cards the weight in the shoe stands behind right now.
    pub fn weight(&self) -> f32 {
        let [before, after] = self.weight;
        before + (after - before) * soft(self.time - self.weight_starts, WEIGHT)
    }

    /// Where all packets are right now.
    pub fn parts(&self) -> impl Iterator<Item = Part> {
        let mixes = (GATHER..MIXING).contains(&self.time);
        self.packets
            .iter()
            .enumerate()
            .map(move |(number, packet)| {
                let is_highest = if self.time < GATHER {
                    packet.in_group + packet.cards == self.groups[packet.group].cards
                } else {
                    packet.in_pile + packet.cards == self.cards()
                };
                Part {
                    pile: self.place(number, packet),
                    cards: packet.cards,
                    shows_back: mixes || is_highest,
                }
            })
    }

    /// Where the cut card is right now, if it isn't among the cards that never left the shoe.
    pub fn cut_card(&self) -> Option<Pile> {
        let cut = self.cut?;
        let out = match &self.cut_ways {
            Some([out, _]) if self.time < GATHER => {
                return Some(out.at(soft(self.time, GATHER)));
            }
            Some([_, into]) if self.time < HOME_STARTS => {
                let part = soft(self.time - MIXING, CUT);
                let mut pile = into.at(part);
                pile.bottom.position.x += CUT_CARD_OUT * part;
                return Some(pile);
            }
            // It never left the pile, so at first it is hidden there.
            None => soft(self.time - HOME_STARTS, HOME),
            Some(_) => 1.0,
        };
        let pile = self.home.at(soft(self.time - HOME_STARTS, HOME));
        // In the shoe the cards behind it make no room for it.
        let mut pile = pile.from(cut as f32 + (self.room() - CUT_CARD) / CARD);
        pile.bottom.position += pile.bottom.rotation * Vec3::X * CUT_CARD_OUT * out;
        Some(pile)
    }

    /// How much room the cards above the cut card make for it.
    fn room(&self) -> f32 {
        if self.cut_ways.is_none() {
            return 0.0;
        }
        let comes = soft(self.time - MIXING, CUT);
        CUT_CARD * (comes - soft(self.time - HOME_STARTS, HOME))
    }

    /// Where the packet with this number is right now.
    fn place(&self, number: usize, packet: &Packet) -> Pile {
        if self.time < GATHER {
            let group = &self.groups[packet.group];
            let part = soft(self.time - group.starts, group.ends - group.starts);
            return group.way.at(part).from(packet.in_group as f32);
        }
        if self.time < MIXING {
            let time = (self.time - GATHER) % (LIFT + DROP + PUSH);
            let round = (self.time - GATHER) / (LIFT + DROP + PUSH);
            return Pile::new(self.mix(number, packet, round as usize, time));
        }
        let mut below = packet.in_pile as f32;
        if self.cut.is_some_and(|cut| packet.in_pile >= cut) {
            below += self.room() / CARD;
        }
        let part = soft(self.time - HOME_STARTS, HOME);
        self.home.at(part).from(below)
    }

    /// Where a packet is while the halves fall into each other.
    fn mix(&self, number: usize, packet: &Packet, round: usize, time: f32) -> Pose {
        let Round {
            right,
            in_half,
            in_whole,
        } = packet.rounds[round];
        let side = if right { 1.0 } else { -1.0 };
        let hovers = Pile::hovering(side).card(in_half as f32);
        if time < LIFT {
            let from = match round {
                0 => Pile::lying(side * HALF).card(in_half as f32),
                _ => Pile::lying(0.0).card(packet.rounds[round - 1].in_whole as f32),
            };
            return match round {
                0 => Pose::between(from, hovers, soft(time, LIFT)),
                _ => lift(from, hovers, right, time / LIFT),
            };
        }

        // The lowest ones fall first, one from the left, one from the right.
        let time = time - LIFT;
        let turn = in_whole as f32 / self.cards() as f32;
        let part = ((time - turn * (DROP - FALL)) / FALL).clamp(0.0, 1.0);
        let whole = Pile::lying(0.0).card(in_whole as f32);
        let aside = side * (WIDTH - OVERLAP) / 2.0;
        let mut fallen = whole.turned(Quat::from_rotation_y(untidy(number, 2) * 12.0));
        fallen.position += Vec3::new(aside + untidy(number, 0), 0.0, untidy(number, 1));
        if time < DROP {
            return Pose::between(hovers, fallen, part * part);
        }
        Pose::between(fallen, whole, soft(time - DROP, PUSH))
    }
}

/// Up into the air. The halves of a pile lie on each other, so first they have to get out of each
/// other's way: the upper one makes an arc, and the lower one goes up late.
fn lift(from: Pose, to: Pose, upper: bool, part: f32) -> Pose {
    let aside = ease_in_out((part * 1.4).min(1.0));
    let up = ease_in_out(part);
    let up = if upper { up } else { up * up };
    let mut pose = Pose::between(from, to, up);
    let aside = from.position.lerp(to.position, aside);
    (pose.position.x, pose.position.z) = (aside.x, aside.z);
    if upper {
        pose.position.y += OVER * 4.0 * part * (1.0 - part);
    }
    pose
}

/// How much of a movement is done after so much of its time. It starts and stops softly.
fn soft(time: f32, seconds: f32) -> f32 {
    ease_in_out(time / seconds)
}

/// Nobody drops cards exactly on top of each other: a small number for every packet, always the
/// same one, up to `UNTIDY` in both directions.
fn untidy(packet: usize, kind: usize) -> f32 {
    let mixed = (packet * 37 + kind * 53) % 101;
    UNTIDY * (mixed as f32 / 50.0 - 1.0)
}

/// Divides this many cards into packets.
fn packets_of(cards: usize) -> Vec<Packet> {
    (0..cards)
        .step_by(PACKET)
        .map(|below| Packet {
            cards: PACKET.min(cards - below),
            ..Packet::default()
        })
        .collect()
}

/// One round: the first `half` packets of the old order fall into the others, one from the left, one
/// from the right. Says the new order.
fn shuffle(packets: &mut [Packet], order: &[usize], half: usize, round: usize) -> Vec<usize> {
    let (left, right) = order.split_at(half);
    for (half, is_right) in [(left, false), (right, true)] {
        let mut below = 0;
        for &number in half {
            packets[number].rounds[round].right = is_right;
            packets[number].rounds[round].in_half = below;
            below += packets[number].cards;
        }
    }
    let mut new = Vec::new();
    let mut below = 0;
    for index in 0..half {
        for number in [left.get(index), right.get(index)].into_iter().flatten() {
            let packet = &mut packets[*number];
            packet.rounds[round].in_whole = below;
            packet.in_pile = below;
            below += packet.cards;
            new.push(*number);
        }
    }
    new
}

/// The cut card goes in after `cut` cards. A packet that is in its way becomes two, which stay
/// together until then.
fn split_at(mut packets: Vec<Packet>, cut: usize) -> Vec<Packet> {
    let Some(index) = packets
        .iter()
        .position(|packet| packet.in_pile < cut && cut < packet.in_pile + packet.cards)
    else {
        return packets;
    };
    let lower = cut - packets[index].in_pile;
    let mut upper = packets[index].clone();
    packets[index].cards = lower;
    upper.cards -= lower;
    upper.in_group += lower;
    upper.in_pile += lower;
    for round in &mut upper.rounds {
        round.in_half += lower;
        round.in_whole += lower;
    }
    packets.push(upper);
    packets
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cards::LENGTH;

    /// What the shoe and the holder show when the cut card was reached, and the new cut.
    const CASES: [(usize, usize, usize); 5] = [
        (52, 260, 104),
        (81, 231, 77),
        (104, 208, 52),
        (0, 312, 60),
        (3, 9, 5),
    ];

    fn stock((left, used, _): (usize, usize, usize)) -> Stock {
        Stock { left, cut: 0, used }
    }

    /// Plays all of it in small steps.
    fn watch(mut shuffling: Shuffling, mut look: impl FnMut(&Shuffling)) {
        look(&shuffling);
        while shuffling.update(1.0 / 240.0) {
            look(&shuffling);
        }
    }

    fn close(a: Pose, b: Pose) {
        assert!(a.position.distance(b.position) < 1e-4, "{a:?} {b:?}");
        // The angle itself is too coarse for a number that is almost 0.
        assert!(a.rotation.dot(b.rotation).abs() > 1.0 - 1e-5, "{a:?} {b:?}");
    }

    /// The lowest and the highest card of a packet, as many points.
    fn points(part: &Part) -> impl Iterator<Item = Vec3> {
        let (place, height) = (part.pile.matrix(), part.cards as f32 * CARD);
        (0..50).map(move |number| {
            let across = Vec3::new((number % 5) as f32, 0.0, (number / 5 % 5) as f32) / 4.0;
            let corner = (across - Vec3::new(0.5, 0.0, 0.5)) * Vec3::new(WIDTH, 0.0, LENGTH);
            let up = if number < 25 { 0.0 } else { height };
            place.transform_point3(corner.with_y(up))
        })
    }

    #[test]
    fn all_cards_start_where_they_were_and_end_in_the_shoe() {
        for case in CASES {
            let (left, used, cut) = case;
            let all = left + used;
            let mut shuffling = Shuffling::new(stock(case), cut);
            assert_eq!(shuffling.cards(), all);
            assert_eq!(shuffling.weight(), left as f32);
            // The packets have no fixed order, so look for the one at every place.
            let place = |part: &Part, below: usize, pile: Pile| {
                let [here, there] = [part.pile.bottom, pile.card(below as f32)];
                here.position.distance(there.position) < 1e-4
            };
            for part in shuffling.parts() {
                let holder = (0..used).any(|n| place(&part, n, dealing_shoe::in_the_holder()));
                let shoe = (0..left).any(|n| place(&part, n, dealing_shoe::in_the_shoe(left)));
                assert!(holder || shoe, "{:?}", part.pile);
            }
            shuffling.time = HOME_STARTS + HOME;
            assert_eq!(shuffling.weight(), all as f32);
            let pile = dealing_shoe::in_the_shoe(all);
            for (part, packet) in shuffling.parts().zip(&shuffling.packets) {
                close(part.pile.bottom, pile.card(packet.in_pile as f32));
            }
        }
    }

    #[test]
    fn no_card_is_lost_and_none_lies_in_another_one() {
        for case in CASES {
            let shuffling = Shuffling::new(stock(case), case.2);
            let all = shuffling.cards();
            // Every card has a place of its own in every pile.
            let check = |place: &dyn Fn(&Packet) -> usize| {
                let mut taken = vec![false; all];
                for packet in &shuffling.packets {
                    let below = place(packet);
                    for card in &mut taken[below..below + packet.cards] {
                        assert!(!*card);
                        *card = true;
                    }
                }
                assert!(taken.iter().all(|&taken| taken));
            };
            check(&|packet| packet.in_pile);
            for round in 0..ROUNDS {
                check(&|packet| packet.rounds[round].in_whole);
            }
            // No packet lies across the cut card.
            for packet in &shuffling.packets {
                assert!(packet.in_pile >= case.2 || packet.in_pile + packet.cards <= case.2);
            }
        }
    }

    #[test]
    fn every_movement_goes_on_where_the_last_one_ended() {
        for case in CASES {
            let mut old: Option<(Vec<Pose>, Option<Pose>)> = None;
            watch(Shuffling::new(stock(case), case.2), |shuffling| {
                let poses: Vec<Pose> = shuffling.parts().map(|part| part.pile.bottom).collect();
                let cut = shuffling.cut_card().map(|pile| pile.bottom);
                if let Some((last, last_cut)) = &old {
                    let time = shuffling.time;
                    let pairs = last.iter().zip(&poses).chain(last_cut.iter().zip(&cut));
                    for (a, b) in pairs {
                        // At 240 pictures per second: at most about 3.6 meters per second.
                        let step = a.position.distance(b.position);
                        assert!(step < 0.015, "{step} at {time}");
                        assert!(a.rotation.dot(b.rotation).abs() > 0.998, "at {time}");
                    }
                }
                old = Some((poses, cut));
            });
        }
    }

    #[test]
    fn the_cards_never_touch_the_table_or_the_glass() {
        for case in CASES {
            let (left, used, cut) = case;
            let all = [
                Shuffling::new(stock(case), cut),
                Shuffling::back(stock(case), left + 7, cut),
            ];
            for shuffling in all {
                watch(shuffling, |shuffling| {
                    let time = shuffling.time;
                    let cut_card = shuffling.cut_card().map(|pile| Part {
                        pile,
                        cards: 1,
                        shows_back: false,
                    });
                    for point in shuffling
                        .parts()
                        .chain(cut_card)
                        .flat_map(|part| points(&part).collect::<Vec<_>>())
                    {
                        assert!(
                            point.y > 0.0,
                            "{point} is below the table at {time}, {used}"
                        );
                        assert!(
                            !dealing_shoe::hits_the_holder(point),
                            "{point} at {time}, {used}"
                        );
                        assert!(
                            !dealing_shoe::hits_the_shoe(point),
                            "{point} at {time}, {used}"
                        );
                    }
                });
            }
        }
    }

    #[test]
    fn it_takes_about_four_seconds_and_the_way_back_only_one() {
        let case = CASES[1];
        let mut shuffling = Shuffling::new(stock(case), case.2);
        assert!(shuffling.update(3.5) && !shuffling.update(1.0));
        let mut back = Shuffling::back(stock(case), case.0, case.2);
        assert!(back.update(0.5) && !back.update(0.5));
        assert_eq!(back.cards(), case.1);
    }
}
