//! The dealing shoe and the holder for the used cards: clear walls on a wooden base, and the cards in them.
//!
//! Every part starts as a drawing from the side: x points to the opening, y is the height. Then it is pulled
//! apart to its width.

use std::array;
use std::f32::consts::{FRAC_PI_2, PI};

use loadoutlab_engine::glam::{Mat4, Quat, Vec2, Vec3};
use loadoutlab_engine::{Engine, Object, Pose, TextureId};

use crate::cards::{self, Cards};
use crate::furniture::{Shape, WOOD_TINT};
use crate::shuffling::{Part, Pile, Shuffling};
use crate::{assets, layout, light};

pub const CARD: f32 = 0.0003;                       // How thick a card is, in meters like all sizes here.
const BLOCKS: usize = 9;                            // Stacks are made of blocks with 1, 2, 4 ... 256 cards.
const LEAN: f32 = 25.0 / 180.0 * PI;                // How far the cards in the shoe lean back.
const PAPER_TILE: f32 = 0.06;                       // How far one copy of the image of the paper edges reaches.

const BASE: f32 = 0.010;                            // How high the wooden bases are,
const LINE: [f32; 2] = [0.0062, 0.0074];            // where the golden line on them starts and ends,
pub const LINE_OUT: f32 = 0.0006;                   // and how far it sticks out.
pub const GOLD: [u8; 3] = [214, 168, 80];           // The color of the line.
const GLASS: f32 = 0.003;                           // How thick the walls are,
const INSET: f32 = 0.002;                           // and how far behind the end of the base they stand.
const NARROW: f32 = 0.004;                          // Smaller faces of a wall are its brighter edges.

pub const SHOE: Vec2 = Vec2::new(0.106, 0.172);     // The base of the shoe: its width and its length.
pub const SHOE_HEIGHT: [f32; 2] = [0.066, 0.090];   // How long its slanted front is, and how high its back is.
const SHOE_ROOM: f32 = cards::LENGTH + 0.004;       // The room between its walls. The cards stand on their long side.
const SLOT: f32 = 0.012;                            // The gap below the front wall. The cards come out there.
const FRONT: f32 = 0.076;                           // Where the first card stands.
const WEIGHT: Vec2 = Vec2::new(0.018, 0.066);       // The block behind the cards. It pushes them to the front.
pub const CUT_CARD: f32 = 0.0008;                   // The cut card is a bit thicker than the others,
pub const CUT_CARD_OUT: f32 = 0.004;                // and sticks out at the top.
const AIR: f32 = 0.001;                             // A card on its way out stays this far below the front wall.
const OUT: f32 = cards::WIDTH + 0.004;              // How far it slides until it is completely outside.
const STEPS: usize = 12;                            // Ways are made of this many short straight pieces.
const BEND: f32 = 0.06;                             // How far a curve goes straight ahead at first.
const TURNED: f32 = 0.14;                           // So far from the gap a new card has turned over.
const RISE: f32 = 0.10;                             // A pile this far above its place in the shoe is clear of the walls.
const SINGLES: usize = 16;                          // So many single cards differ, so a pile of them shows no pattern.

pub const HOLDER: Vec2 = Vec2::new(0.082, 0.102);   // The base of the holder.
pub const HOLDER_HEIGHT: [f32; 2] = [0.038, 0.085]; // How high its walls are at the front and at the back,
const HOLDER_SLANT: f32 = 0.028;                    // and how long the slanted part in between is.
const HOLDER_ROOM: f32 = cards::WIDTH + 0.005;      // The room between its walls.

/// One flat face: its corners, counter-clockwise seen from the side that shows.
pub type Face = Vec<Vec3>;

