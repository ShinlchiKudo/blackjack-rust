//! Where everything lies on the table, in meters, seen from the player's seat:
//! x points right, y up, z towards the player; the middle of the table top is (0, 0, 0).

use loadoutlab_engine::glam::{Mat4, Vec3};
use loadoutlab_engine::{Engine, Object};

use crate::cards::{self, Cards};

/// The player's eyes: 40 cm from the middle of the table towards the player, 36 cm above it.
// A bigger y (for example 0.6) looks down at the table more steeply.
pub const CAMERA_EYE: Vec3 = Vec3::new(0.0, 0.36, 0.4);

/// The point the player looks at: just behind the middle of the table.
pub const CAMERA_TARGET: Vec3 = Vec3::new(0.0, 0.0, -0.03);

/// Half a millimeter above the felt, so a card doesn't flicker with the table.
const ABOVE_TABLE: f32 = 0.0005;

/// The middle of the dealer's first card.
const DEALER_CARDS: Vec3 = Vec3::new(-0.011, ABOVE_TABLE, -0.16);

/// The middle of the player's first card.
const PLAYER_CARDS: Vec3 = Vec3::new(-0.011, ABOVE_TABLE, 0.14);

/// From one card of a hand to the next: a bit to the right, away from the player and higher.
/// So each card lies on the one before and leaves its corner with the value visible.
const CARD_STEP: Vec3 = Vec3::new(0.022, 0.0005, -0.012);

/// From one player hand to the next after a split.
const HAND_STEP: Vec3 = Vec3::new(0.12, 0.0, 0.0);

/// Where the shoe stands: on the right, near the dealer.
const SHOE: Vec3 = Vec3::new(0.34, 0.0, -0.22);

/// Where the discard pile lies: on the left, near the dealer.
const DISCARD_PILE: Vec3 = Vec3::new(-0.34, 0.0, -0.22);

/// How high the discard pile is (about 40 cards).
const DISCARD_PILE_HEIGHT: f32 = 0.012;

/// The place of the dealer's card number `index` (counted from 0).
pub fn dealer_card(index: usize) -> Mat4 {
    Mat4::from_translation(DEALER_CARDS + CARD_STEP * index as f32)
}

/// The place of card number `index` in the player's hand number `hand` (both counted from 0).
pub fn player_card(hand: usize, index: usize) -> Mat4 {
    Mat4::from_translation(PLAYER_CARDS + HAND_STEP * hand as f32 + CARD_STEP * index as f32)
}

/// The things that never move: the table top, the shoe and the discard pile.
pub fn furniture(engine: &mut Engine, cards: &Cards) -> Vec<Object> {
    let white = engine.white();
    let table = engine.rectangle("table", 1.6, 0.9, [0.05, 0.3, 0.15]);
    let shoe = engine.cuboid("shoe", 0.11, 0.09, 0.2, [0.45, 0.08, 0.08]);
    let pile_color = [0.92, 0.9, 0.85];
    let pile = engine.cuboid(
        "discard pile",
        cards::WIDTH,
        DISCARD_PILE_HEIGHT,
        cards::LENGTH,
        pile_color,
    );
    // The top card of the discard pile lies on the pile and shows its back.
    let pile_top = DISCARD_PILE + Vec3::new(0.0, DISCARD_PILE_HEIGHT + ABOVE_TABLE, 0.0);
    vec![
        Object {
            mesh: table,
            texture: white,
            transform: Mat4::IDENTITY,
        },
        Object {
            mesh: shoe,
            texture: white,
            transform: Mat4::from_translation(SHOE),
        },
        Object {
            mesh: pile,
            texture: white,
            transform: Mat4::from_translation(DISCARD_PILE),
        },
        cards.back(Mat4::from_translation(pile_top)),
    ]
}
