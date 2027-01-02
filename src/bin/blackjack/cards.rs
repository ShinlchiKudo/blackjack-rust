//! Your card images on the engine: one texture per card face and one for the back.

use std::f32::consts::PI;

use blackjack::card::{Card, Rank, Suit};
use loadoutlab_engine::glam::{Mat4, Quat};
use loadoutlab_engine::{Engine, MeshId, Object, TextureId, Thing};

use crate::assets;

/// Playing card width in meters (63 mm).
pub const WIDTH: f32 = 0.063;

/// Playing card length in meters (88 mm).
pub const LENGTH: f32 = 0.088;

/// The card images and the shape of a card.
pub struct Cards {
    /// One flat card, lying face up; both sides of every card use it.
    mesh: MeshId,
    /// The 52 faces, in the order of `Suit::ALL` and, within each suit, `Rank::ALL`.
    faces: Vec<TextureId>,
    /// The back, the same for every card.
    back: TextureId,
}

impl Cards {
    /// Loads the 52 faces and the back.
    pub fn load(engine: &mut Engine) -> Cards {
        let mesh = engine.rectangle("card", WIDTH, LENGTH, [1.0, 1.0, 1.0]);
        let mut faces = Vec::new();
        for suit in Suit::ALL {
            for rank in Rank::ALL {
                // The file names follow the code: Rank::Two and Suit::Hearts is two_hearts.png.
                let name = format!("{rank:?}_{suit:?}").to_lowercase();
                faces.push(load(engine, &name));
            }
        }
        let back = load(engine, "back");
        Cards { mesh, faces, back }
    }

    /// The two objects of one card in the pose `transform`: the face and the back. Without a
    /// turn the card lies face up; a card face down is turned over (half a turn around z).
    /// `thing` tells the engine which card this is; a card that never moves needs none.
    pub fn objects(&self, card: Card, transform: Mat4, thing: Option<Thing>) -> [Object; 2] {
        let face = Object {
            mesh: self.mesh,
            texture: self.face(card),
            transform,
            thing,
        };
        // The back is the same rectangle turned over, so it faces down while the face is up.
        let back = Object {
            mesh: self.mesh,
            texture: self.back,
            transform: turned_over(transform),
            thing,
        };
        [face, back]
    }

    /// Only a card's back at `place`, facing up; for example the top of the discard pile.
    pub fn back(&self, place: Mat4) -> Object {
        Object {
            mesh: self.mesh,
            texture: self.back,
            transform: place,
            thing: None,
        }
    }

    /// The face texture of a card.
    fn face(&self, card: Card) -> TextureId {
        // The same order as in `load`: all ranks of the first suit, then the next suit.
        self.faces[card.suit as usize * Rank::ALL.len() + card.rank as usize]
    }
}

/// The turn of a card that lies face down. It is a hair less than half a turn, so it is clear which way
/// the card takes when it turns over: its right edge goes up and to the left, seen from behind the card.
pub fn face_down() -> Quat {
    Quat::from_rotation_z(0.001 - PI)
}

/// `place`, turned over: half a turn around the card's long side (the z axis).
fn turned_over(place: Mat4) -> Mat4 {
    place * Mat4::from_rotation_z(PI)
}

/// Loads one image from the card folder, for example "back" for back.png.
fn load(engine: &mut Engine, name: &str) -> TextureId {
    let path = assets::path(&format!("cards/{name}.png"));
    engine
        .load_texture(&path)
        .unwrap_or_else(|error| panic!("could not load {}: {error}", path.display()))
}