/// Pulls a drawing apart to a part with this width; `x` is where its middle is. The outline goes
/// counter-clockwise and has no dents.
pub fn part(outline: &[Vec2], width: f32, x: f32) -> Vec<Face> {
    let (left, right) = (x - width / 2.0, x + width / 2.0);
    let corner = |x: f32, point: Vec2| Vec3::new(x, point.y, point.x);
    let mut faces: Vec<Face> = vec![
        outline.iter().map(|&point| corner(left, point)).collect(),
        // From the other side the same way around is clockwise, so it goes backwards.
        outline
            .iter()
            .rev()
            .map(|&point| corner(right, point))
            .collect(),
    ];
    for (index, &here) in outline.iter().enumerate() {
        let next = outline[(index + 1) % outline.len()];
        faces.push(vec![
            corner(left, here),
            corner(right, here),
            corner(right, next),
            corner(left, next),
        ]);
    }
    faces
}

/// Draws a box from its lower back corner to its upper front corner.
pub fn upright(from: Vec2, to: Vec2) -> [Vec2; 4] {
    [from, Vec2::new(to.x, from.y), to, Vec2::new(from.x, to.y)]
}

/// The way up along a card in the shoe.
fn up(length: f32) -> Vec2 {
    Vec2::new(-LEAN.sin(), LEAN.cos()) * length
}

/// Draws something that leans like the cards in the shoe. `front` is its lower front corner.
fn leaning(front: Vec2, thickness: f32, height: f32) -> [Vec2; 4] {
    let back = front - Vec2::X * thickness;
    [back, front, front + up(height), back + up(height)]
}

/// Puts faces together to a shape. `image` says which place of the texture lies at a corner.
pub fn shape(faces: &[Face], tint: Vec3, image: impl Fn(Vec3) -> Vec2) -> Shape {
    let mut shape = Shape::default();
    for face in faces {
        let numbers: Vec<u16> = face
            .iter()
            .map(|&corner| shape.corner(corner, image(corner), tint))
            .collect();
        for pair in numbers[1..].windows(2) {                       // All triangles of a face start at its first corner.
            shape.indices.extend([numbers[0], pair[0], pair[1]]);
        }
    }
    shape
}

/// True for the narrow faces of a wall: two corners next to each other are close together.
fn is_narrow(face: &Face) -> bool {
    let next = face.iter().cycle().skip(1);
    face.iter()
        .zip(next)
        .any(|(here, next)| here.distance(*next) < NARROW)
}

/// Which place of the wood lies at a corner. The grain also runs down the sides.
pub fn on_wood(place: Vec3) -> Vec2 {
    Vec2::new(place.x + place.z / 2.0, place.z - place.y) / 0.35
}

/// For parts without an image: every corner gets the same color.
pub fn plain(_: Vec3) -> Vec2 {
    Vec2::ZERO
}

/// The walls on a base: the one at the back, then the two at the sides. `side` is the drawing of a side
/// wall, from its lower back corner around to the upper one.
fn walls(side: &[Vec2], room: f32) -> Vec<Face> {
    let (lower, upper) = (side[0], side[side.len() - 1]);
    let back = upright(lower, upper + Vec2::X * GLASS);
    let x = (room + GLASS) / 2.0;
    let mut walls = part(&back, room, 0.0);
    walls.extend(part(side, GLASS, -x));
    walls.extend(part(side, GLASS, x));
    walls
}

/// The four walls of the shoe. The one at the front leans like the cards.
fn shoe_walls() -> Vec<Face> {
    let end = SHOE.y / 2.0 - INSET;
    let foot = Vec2::new(end, BASE);
    let side = [
        Vec2::new(-end, BASE),
        foot,
        foot + up(SHOE_HEIGHT[0]),
        Vec2::new(-end, SHOE_HEIGHT[1]),
    ];
    let front = leaning(foot + up(SLOT), GLASS, SHOE_HEIGHT[0] - SLOT);
    let mut walls = walls(&side, SHOE_ROOM);    // Behind each other the farthest ones come first.
    walls.extend(part(&front, SHOE_ROOM, 0.0));
    walls
}

