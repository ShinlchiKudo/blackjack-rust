//! The small wooden sign with the whole bet of the round. It stands left of the dealer's cards,
//! where no bet and no card lies, however often the player splits and doubles. When the dealer
//! has Blackjack the bet is gone, so the sign turns over and says that.

use std::collections::HashMap;
use std::f32::consts::{FRAC_PI_2, PI};

use loadoutlab_engine::glam::{Mat4, Vec2, Vec3};
use loadoutlab_engine::{Engine, MeshId, Object, TextureId, Vertex, ease_in_out};

use crate::{assets, layout};
use crate::light;

/// Width and height of the sign, in meters.
pub const SIZE: Vec2 = Vec2::new(0.076, 0.031);
/// How thick it is.
const THICKNESS: f32 = 0.004;
/// How round its corners are.
const CORNER: f32 = 0.004;
/// How many pieces each round corner has.
const CORNER_STEPS: u8 = 6;
/// How steep it stands: 0 lies flat on the table, a quarter turn stands upright. It leans back
/// so far that the player looks right at it.
const TILT: f32 = 56.0 / 180.0 * PI;

/// The highest letters, and the widest text; a longer amount gets smaller letters.
const TEXT_HEIGHT: f32 = 0.0145;
const TEXT_WIDTH: f32 = 0.062;
/// The letters: light gold, with a dark shadow that lies a bit lower.
const GOLD: [u8; 3] = [255, 222, 140];
const SHADOW: [u8; 3] = [20, 8, 2];
const SHADOW_DROP: Vec2 = Vec2::new(0.0002, 0.0006);

/// Seconds until the sign has come up, or is gone.
const RISE: f32 = 0.15;
/// Seconds until the sign has turned over, and how far it lifts off the table halfway, so its
/// edge doesn't go through the cloth.
const TURN: f32 = 0.4;
const TURN_LIFT: f32 = 0.006;

pub struct BetSign {
    mesh: MeshId,
    texture: TextureId,
    /// The flat shape every text is printed on.
    text_mesh: MeshId,
    /// The shadow and the letters of every text so far, lying in the middle of the sign.
    texts: HashMap<String, [Object; 2]>,
    /// The bet it shows, or showed last.
    bet: String,
    /// What it says when it is turned over.
    word: String,
    /// How far it has come up, from 0 to 1.
    up: f32,
    /// How far it has turned over from the bet to the word, from 0 to 1.
    turn: f32,
}

impl BetSign {
    /// Loads the picture on the sign and builds its shape. The font must be loaded.
    pub fn load(engine: &mut Engine) -> BetSign {
        let texture = engine
            .load_texture(assets::path("textures/bet-sign.png"))
            .expect("could not load the bet sign");
        engine.set_shine(texture, light::WOOD_SHINE);
        let (vertices, indices) = shape();
        BetSign {
            mesh: engine.mesh("bet sign", &vertices, &indices),
            texture,
            text_mesh: engine.rectangle("bet amount", 1.0, 1.0, [1.0; 3]),
            texts: HashMap::new(),
            bet: String::new(),
            word: String::new(),
            up: 0.0,
            turn: 0.0,
        }
    }

    /// Lets time pass. The sign shows the bet, or turns over and shows the word; with neither
    /// it goes away.
    pub fn update(&mut self, bet: Option<String>, word: Option<String>, seconds: f32) {
        let step = seconds / RISE;
        if let Some(word) = word {
            self.word = word;
            // A sign that comes up only now has nothing to turn over.
            let step = if self.up > 0.0 { seconds / TURN } else { 1.0 };
            self.turn = (self.turn + step).min(1.0);
        } else if let Some(bet) = bet {
            self.bet = bet;
            self.turn = 0.0;
        } else {
            self.up = (self.up - step).max(0.0);
            return;
        }
        self.up = (self.up + step).min(1.0);
    }

    /// The sign is gone at once: the player leaves the table, and the cards on their way to the
    /// discard pile would slide through it.
    pub fn hide(&mut self) {
        self.up = 0.0;
    }

