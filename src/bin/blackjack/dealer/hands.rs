//! Where her hands are: at rest, on their way, or at a card.
//!
//! A hand at a card goes along with it: where the card is says where the hand is, so the two can't come apart.
//! All other ways are movements like those of the cards. The arms only follow (see `place_of` in `dealer.rs`).

use loadoutlab_engine::glam::{Quat, Vec3};
use loadoutlab_engine::{Move, Mover, Pose, ease_in_out};

use crate::dealing_shoe::shoe;
use crate::{cards, layout};

const RIGHT: usize = 0;                                     // The hand that turns over the hole card,
const LEFT: usize = 1;                                      // and the one that deals.

const TO_THE_SHOE: f32 = 0.25;                              // Seconds from rest to the gap of the shoe,
const NEXT_CARD: f32 = 0.28;                                // and from pushing a card off back to the gap.
const WAIT: f32 = 0.5;                                      // So long the hand stays there without a new card.
const TO_THE_CARD: f32 = 0.25;                              // Seconds from rest to the hole card,
const TO_REST: f32 = 0.45;                                  // and from anywhere back to rest.

const TIP: Vec3 = Vec3::new(0.0105, -0.0275, 0.1537);       // The tip of the right middle finger, seen from the wrist.
const THICK: f32 = 0.0085;                                  // Its middle is so far above what it touches.
const REST_DOWN: f32 = 0.09;                                // How far a resting hand hangs down, in radians.
const STEPS: usize = 16;                                    // Ways are made of this many short straight pieces.

const GAP: Vec3 = Vec3::new(0.0, 0.019, 0.095);             // The finger in front of the gap, seen from the shoe,
const GAP_DOWN: f32 = 0.75;                                 // and how far the hand hangs down there.
const OVER: f32 = 0.012;                                    // On the way the finger goes so much higher than the card.
const OFF_DOWN: f32 = 0.50;                                 // It hangs down less where it lets go of the card.
const HOLDS: [f32; 2] = [0.060, 0.182];                     // The card is so far out when the hand starts to push, and at the end.

const GRIP: f32 = 0.010;                                    // It takes the hole card so far from the corner.
const CARD_DOWN: f32 = 0.62;                                // How far the hand hangs down there,
const CARD_TURN: f32 = 0.25;                                // how far it points to the side,
const ROLL: f32 = 0.7;                                      // and how far it rolls while the card turns over.
const CLEAR: f32 = 0.10;                                    // So close to rest it is no longer over the tray.

/// One hand: a movement of its wrist, and what it does when that is over.
struct Hand {
    mover: Mover,   // Where the wrist is and where it goes.
    rests: bool,    // At rest, or on the way there.
    waits: f32,     // Seconds until it goes back to rest.
}

/// Both hands, the right one first.
pub struct Hands([Hand; 2]);

/// Where a wrist is while the hand rests on the table.
fn resting(number: usize) -> Pose {
    let (wrist, turn) = layout::DEALER_HANDS[number];
    Pose::at(wrist)
        .turned(Quat::from_rotation_y(turn))
        .turned(Quat::from_rotation_x(REST_DOWN))
}

/// Where a wrist is while the tip of the middle finger is at `tip`.
fn with_its_tip_at(number: usize, tip: Vec3, turned: Quat) -> Pose {
    // The left hand is the right one in a mirror.
    let from_wrist = if number == LEFT {
        TIP.with_x(-TIP.x)
    } else {
        TIP
    };
    Pose {
        position: tip - turned * from_wrist,
        rotation: turned,
    }
}

/// The left hand while it pushes this card out of the shoe and off, and whether it still holds it. The finger
/// starts in front of the gap. On the way it gets to the edge that comes out last, and goes up with it.
fn pushing(card: Pose) -> (Pose, bool) {
    let shoe = shoe();
    let out = (shoe.rotation.inverse() * (card.position - shoe.position)).z;
    let part = (out - HOLDS[0]) / (HOLDS[1] - HOLDS[0]);
    let done = ease_in_out(part.clamp(0.0, 1.0));
    let gap = shoe.position + shoe.rotation * GAP;
    let edge = card.position + card.rotation * Vec3::NEG_X * cards::WIDTH / 2.0 + Vec3::Y * THICK;
    let down = GAP_DOWN + (OFF_DOWN - GAP_DOWN) * done;
    let turned = shoe.rotation * Quat::from_rotation_x(down);
    let tip = gap.lerp(edge, done) + Vec3::Y * OVER * 4.0 * done * (1.0 - done);
    (with_its_tip_at(LEFT, tip, turned), part < 1.0)
}

/// The left hand in front of the gap, before the next card.
fn at_the_gap() -> Pose {
    pushing(shoe()).0
}