/// The three walls of the holder. It is open at the front.
fn holder_walls() -> Vec<Face> {
    let end = HOLDER.y / 2.0 - INSET;
    let side = [
        Vec2::new(-end, BASE),
        Vec2::new(end, BASE),
        Vec2::new(end, HOLDER_HEIGHT[0]),
        Vec2::new(end - HOLDER_SLANT, HOLDER_HEIGHT[1]),
        Vec2::new(-end, HOLDER_HEIGHT[1]),
    ];
    walls(&side, HOLDER_ROOM)
}

/// What the shoe and the holder are made of.
struct Looks {
    wood: TextureId,
    gold: TextureId,
    pane: TextureId,
    edge: TextureId, // The edges of the glass catch more light.
}

impl Looks {
    /// Makes the gold and the glass. The wood is the same as at the rim of the table.
    fn load(engine: &mut Engine, wood: TextureId) -> Looks {
        let gold = engine.solid_texture(GOLD);
        engine.set_shine(gold, light::GOLD_SHINE);
        let mut glass = |color, cover| {
            let texture = engine.glass_texture(color, cover);
            engine.set_shine(texture, light::GLASS_SHINE);
            texture
        };
        Looks {
            wood,
            gold,
            pane: glass([205, 232, 232], 0.06),
            edge: glass([225, 250, 248], 0.55),
        }
    }

    /// A base of this size with its golden line and its walls.
    fn stand(&self, engine: &mut Engine, size: Vec2, walls: Vec<Face>) -> [Object; 4] {
        let end = Vec2::X * size.y / 2.0;
        let base = part(&upright(-end, end + Vec2::Y * BASE), size.x, 0.0);

        let end = end + Vec2::X * LINE_OUT;
        let [low, high] = LINE.map(|height| Vec2::Y * height);
        let width = size.x + 2.0 * LINE_OUT;
        let line = part(&upright(low - end, high + end), width, 0.0);

        let (edges, panes): (Vec<Face>, Vec<Face>) = walls.into_iter().partition(is_narrow);
        [
            shape(&base, WOOD_TINT, on_wood).object(engine, "base", self.wood),
            shape(&line, Vec3::ONE, plain).object(engine, "golden line", self.gold),
            shape(&panes, Vec3::ONE, plain).object(engine, "glass", self.pane),
            shape(&edges, Vec3::ONE, plain).object(engine, "edges of the glass", self.edge),
        ]
    }
}

/// How many cards the block with this number has: 1, 2, 4, 8 and so on.
fn block_size(number: usize) -> usize {
    1 << number
}

/// Builds all blocks for one kind of stack. `outline` draws a block that is so thick, and `depth`
/// says how deep in the stack a corner is.
fn blocks(
    engine: &mut Engine,
    paper: TextureId,
    width: f32,
    outline: impl Fn(f32) -> [Vec2; 4],
    depth: impl Fn(Vec3) -> f32,
) -> [Object; BLOCKS] {
    array::from_fn(|number| {
        let thickness = block_size(number) as f32 * CARD;
        let block = part(&outline(thickness), width, 0.0);
        let image = |corner| Vec2::new(depth(corner) / PAPER_TILE, 0.0);
        shape(&block, Vec3::ONE, image).object(engine, "cards", paper)
    })
}

/// A stack of `count` cards or chips: 100 cards are the blocks 64, 32, 4. `place` says where a block
/// goes that comes after so many cards.
pub fn stack(blocks: &[Object], count: usize, place: impl Fn(usize) -> Mat4) -> Vec<Object> {
    let mut objects = Vec::new();
    let mut done = 0;
    for (number, block) in blocks.iter().enumerate().rev() {        // The biggest one that still fits comes next. So most of the stack stays the same when a card comes or goes.
        let size = block_size(number);
        if count - done >= size {
            objects.push(moved(*block, place(done)));
            done += size;
        }
    }
    objects
}