    /// Puts the sign on the table.
    pub fn draw(&mut self, engine: &mut Engine) {
        if self.up == 0.0 {
            return;
        }
        let turn = ease_in_out(self.turn);
        let transform = standing(ease_in_out(self.up)) * turned(turn);
        let text = if turn < 0.5 { &self.bet } else { &self.word };
        let letters = self.letters(engine, &text.clone());
        engine.objects.push(Object {
            mesh: self.mesh,
            texture: self.texture,
            transform,
            thing: Some(("sign", 0)),
        });
        for letters in letters {
            engine.objects.push(Object {
                transform: transform * letters.transform,
                ..letters
            });
        }
    }

    /// A text on the lying sign. Each one is built only once.
    fn letters(&mut self, engine: &mut Engine, text: &str) -> [Object; 2] {
        if let Some(&letters) = self.texts.get(text) {
            return letters;
        }
        let layers = [(SHADOW, SHADOW_DROP, 0.0002), (GOLD, Vec2::ZERO, 0.0004)];
        let letters = layers.map(|(color, drop, height)| {
            let (texture, aspect) = engine
                .text_texture(text, color)
                .expect("load the font before the bet sign");
            let size = text_size(aspect);
            let place = Vec3::new(drop.x, height, drop.y - SIZE.y / 2.0);
            Object {
                mesh: self.text_mesh,
                texture,
                transform: Mat4::from_translation(place)
                    * Mat4::from_scale(Vec3::new(size.x, 1.0, size.y)),
                thing: None,
            }
        });
        self.texts.insert(text.to_string(), letters);
        letters
    }
}

/// Width and height of a text that is `aspect` times as wide as high.
fn text_size(aspect: f32) -> Vec2 {
    let height = TEXT_HEIGHT.min(TEXT_WIDTH / aspect);
    Vec2::new(height * aspect, height)
}

/// From the lying sign to the standing one; `part` says how big it is already.
fn standing(part: f32) -> Mat4 {
    Mat4::from_translation(layout::BET_SIGN)
        * Mat4::from_rotation_x(TILT)
        * Mat4::from_scale(Vec3::splat(part))
}

/// The lying sign while it turns over around its long middle line. Halfway only its edge can be
/// seen; from there on it comes back from the other side, so the texts never stand on their head.
fn turned(part: f32) -> Mat4 {
    let angle = if part < 0.5 { part } else { part - 1.0 } * PI;
    let middle = Vec3::new(0.0, -THICKNESS / 2.0, -SIZE.y / 2.0);
    let lift = Vec3::Y * (part * PI).sin() * TURN_LIFT;
    Mat4::from_translation(middle + lift)
        * Mat4::from_rotation_x(angle)
        * Mat4::from_translation(-middle)
}

/// The sign lying on its back: its front looks up, and the middle of its lower edge is
/// (0, 0, 0).
fn shape() -> (Vec<Vertex>, Vec<u16>) {
    let outline = outline();
    let count = outline.len() as u16;
    let corner = |point: Vec2, height: f32| Vertex {
        position: [point.x, height, point.y],
        uv: [point.x / SIZE.x + 0.5, point.y / SIZE.y + 1.0],
        color: [1.0; 3],
    };
    // The front, then the edge around it: its upper and its lower side, then the back.
    let mut vertices = vec![corner(Vec2::new(0.0, -SIZE.y / 2.0), 0.0)];
    vertices.extend(outline.iter().map(|&point| corner(point, 0.0)));
    vertices.extend(outline.iter().map(|&point| corner(point, 0.0)));
    let low = |&point: &Vec2| corner(point, -THICKNESS);
    vertices.extend(outline.iter().map(low));
    vertices.push(corner(Vec2::new(0.0, -SIZE.y / 2.0), -THICKNESS));
    let mut indices = Vec::new();
    for here in 0..count {
        let next = (here + 1) % count;
        indices.extend([0, 1 + here, 1 + next]);
        let (upper, lower) = (1 + count, 1 + 2 * count);
        indices.extend([lower + here, lower + next, upper + next]);
        indices.extend([lower + here, upper + next, upper + here]);
        indices.extend([1 + 3 * count, lower + next, lower + here]);
    }
    (vertices, indices)
}