/// The right hand at a card that lies face down or is turning over. Its finger stays on the edge that goes up
/// first, near the corner that is closest to her, and takes it to the other side like the page of a book.
fn turning(card: Pose) -> Pose {
    let corner = Vec3::new(-cards::WIDTH / 2.0, 0.0, GRIP - cards::LENGTH / 2.0);
    let tip = card.position + card.rotation * corner + Vec3::Y * THICK;
    // 1 is face up or face down, 0 is upright.
    let flat = (card.rotation * Vec3::Y).y.clamp(-1.0, 1.0);
    let upright = (1.0 - flat * flat).sqrt();
    let turned = Quat::from_rotation_y(CARD_TURN)
        * Quat::from_rotation_x(CARD_DOWN)
        * Quat::from_rotation_z(ROLL * upright);
    with_its_tip_at(RIGHT, tip, turned)
}

impl Hand {
    /// Swings to `to`. On the way it is drawn to `over` without getting quite there, so it clears what stands
    /// between both places.
    fn swing(&mut self, over: Pose, to: Pose, seconds: f32) {
        let from = self.mover.pose();
        let pose = |number: usize| {
            let part = number as f32 / STEPS as f32;
            let leaving = Pose::between(from, over, part);
            Pose::between(leaving, Pose::between(over, to, part), part)
        };
        self.mover = Mover::new(from);
        self.mover
            .push(Move::to(to, seconds).through((1..STEPS).map(pose).collect()));
        self.rests = false;
    }
}

impl Hands {
    /// Both hands rest on the table.
    pub fn new() -> Hands {
        Hands([RIGHT, LEFT].map(|number| Hand {
            mover: Mover::new(resting(number)),
            rests: true,
            waits: 0.0,
        }))
    }

    /// Where both wrists are, the right one first.
    pub fn wrists(&self) -> [Pose; 2] {
        [RIGHT, LEFT].map(|number| self.0[number].mover.pose())
    }

    /// True while the right hand is over the chips in the tray.
    pub fn cover_the_tray(&self) -> bool {
        let wrist = self.0[RIGHT].mover.pose().position;
        wrist.distance(resting(RIGHT).position) > CLEAR
    }

    /// Lets time pass. A hand that has nothing to do anymore goes back to rest.
    pub fn update(&mut self, seconds: f32) {
        for hand in &mut self.0 {
            if !hand.rests && !hand.mover.is_moving() {
                hand.waits -= seconds;
            }
            hand.mover.update(seconds);
        }
        if !self.0[LEFT].rests && self.0[LEFT].waits < 0.0 {
            self.rest(LEFT);
        }
    }

    /// The left hand goes to the shoe for the next card. True once it is there.
    pub fn reach_the_shoe(&mut self) -> bool {
        let hand = &mut self.0[LEFT];
        if hand.rests {
            hand.swing(above_the_shoe(), at_the_gap(), TO_THE_SHOE);
        }
        hand.waits = WAIT;
        !hand.mover.is_moving()
    }

    /// The left hand goes along with a card that is coming out of the shoe, as long as the card `moves`. False once
    /// it has pushed the card off.
    pub fn push(&mut self, card: Pose, moves: bool) -> bool {
        let hand = &mut self.0[LEFT];
        let (pose, holds) = pushing(card);
        // The last place of the dealer is so close that a card lies there before it is pushed off.
        let holds = holds && moves;
        if holds {
            hand.mover = Mover::new(pose);
        } else {
            // It starts from where it is. After a slow frame the card can be far away already.
            let gap = at_the_gap();
            let over = Pose::between(hand.mover.pose(), gap, 0.5);
            hand.swing(over, gap, NEXT_CARD);
            hand.waits = WAIT;
        }
        holds
    }

    /// The right hand goes to this card, which lies face down. True once it is there.
    pub fn reach_the_card(&mut self, card: Pose) -> bool {
        let hand = &mut self.0[RIGHT];
        if hand.rests {
            hand.swing(above_the_tray(), turning(card), TO_THE_CARD);
        }
        !hand.mover.is_moving()
    }

    /// The right hand goes along with a card that is turning over, until the card `moves` no more.
    pub fn turn_over(&mut self, card: Pose, moves: bool) {
        self.0[RIGHT].mover = Mover::new(turning(card));
        if !moves {
            self.rest(RIGHT);
        }
    }

    /// Both hands let go of everything and go back to rest from where they are.
    pub fn let_go(&mut self) {
        for number in [RIGHT, LEFT] {
            self.rest(number);
        }
    }

    /// One hand goes back to rest, unless it is already on its way.
    fn rest(&mut self, number: usize) {
        let hand = &mut self.0[number];
        if !hand.rests {
            let over = [above_the_tray(), above_the_shoe()][number];
            hand.swing(over, resting(number), TO_REST);
            hand.rests = true;
        }
    }
}

/// Between rest and the gap the left hand goes over the shoe,
fn above_the_shoe() -> Pose {
    Pose::at(Vec3::new(0.30, 0.27, -0.36)).turned(Quat::from_rotation_y(layout::SHOE_TURN))
}

/// and between rest and the hole card the right one goes over the chips in the tray.
fn above_the_tray() -> Pose {
    Pose::at(Vec3::new(-0.13, 0.24, -0.37)).turned(Quat::from_rotation_y(CARD_TURN))
}