/// The same object somewhere else.
pub fn moved(object: Object, by: Mat4) -> Object {
    Object {
        transform: by * object.transform,
        ..object
    }
}

/// Where the shoe stands. Its opening points to the middle of the table.
pub fn shoe() -> Pose {
    Pose::at(layout::SHOE).turned(Quat::from_rotation_y(layout::SHOE_TURN))
}

/// How the first card stands in the shoe, its back to the opening. New cards start here.
pub fn first_card() -> Pose {
    in_the_gap(FRONT)
}

/// How a card is on its way out of the shoe. `front` is where its lower edge is, seen from the side
/// like in the drawing. The farther out, the flatter it lies, so it fits through the gap.
fn in_the_gap(front: f32) -> Pose {
    let end = SHOE.y / 2.0 - INSET;
    let wall = Vec2::new(end - GLASS, BASE - AIR) + up(SLOT);   // The lowest corner of the front wall.
    let fits = (wall.y - BASE).atan2(front - wall.x);           // The steepest angle that still fits below it.
    let angle = fits.min(FRAC_PI_2 - LEAN);

    let lower = Vec2::new(front, BASE);
    let middle = lower + Vec2::new(-angle.cos(), angle.sin()) * cards::WIDTH / 2.0;
    let place = Vec3::new(0.0, middle.y, middle.x + CARD);     // A hair in front of the stack, so the two don't flicker.
    let on_its_side = Quat::from_rotation_y(FRAC_PI_2);
    let shoe = shoe();
    Pose {
        position: shoe.position + shoe.rotation * place,
        rotation: shoe.rotation * Quat::from_rotation_x(angle) * on_its_side,
    }
}

/// The way of a card from its place in the shoe through the gap, until it lies in front of it.
fn through_the_gap() -> Vec<Pose> {
    let step = OUT / STEPS as f32;
    (0..=STEPS)
        .map(|number| in_the_gap(FRONT + step * number as f32))
        .collect()
}

/// How a card lies on top of `used` cards in the holder.
pub fn on_top_of(used: usize) -> Pose {
    Pose::at(layout::DISCARD_PILE + Vec3::Y * (BASE + CARD * (used + 1) as f32))
}

/// A pile of cards in the holder.
pub fn in_the_holder() -> Pile {
    Pile::new(Pose::at(layout::DISCARD_PILE + Vec3::Y * BASE))
}

/// A pile of `count` cards in the shoe. Its highest card is the first one behind the opening.
pub fn in_the_shoe(count: usize) -> Pile {
    // Leaning cards stand farther apart than they are thick.
    let step = shoe().rotation * Vec3::Z * CARD / LEAN.cos();
    let mut bottom = first_card();
    bottom.position -= step * count as f32 + shoe().rotation * Vec3::Z * CARD;
    Pile { bottom, step }
}

/// The way along the leaning cards out of the shoe, until they are above its walls.
pub fn above_the_shoe() -> Vec3 {
    let up = up(RISE);
    shoe().rotation * Vec3::new(0.0, up.y, up.x)
}

/// A soft curve between two poses, made of `steps` pieces. It leaves in the direction of `bend` and
/// arrives from there, but never gets quite as far.
fn curve(from: Pose, bend: Vec3, to: Pose, steps: usize) -> Vec<Pose> {
    let pose = |number: usize| {
        let part = number as f32 / steps as f32;
        let leaving = from.position.lerp(bend, part);
        let arriving = bend.lerp(to.position, part);
        Pose {
            position: leaving.lerp(arriving, part),
            ..Pose::between(from, to, part)
        }
    };
    (1..=steps).map(pose).collect()
}

