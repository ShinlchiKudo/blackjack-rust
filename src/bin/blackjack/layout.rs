//! Where everything lies on the table, in meters, seen from the player's seat:
//! x points right, y up, z towards the player; the middle of the table top is (0, 0, 0).

use loadoutlab_engine::glam::{Mat4, Vec3};
use loadoutlab_engine::{Engine, Object};

use crate::assets;
use crate::cards::{self, Cards};

/// The player's eyes: 40 cm from the middle of the table towards the player, 36 cm above it.
// A bigger y (for example 0.6) looks down at the table more steeply.
pub const CAMERA_EYE: Vec3 = Vec3::new(0.0, 0.36, 0.4);

/// The point the player looks at: just behind the middle of the table.
pub const CAMERA_TARGET: Vec3 = Vec3::new(0.0, 0.0, -0.03);

/// Where the main menu sees the table from: beside the seat, higher and farther away.
pub const MENU_EYE: Vec3 = Vec3::new(0.35, 0.45, 0.60);

/// The point the main menu looks at. It lies left of the cards and chips, so they are on the
/// right of the picture, beside the buttons.
pub const MENU_TARGET: Vec3 = Vec3::new(-0.44, 0.0, 0.02);

/// Half a millimeter above the felt, so a card doesn't flicker with the table.
const ABOVE_TABLE: f32 = 0.0005;

/// The middle of the dealer's first card.
const DEALER_CARDS: Vec3 = Vec3::new(-0.011, ABOVE_TABLE, -0.16);

/// The middle of the player's first card. In front of it there is room for the bet and the keys.
const PLAYER_CARDS: Vec3 = Vec3::new(-0.011, ABOVE_TABLE, 0.1);

/// From one card of a hand to the next: a bit to the right, away from the player and higher.
/// So each card lies on the one before and leaves its corner with the value visible.
const CARD_STEP: Vec3 = Vec3::new(0.022, 0.0005, -0.012);

/// From one player hand to the next after a split, if there is enough room.
const HAND_STEP: f32 = 0.22;

/// How much of the table's width all hands together may use.
const ALL_HANDS: f32 = 0.6;

/// Where the shoe stands: on the right, near the dealer.
const SHOE: Vec3 = Vec3::new(0.34, 0.0, -0.22);

/// Where the discard pile lies: on the left, near the dealer.
const DISCARD_PILE: Vec3 = Vec3::new(-0.34, 0.0, -0.22);

/// How high the discard pile is (about 40 cards).
const DISCARD_PILE_HEIGHT: f32 = 0.012;

/// How much higher a card is in the middle of its way from the shoe, in meters, so it passes
/// above the cards already lying on the table.
pub const SLIDE_LIFT: f32 = 0.01;

/// Positions the five chips in a shallow arc, with the center closest to the player.
pub fn bet_chips(slot: usize) -> Vec3 {
    let offset = slot as f32 - 2.0;
    let x = offset * 0.050;
    let z = 0.186 - offset * offset * 0.004;
    Vec3::new(x, ABOVE_TABLE, z)
}

/// Where a new card starts: inside the shoe, just above the felt, so it seems to slide out
/// from under it.
pub fn shoe_start() -> Vec3 {
    SHOE + Vec3::new(0.0, 0.001, 0.0)
}

/// Where collected cards go: just above the top card of the discard pile.
pub fn discard_top() -> Vec3 {
    pile_top() + Vec3::new(0.0, ABOVE_TABLE, 0.0)
}

/// The top card of the discard pile, lying on the pile.
fn pile_top() -> Vec3 {
    DISCARD_PILE + Vec3::new(0.0, DISCARD_PILE_HEIGHT + ABOVE_TABLE, 0.0)
}

/// The place of the dealer's card number `index` (counted from 0).
pub fn dealer_card(index: usize) -> Vec3 {
    DEALER_CARDS + CARD_STEP * index as f32
}

/// The place of card number `index` in hand number `hand` (both counted from 0), when the
/// player has `hands` hands. All hands together lie centered in front of the player.
pub fn player_card(hands: usize, hand: usize, index: usize) -> Vec3 {
    // With 3 or 4 hands they move closer together.
    let step = HAND_STEP.min(ALL_HANDS / hands as f32);
    // For 3 hands this is -1, 0 and 1: one left, one in the middle, one right.
    let from_middle = hand as f32 - (hands - 1) as f32 / 2.0;
    PLAYER_CARDS + Vec3::X * step * from_middle + CARD_STEP * index as f32
}

/// The middle of a card's right edge: the hand's total stands there.
pub fn beside(card: Vec3) -> Vec3 {
    card + Vec3::new(cards::WIDTH / 2.0, 0.0, 0.0)
}

/// In front of a hand, on the side of the player: its result stands there. `first_card` is the
/// place of its first card; half a step to the right is the middle of the first two.
pub fn in_front(first_card: Vec3) -> Vec3 {
    first_card + Vec3::new(CARD_STEP.x / 2.0, 0.0, cards::LENGTH / 2.0)
}