/// The rounded edge of the lying sign, counter-clockwise seen from above; y is z there.
fn outline() -> Vec<Vec2> {
    let inner = SIZE / 2.0 - CORNER;
    // The corners in the order near right, far right, far left, near left.
    let corners = [(1.0, 1.0), (1.0, -1.0), (-1.0, -1.0), (-1.0, 1.0)];
    let mut points = Vec::new();
    for (turn, (x, y)) in corners.into_iter().enumerate() {
        for step in 0..=CORNER_STEPS {
            let part = f32::from(step) / f32::from(CORNER_STEPS);
            let angle = FRAC_PI_2 * (1.0 - turn as f32 - part);
            let middle = Vec2::new(x, y) * inner - Vec2::new(0.0, SIZE.y / 2.0);
            points.push(middle + CORNER * Vec2::new(angle.cos(), angle.sin()));
        }
    }
    points
}

/// How much air is between the lower side of a chip in `place` and the highest point of the sign
/// below it; `None` beside the sign. The thing reaches `reach` to every side.
#[cfg(test)]
pub fn room_above(place: Vec3, reach: Vec2) -> Option<f32> {
    let top = standing(1.0).transform_point3(Vec3::new(0.0, 0.0, -SIZE.y));
    let back = standing(1.0).transform_point3(Vec3::new(0.0, -THICKNESS, -SIZE.y));
    let beside = (place.x - layout::BET_SIGN.x).abs() > SIZE.x / 2.0 + reach.x;
    let before = place.z - reach.y > layout::BET_SIGN.z;
    let behind = place.z + reach.y < back.z;
    if beside || before || behind {
        return None;
    }
    // The front rises evenly from its lower edge to the top.
    let farthest = (place.z - reach.y).max(top.z);
    let highest = (layout::BET_SIGN.z - farthest) * TILT.tan();
    Some(place.y - highest)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cards;
    use crate::layout::{CAMERA_EYE, dealer_card};

    #[test]
    fn every_side_of_the_sign_looks_outward() {
        let (vertices, indices) = shape();
        let middle = Vec3::new(0.0, -THICKNESS / 2.0, -SIZE.y / 2.0);
        for triangle in indices.chunks(3) {
            let [a, b, c] = [0, 1, 2].map(|i| {
                let vertex = vertices[usize::from(triangle[i])];
                assert!(vertex.uv.iter().all(|uv| (-1e-5..=1.00001).contains(uv)));
                Vec3::from(vertex.position)
            });
            assert!((b - a).cross(c - a).dot(a - middle) > 0.0);
        }
    }

    #[test]
    fn the_sign_faces_the_player_and_stands_on_the_table() {
        let transform = standing(1.0);
        let front = transform.transform_vector3(Vec3::Y);
        let to_player = (CAMERA_EYE - layout::BET_SIGN).normalize();
        assert!(front.dot(to_player) > 0.95);
        let foot = transform.transform_point3(Vec3::ZERO);
        assert!(foot.distance(layout::BET_SIGN) < 1e-6);
        assert!(transform.transform_point3(Vec3::NEG_Z * SIZE.y).y > 0.02);
    }

    #[test]
    fn the_sign_turns_over_above_the_table_and_ends_as_it_began() {
        let (vertices, _) = shape();
        for step in 0..=100 {
            let transform = standing(1.0) * turned(step as f32 / 100.0);
            for vertex in &vertices {
                let point = transform.transform_point3(vertex.position.into());
                // Standing still, the lower edge of its back is already a bit below the cloth.
                assert!(point.y > -THICKNESS, "{step}: {point}");
            }
        }
        for part in [0.0, 1.0] {
            assert!(turned(part).abs_diff_eq(Mat4::IDENTITY, 1e-6));
        }
    }

    #[test]
    fn the_sign_stands_beside_the_cards_of_the_dealer() {
        let edge = dealer_card(0).x - cards::WIDTH / 2.0;
        assert!(layout::BET_SIGN.x + SIZE.x / 2.0 < edge - 0.005);
    }

    #[test]
    fn every_amount_fits_on_the_sign() {
        for aspect in [2.0, 3.0, 5.0, 12.0] {
            let size = text_size(aspect);
            assert!(size.x <= TEXT_WIDTH + 1e-6 && size.y <= TEXT_HEIGHT);
            assert!((size.x / size.y - aspect).abs() < 1e-4);
        }
    }
}