/// The way of a new card: through the gap, a bit straight ahead, and in a curve to its place. `to` is
/// how it would lie there face up. It comes out face down. If it `turns`, the edge that leaves the shoe
/// last goes up and forward, and after `TURNED` meters the card is face up.
pub fn way_out(to: Pose, turns: bool) -> Vec<Pose> {
    let gap = through_the_gap();
    let outside = gap[STEPS];
    let ahead = shoe().rotation * Vec3::Z;
    let curve = curve(outside, outside.position + ahead * BEND, to, 4 * STEPS);
    let (mut here, mut gone) = (outside.position, 0.0);
    let on_the_table = curve.into_iter().map(|pose| {
        gone += here.distance(pose.position);
        here = pose.position;
        let part = if turns { (gone / TURNED).min(1.0) } else { 0.0 };
        // Upright it stands on its lower edge, so its middle is half its width higher.
        let higher = cards::WIDTH / 2.0 * (PI * part).sin();
        let turn = cards::face_down().slerp(Quat::IDENTITY, part);
        Pose {
            position: pose.position + Vec3::Y * higher,
            ..pose.turned(turn)
        }
    });
    let in_the_gap = gap.iter().map(|pose| pose.turned(cards::face_down()));
    in_the_gap.chain(on_the_table).collect()
}

/// The way back into the shoe, from the place in front of the gap to the first place in the shoe.
pub fn way_back() -> Vec<Pose> {
    let mut way = through_the_gap();
    way.reverse();
    way
}

/// The way of a used card into the holder. It comes in from the front, where no wall is.
pub fn way_into_the_holder(from: Pose, to: Pose) -> Vec<Pose> {
    let before = Pose {
        position: to.position + Vec3::Z * (HOLDER.y + cards::LENGTH) / 2.0,
        ..to
    };
    curve(from, before.position + Vec3::Z * BEND, before, STEPS)
}

/// How many cards the shoe and the holder show right now.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Stock {
    pub left: usize, // The cards in the shoe,
    pub cut: usize,  // how many of them are behind the cut card,
    pub used: usize, // and the cards in the holder.
}

/// The shoe and the holder, ready to be drawn with any number of cards.
pub struct DealingShoe {
    stands: Vec<Object>,        // The bases with their walls; they never change.
    leaning: [Object; BLOCKS],  // The cards for the shoe
    lying: [Object; BLOCKS],    // and for the holder.
    weight: Object,             // Pushes the cards in the shoe to the front.
    cut_card: Object,           // Shows when the cards will be shuffled.
    singles: [Object; SINGLES], // The cards while they are shuffled,
    lying_cut_card: Object,     // and the cut card then.
}

impl DealingShoe {
    /// Builds all parts. `wood` is the texture of the table's rim.
    pub fn load(engine: &mut Engine, wood: TextureId) -> DealingShoe {
        let looks = Looks::load(engine, wood);
        let paper = engine
            .load_tiles(assets::path("textures/card-edges.png"))
            .expect("could not load the edges of the cards");
        let yellow = engine.solid_texture([240, 200, 30]);

        // The bases and walls go to their places right away.
        let mut stands = Vec::new();
        let place = shoe().matrix();
        let parts = looks.stand(engine, SHOE, shoe_walls());
        stands.extend(parts.map(|object| moved(object, place)));
        let place = Mat4::from_translation(layout::DISCARD_PILE);
        let parts = looks.stand(engine, HOLDER, holder_walls());
        stands.extend(parts.map(|object| moved(object, place)));

        // The cards in the shoe lean, so the ones further up are deeper in the stack.
        let front = Vec2::new(FRONT, BASE);
        let leaning_cards = |thick: f32| leaning(front, thick / LEAN.cos(), cards::WIDTH);
        let slanted = |corner: Vec3| -corner.z - corner.y * LEAN.tan();
        // The ones in the holder lie flat, one above the other.
        let end = Vec2::X * cards::LENGTH / 2.0;
        let lying_cards = |thick: f32| upright(-end, end + Vec2::Y * thick);
        let height = |corner: Vec3| corner.y;

        let weight = leaning(front, WEIGHT.x, WEIGHT.y);
        let weight = part(&weight, cards::LENGTH, 0.0);
        let cut_card = leaning(front, CUT_CARD, cards::WIDTH + CUT_CARD_OUT);
        let cut_card = part(&cut_card, cards::LENGTH, 0.0);

        // A hair longer than the others, so its edges don't flicker with theirs.
        let half = Vec2::X * (cards::LENGTH / 2.0 + CARD);
        let lying = upright(-half, half + Vec2::Y * CUT_CARD);
        let lying = part(&lying, cards::WIDTH, 0.0);
        let single = part(&lying_cards(CARD), cards::WIDTH, 0.0);
        let singles = array::from_fn(|number| {
            let start = number as f32 / SINGLES as f32;
            let image = |corner| Vec2::new(height(corner) / PAPER_TILE + start, 0.0);
            shape(&single, Vec3::ONE, image).object(engine, "card", paper)
        });
        DealingShoe {
            stands,
            leaning: blocks(engine, paper, cards::LENGTH, leaning_cards, slanted),
            lying: blocks(engine, paper, cards::WIDTH, lying_cards, height),
            weight: shape(&weight, WOOD_TINT, on_wood).object(engine, "weight", looks.wood),
            cut_card: shape(&cut_card, Vec3::ONE, plain).object(engine, "cut card", yellow),
            singles,
            lying_cut_card: shape(&lying, Vec3::ONE, plain).object(engine, "cut card", yellow),
        }
    }