/// Center of the oval, just above the cloth and below the cards.
pub const BETTING_SPOT: Vec3 = Vec3::new(0.0, 0.0001, -0.037);

/// Where the gold chip for the all-in lies ready: at the left edge, beside the cards of a
/// fourth hand.
pub const GOLD_CHIP: Vec3 = Vec3::new(-0.30, ABOVE_TABLE, 0.073);

/// Where the purple chip for the insurance lies ready: behind the gold one, so it is above it
/// in the picture. Raised it still stays below the messages.
pub const PURPLE_CHIP: Vec3 = Vec3::new(-0.30, ABOVE_TABLE, 0.020);

/// Where the insurance lies as a bet: on the plain cloth right of the oval.
pub const INSURANCE: Vec3 = Vec3::new(0.058, ABOVE_TABLE, BETTING_SPOT.z);

/// Where the bet of hand `hand` lies: on the oval, or after a split in front of each hand.
pub fn bet_place(hands: usize, hand: usize) -> Vec3 {
    let middle = player_card(hands, hand, 0).x - PLAYER_CARDS.x;
    Vec3::new(middle, ABOVE_TABLE, BETTING_SPOT.z)
}

/// The right end of the text with the whole bet: left of the oval, in the middle of its length.
/// After a split the chips of a hand can lie there. Then the text moves up, into the gap
/// between those chips and the dealer's cards.
pub fn bet_text(hands: usize) -> Vec3 {
    BETTING_SPOT
        + if hands > 1 {
            Vec3::new(-0.046, 0.0, -0.073)
        } else {
            Vec3::new(-BETTING_WIDTH / 2.0 - 0.008, 0.0, 0.0)
        }
}

/// Visible dimensions of the oval in meters, excluding the transparent border.
pub const BETTING_WIDTH: f32 = 0.060;
pub const BETTING_LENGTH: f32 = 0.110;

/// Adds the artwork's transparent margin on all four sides.
fn betting_spot(engine: &mut Engine) -> Object {
    let margin = 0.002;
    let width = BETTING_WIDTH + 2.0 * margin;
    let length = BETTING_LENGTH + 2.0 * margin;
    let mesh = engine.rectangle("betting spot", width, length, [1.0; 3]);
    let texture = engine
        .load_decal(assets::path("textures/betting-spot.png"))
        .expect("could not load the betting spot");
    Object {
        mesh,
        texture,
        transform: Mat4::from_translation(BETTING_SPOT),
    }
}

/// Tests the table bounds and excludes the shoe and discard pile.
pub(super) fn on_cloth(engine: &Engine, point: loadoutlab_engine::glam::Vec2) -> bool {
    let Some(floor) = engine.point_at_height(point, 0.0) else {
        return false;
    };
    if floor.x.abs() > 0.8 || floor.z.abs() > 0.45 {
        return false;
    }
    for (center, width, length, height) in [
        (SHOE, 0.11, 0.20, 0.09),
        (
            DISCARD_PILE,
            cards::WIDTH,
            cards::LENGTH,
            DISCARD_PILE_HEIGHT,
        ),
    ] {
        let Some(top) = engine.point_at_height(point, height) else {
            continue;
        };
        let mut enter = 0.0_f32;
        let mut exit = 1.0_f32;
        for (start, delta, half) in [
            (floor.x - center.x, top.x - floor.x, width * 0.5),
            (floor.z - center.z, top.z - floor.z, length * 0.5),
        ] {
            if delta.abs() < 1e-7 {
                if start.abs() > half {
                    exit = -1.0;
                }
                continue;
            }
            let a = (-half - start) / delta;
            let b = (half - start) / delta;
            (enter, exit) = (enter.max(a.min(b)), exit.min(a.max(b)));
        }
        if enter <= exit {
            return false;
        }
    }
    true
}

/// The things that never move: the table top, the shoe and the discard pile.
pub fn furniture(engine: &mut Engine, cards: &Cards) -> Vec<Object> {
    let white = engine.white();
    // One portrait tile per 20 × 30 cm keeps the weave close to its original proportions.
    let table = engine.rectangle("fabric tile", 0.2, 0.3, [1.0; 3]);
    let fabric = engine
        .load_texture(assets::path("textures/table-fabric.png"))
        .expect("could not load the table fabric");
    let shoe = engine.cuboid("shoe", 0.11, 0.09, 0.2, [0.45, 0.08, 0.08]);
    let pile_color = [0.92, 0.9, 0.85];
    let pile = engine.cuboid(
        "discard pile",
        cards::WIDTH,
        DISCARD_PILE_HEIGHT,
        cards::LENGTH,
        pile_color,
    );
    let mut objects = Vec::new();
    for row in 0..3 {
        for column in 0..8 {
            let x = (column as f32 - 3.5) * 0.2;
            let z = (row as f32 - 1.0) * 0.3;
            objects.push(Object {
                mesh: table,
                texture: fabric,
                transform: Mat4::from_translation(Vec3::new(x, 0.0, z)),
            });
        }
    }
    objects.push(betting_spot(engine));
    objects.extend([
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
        cards.back(Mat4::from_translation(pile_top())),
    ]);
    objects
}