    /// Everything at its place, with as many cards as `stock` says, and the cards that are being
    /// shuffled.
    pub fn objects(
        &self,
        cards: &Cards,
        stock: Stock,
        shuffling: Option<&Shuffling>,
    ) -> Vec<Object> {
        let Stock { left, cut, used } = stock;
        let mut objects = self.stands.clone();
        if let Some(shuffling) = shuffling {
            objects.extend(self.shuffled(cards, shuffling));
        }
        let coming = shuffling.map_or(0, Shuffling::cards);
        let weight = shuffling.map_or(left as f32, Shuffling::weight);

        let (shoe, step) = (shoe().matrix(), Vec3::NEG_Z * CARD / LEAN.cos());
        let place = |count: f32| shoe * Mat4::from_translation(step * count);
        let behind = |count: usize| place(count as f32);
        objects.extend(stack(&self.leaning, left, behind));
        objects.push(moved(self.weight, place(weight + 1.0)));
        if left > 0 {
            objects.push(cards.back(first_card().matrix()));
        }
        // It can also be among the cards that are still coming.
        let before = (left + coming).saturating_sub(cut);
        if (1..=left).contains(&before) {
            objects.push(moved(self.cut_card, behind(before)));
        }

        let (holder, step) = (layout::DISCARD_PILE + Vec3::Y * BASE, Vec3::Y * CARD);
        let above = |count: usize| Mat4::from_translation(holder + step * count as f32);
        objects.extend(stack(&self.lying, used, above));
        if used > 0 {
            objects.push(cards.back(on_top_of(used).matrix()));
        }
        objects
    }

    /// The cards on their way and the cut card.
    fn shuffled(&self, cards: &Cards, shuffling: &Shuffling) -> Vec<Object> {
        // The highest ones come first. They hide the others, and what is hidden costs almost no time.
        let mut parts: Vec<(usize, Part)> = shuffling.parts().enumerate().collect();
        let height = |part: &Part| part.pile.bottom.position.y;
        parts.sort_by(|(_, a), (_, b)| height(b).total_cmp(&height(a)));

        let mut objects = Vec::new();
        for (number, card) in parts {
            let place = card.pile.matrix();
            let above = place * Mat4::from_translation(Vec3::Y * CARD * 2.0);
            let back = card.shows_back.then(|| cards.back(above));
            let single = moved(self.singles[number * 7 % SINGLES], place);
            objects.extend(back.into_iter().chain([single]).map(|object| Object {
                thing: Some(("shuffled card", number)),
                ..object
            }));
        }
        if let Some(place) = shuffling.cut_card() {
            let mut cut_card = moved(self.lying_cut_card, place.matrix());
            cut_card.thing = Some(("cut card", 0));
            objects.push(cut_card);
        }
        objects
    }
}

/// True for a point in one of the walls of the holder or in its base.
#[cfg(test)]
pub fn hits_the_holder(point: Vec3) -> bool {
    let place = point - layout::DISCARD_PILE;
    let back = HOLDER.y / 2.0 - INSET;
    let [front_height, back_height] = HOLDER_HEIGHT;
    // How high the side walls are here: lower and lower towards the front.
    let slant = (back - place.z) / HOLDER_SLANT;
    let height = front_height + (back_height - front_height) * slant.clamp(0.0, 1.0);
    let from_middle = place.x.abs() - HOLDER_ROOM / 2.0;
    let in_side = (0.0..GLASS).contains(&from_middle) && place.z.abs() < back;
    let in_back = (-back..GLASS - back).contains(&place.z) && from_middle < GLASS;
    let on_base = place.x.abs() < HOLDER.x / 2.0 && place.z.abs() < HOLDER.y / 2.0;
    (in_side && place.y < height)
        || (in_back && place.y < back_height)
        || (on_base && place.y < BASE - 1e-4)
}

/// True for a point in one of the walls of the shoe or in its base.
#[cfg(test)]
pub fn hits_the_shoe(point: Vec3) -> bool {
    let place = shoe().rotation.inverse() * (point - layout::SHOE);
    let back = INSET - SHOE.y / 2.0;
    let from_middle = place.x.abs() - SHOE_ROOM / 2.0;
    // The front wall leans, so its place depends on the height.
    let front = -back - (place.y - BASE) * LEAN.tan();
    let low = BASE + up(SLOT).y;
    let top = BASE + up(SHOE_HEIGHT[0]).y;
    // From the top of the front wall the side walls go up to the back.
    let part = (place.z - back) / (-back - up(SHOE_HEIGHT[0]).y * LEAN.tan() - back);
    let side = SHOE_HEIGHT[1] + (top - SHOE_HEIGHT[1]) * part;
    let in_side = (0.0..GLASS).contains(&from_middle)
        && (back..front).contains(&place.z)
        && place.y < side.min(SHOE_HEIGHT[1]);
    let in_back = (back..back + GLASS).contains(&place.z) && place.y < SHOE_HEIGHT[1];
    let in_front = (front - GLASS..front).contains(&place.z) && (low..top).contains(&place.y);
    let on_base = place.x.abs() < SHOE.x / 2.0 && place.z.abs() < SHOE.y / 2.0;
    in_side || ((in_back || in_front) && from_middle < GLASS) || (on_base && place.y < BASE - 1e-4)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::layout::CAMERA_EYE;

    /// All cards of the shoe: six decks.
    const ALL: usize = 6 * 52;

    /// Twice the area of a face, in the direction it looks in.
    fn front(face: &Face) -> Vec3 {
        let next = face.iter().cycle().skip(1);
        face.iter().zip(next).map(|(a, b)| a.cross(*b)).sum()
    }

    #[test]
    fn every_part_is_closed_and_looks_outward() {
        let mut parts = vec![part(&leaning(Vec2::ZERO, 0.02, 0.06), 0.09, 0.01)];
        parts.push(shoe_walls());
        parts.push(holder_walls());
        for part in &parts {
            // In a closed shape all directions cancel each other out.
            let all: Vec3 = part.iter().map(front).sum();
            assert!(all.length() < 1e-7, "{all}");
        }
        let faces = &parts[0];
        let middle = faces.iter().flatten().sum::<Vec3>() / (4 * faces.len()) as f32;
        for face in faces {
            assert!(front(face).dot(face[0] - middle) > 0.0);
        }
    }

    #[test]
    fn all_cards_fit_into_the_shoe_and_the_holder() {
        // The weight stands behind the cards; its top reaches the farthest back.
        let cards = ALL as f32 * CARD / LEAN.cos();
        let back = FRONT - cards - WEIGHT.x + up(WEIGHT.y).x;
        assert!(back > INSET + GLASS - SHOE.y / 2.0);
        assert!(FRONT < SHOE.y / 2.0 - INSET - GLASS / LEAN.cos());
        assert!((0..BLOCKS).map(block_size).sum::<usize>() >= ALL);
        // The shoe is shuffled when at least 52 cards are left.
        let pile = BASE + (ALL - 52) as f32 * CARD;
        assert!(pile < HOLDER_HEIGHT[1] + 0.005);
    }

    /// The lower edge of a card and its upper one, seen from the side of the shoe.
    fn from_the_side(card: Pose) -> [Vec2; 2] {
        let shoe = shoe();
        let edge = |side: f32| {
            let corner = card.position + card.rotation * Vec3::X * side * cards::WIDTH / 2.0;
            let place = shoe.rotation.inverse() * (corner - shoe.position);
            Vec2::new(place.z, place.y)
        };
        let [a, b] = [edge(1.0), edge(-1.0)];
        if a.x > b.x { [a, b] } else { [b, a] }
    }

    #[test]
    fn a_card_slides_through_the_gap_and_never_through_the_glass() {
        let foot = Vec2::new(SHOE.y / 2.0 - INSET, BASE);
        let edge = foot + up(SLOT);
        // The two lower corners of the front wall, and one higher up.
        let glass = [
            edge,
            edge - Vec2::X * GLASS,
            edge - Vec2::X * GLASS + up(0.03),
        ];
        for step in 0..=200 {
            let front = FRONT + OUT * step as f32 / 200.0;
            let [lower, upper] = from_the_side(in_the_gap(front));
            assert!(lower.y > BASE - 1e-5 && upper.y > BASE);
            for corner in glass {
                if corner.x < upper.x || corner.x > lower.x {
                    continue;
                }
                let part = (corner.x - upper.x) / (lower.x - upper.x);
                let card = upper.lerp(lower, part);
                assert!(card.y < corner.y, "{front}: {card} hits {corner}");
            }
        }
        // At the end all of it is outside.
        let [_, upper] = from_the_side(in_the_gap(FRONT + OUT));
        assert!(upper.x > edge.x);
    }

    #[test]
    fn the_ways_start_and_end_where_they_should() {
        let close = |a: Pose, b: Pose| {
            assert!(a.position.distance(b.position) < 1e-5, "{a:?} {b:?}");
            assert!(a.rotation.angle_between(b.rotation) < 1e-2, "{a:?} {b:?}");
        };
        let place = Pose::at(layout::player_card(1, 0, 0));
        for (turns, lies) in [(true, place), (false, place.turned(cards::face_down()))] {
            let out = way_out(place, turns);
            close(out[0], first_card().turned(cards::face_down()));
            close(out[out.len() - 1], lies);
        }
        let back = way_back();
        close(back[back.len() - 1], first_card());
        // In front of the holder a card is completely outside, and straight already.
        let pile = on_top_of(100);
        let before = *way_into_the_holder(place, pile).last().unwrap();
        close(
            Pose {
                position: pile.position,
                ..before
            },
            pile,
        );
        let gap = before.position.z - cards::LENGTH / 2.0 - pile.position.z;
        assert!(gap > HOLDER.y / 2.0 - 1e-5);
    }

    #[test]
    fn the_first_card_shows_the_player_its_back() {
        let card = first_card();
        let seen = card.rotation * Vec3::Y;
        assert!(seen.dot((CAMERA_EYE - card.position).normalize()) > 0.8);
        // It stands on the base, on its long side.
        let lowest = card.position.y - cards::WIDTH / 2.0 * LEAN.cos();
        assert!((lowest - BASE).abs() < 1e-5);
        assert!((card.rotation * Vec3::Z).y.abs() < 1e-5);
    }
}
