//! The dealer's chip tray: a wooden box with a groove for each color. The chips stand in it on edge.
//!
//! The box starts as a line, seen from the front: up at the left, down and up through every groove, and down
//! at the right. Then the line is pulled to the back.

use std::array;
use std::f32::consts::{FRAC_PI_2, PI};

use loadoutlab_engine::glam::{Mat4, Quat, Vec2, Vec3};
use loadoutlab_engine::{Engine, Object, Pose, TextureId};

use crate::chips::{COLORS, Chips, HEIGHT, RADIUS};
use crate::dealing_shoe::{
    Face, GOLD, LINE_OUT, moved, on_wood, part, plain, shape, stack, upright,
};
use crate::furniture::{Shape, WOOD_TINT};
use crate::{layout, light};

const ROOM: f32 = 0.0007;                    // So much wider than a chip is its groove, on every side.
const GROOVE: f32 = RADIUS + ROOM;          // The radius of a groove.
const STEP: f32 = 0.0432;                   // From one groove to the next.
const MIDDLE: f32 = 0.0217;                 // How high the middle of the grooves is,
const TOP: f32 = 0.0185;                    // and how high the wood is. More than half of a chip looks out.
const FOOT: f32 = -0.04;                    // The box goes down into the table, so no gap shows when it slants.
const SIDE: f32 = 0.003;                    // The wood beside the outer grooves,
const BOARD: f32 = 0.004;                   // and how thick the boards at the front and at the back are.
const SLANT: f32 = 7.5 / 180.0 * PI;        // The back is higher, so the player sees more of the chips.
const LINE: [f32; 2] = [0.0125, 0.0137];    // Where the golden line starts and ends.
const BENDS: usize = 16;                    // A groove is made of this many flat pieces.

const ROLLS: usize = 5;                     // Rows are made of rolls with 1, 2, 4, 8 and 16 chips.
const SEGMENTS: usize = 24;                  // The edge of a chip is made of this many flat pieces.
const HIDDEN: f32 = 20.0 / 180.0 * PI;        // It goes this far below its middle. The rest is hidden in the groove.
const BEVEL: f32 = 0.0003;                  // So much the edge if a chip is rounded.
const SEAM: Vec3 = Vec3::splat(0.55);       // Between two chips it is darker.
const EDGE: f32 = 0.47;                     // Where the edge if a chip is in its image, seen from the middle.

pub const SIZE: Vec2 = Vec2::new(COLORS as f32 * STEP + 2.0 * SIDE, 0.095); // The width and the length of the box.
pub const HIGHEST: f32 = 0.054;             // How high the chips at the back reach.
const START: [usize; COLORS] = [20, 16, 22, 15, 18, 11, 10]; // How many chips every color has at first.
const FEWEST: usize = 4;                    // A row never gets shorter than this,
const MOST: usize = 24;                     // and never longer.

/// How far a row is from the middle of the tray. Row 0 is the one at the left.
fn aside(color: usize) -> f32 {
    STEP * (color as f32 - (COLORS - 1) as f32 / 2.0)
}

/// The line over the whole box, seen from the front, from the left to the right.
fn outline() -> Vec<Vec2> {
    let end = SIZE.x / 2.0;
    let mut line = vec![Vec2::new(-end, FOOT), Vec2::new(-end, TOP)];
    let start = ((MIDDLE - TOP) / GROOVE).asin();       // The wood ends below the middle of a groove, so it is a bit less half a circle.
    for color in 0..COLORS {
        let middle = Vec2::new(aside(color), MIDDLE);
        for bend in 0..=BENDS {
            let part = bend as f32 / BENDS as f32;
            let angle = PI + start + (PI - 2.0 * start) * part;
            line.push(middle + Vec2::from_angle(angle) * GROOVE);
        }
    }
    line.extend([Vec2::new(end, TOP), Vec2::new(end, FOOT)]);
    line
}

/// Pulls a line from the front to the back. Every piece of it becomes a face.
fn pulled(line: &[Vec2], front: f32, back: f32) -> Vec<Face> {
    line.windows(2)
        .map(|piece| {
            let (here, next) = (piece[0], piece[1]);
            vec![
                here.extend(front),
                next.extend(front),
                next.extend(back),
                here.extend(back),
            ]
        })
        .collect()
}

/// The Wooden box: the grooves, and a board at both ends.
fn wooden_box() -> Vec<Face> {
    let board = |back: f32| upright(Vec2::new(back, FOOT), Vec2::new(back + BOARD, TOP));
    let mut faces = pulled(&outline(), -BOARD, BOARD - SIZE.y);
    faces.extend(part(&board(-BOARD), SIZE.x, 0.0));
    faces.extend(part(&board(-SIZE.y), SIZE.x, 0.0));
    faces
}

/// So many chips one after the other, as a single shape. Only what looks out of a groove is there: no ends
/// and no lower side.
fn roll(count: usize) -> Shape {
    let mut roll = Shape::default();
    let mut arc = |z: f32, radius: f32, tint: Vec3| {
        for number in 0..=SEGMENTS {
            let part = number as f32 / SEGMENTS as f32;
            let way = Vec2::from_angle((PI + 2.0 * HIDDEN) * part - HIDDEN);
            let image = Vec2::splat(0.5) + Vec2::new(way.x, -way.y) * EDGE;
            roll.corner((way * radius).extend(z), image, tint);
        }
    };
    for chip in 0..count {
        let back = chip as f32 * HEIGHT;
        arc(back, RADIUS - BEVEL, SEAM);
        arc(back + BEVEL, RADIUS, Vec3::ONE);
        arc(back + HEIGHT - BEVEL, RADIUS, Vec3::ONE);
    }
    arc(count as f32 * HEIGHT, RADIUS - BEVEL, SEAM);

    // Every arc is joined to the next one.
    let corner = |arc: usize, number: usize| (arc * (SEGMENTS + 1) + number) as u16;
    for arc in 0..3 * count {
        for number in 0..SEGMENTS {
            roll.face([
                corner(arc, number),
                corner(arc, number + 1),
                corner(arc + 1, number + 1),
                corner(arc + 1, number),
            ]);
        }
    }
    roll
}

/// Where the tray stands: the middle of its front edge. Everything in it slants with it.
fn tray() -> Pose {
    Pose::at(layout::CHIP_TRAY).turned(Quat::from_rotation_x(SLANT))
}

/// The back of a chip that has so many other behind it in its row.
fn behind(color: usize, count: usize) -> Vec3 {
    let back = BOARD - SIZE.y + count as f32 * HEIGHT;
    Vec3::new(aside(color), MIDDLE - ROOM, back)
}

/// How a single chip stands in its row, with its face to the player.
pub fn place(color: usize, count: usize) -> Pose {
    let tray = tray();
    let middle = behind(color, count) + Vec3::Z * HEIGHT / 2.0;
    Pose {
        position: tray.position + tray.rotation * middle,
        ..tray.turned(Quat::from_rotation_x(FRAC_PI_2))
    }
}

/// How far a chip goes up out of its groove. Then it is above all others.
const ABOVE: f32 = 0.045;
/// The way of a chip over the table is a curve through this many places.
const PLACES: usize = 24;

/// The way of a chip from the table into the tray: straight up, in a curve above its groove, and then
/// straight down. `to` is its place there.
pub fn way_in(from: Pose, to: Pose) -> Vec<Pose> {
    let up = tray().rotation * Vec3::Y * ABOVE;
    let above = Pose {
        position: to.position + up,
        ..to
    };
    // It leaves towards the first bend and arrives from the second one, but never gets quite as far.
    let bends = [from.position + Vec3::Y * ABOVE, above.position + up];
    let pose = |number: usize| {
        let part = number as f32 / PLACES as f32;
        let one = from.position.lerp(bends[0], part);
        let two = bends[0].lerp(bends[1], part);
        let three = bends[1].lerp(above.position, part);
        Pose {
            position: one.lerp(two, part).lerp(two.lerp(three, part), part),
            ..Pose::between(from, above, part)
        }
    };
    (1..=PLACES).map(pose).collect()
}

/// The way out of the tray to the table: the same one backwards.
pub fn way_out(from: Pose, to: Pose) -> Vec<Pose> {
    let mut way = way_in(to, from);
    way.reverse();
    way
}

/// How big the number on a chip is, from 0 to 1. The chips in the tray have none, so it grows while
/// a chip comes out of its groove.
pub fn number_size(chip: Pose) -> f32 {
    let tray = tray();
    let place = tray.rotation.inverse() * (chip.position - tray.position);
    let is_beside = place.x.abs() > SIZE.x / 2.0 || !(-SIZE.y..0.0).contains(&place.z);
    if is_beside {
        return 1.0;
    }
    // Rounding must not leave a tiny number on a chip that stands in its row.
    let out = (place.y - (MIDDLE - ROOM)) / ABOVE;
    if out < 1e-3 { 0.0 } else { out.min(1.0) }
}

/// How many chips stand in every row right now.
#[derive(Debug, Clone, PartialEq)]
pub struct Rows([usize; COLORS]);

impl Rows {
    /// The rows at the start of the program. They aren't saved.
    pub fn new() -> Rows {
        Rows(START)
    }

    /// The front chip leaves its row. Returns where it stood.
    pub fn take(&mut self, color: usize) -> Pose {
        let count = &mut self.0[color];
        let place = place(color, *count - 1);
        *count = (*count - 1).max(FEWEST);
        place
    }

    /// Where the next chip lands while `coming` others are still on their way into the row. Before a
    /// full row there is room for one more.
    pub fn landing(&self, color: usize, coming: usize) -> Pose {
        place(color, (self.0[color] + coming).min(MOST))
    }

    /// Where a chip stands once it belongs to its row. In a full row it is the place of the front
    /// chip, so it disappears in that one.
    pub fn front(&self, color: usize) -> Pose {
        place(color, self.0[color].min(MOST - 1))
    }

    /// A chip has arrived at the front of its row.
    pub fn add(&mut self, color: usize) {
        self.0[color] = (self.0[color] + 1).min(MOST);
    }
}

/// The tray and the shapes for its chips.
pub struct ChipTray {
    stand: [Object; 2],         // The box and its golden line.
    rolls: [[Object; ROLLS]; COLORS],   // For every color the same shapes.
}

impl ChipTray {
    /// Builds all parts. `wood` is the texture of the table's rim.
    pub fn load(engine: &mut Engine, wood: TextureId, chips: &Chips) -> ChipTray {
        let gold = engine.solid_texture(GOLD);
        engine.set_shine(gold, light::GOLD_SHINE);
        // Only the front of the line: its upper side is so narrow that it would sparkle.
        let ([low, high], end) = (LINE, SIZE.x / 2.0);
        let line = [(-end, low), (end, low), (end, high), (-end, high)]
            .map(|(x, y)| Vec3::new(x, y, LINE_OUT))
            .to_vec();
        let stand = [
            shape(&wooden_box(), WOOD_TINT, on_wood).object(engine, "chip tray", wood),
            shape(&[line], Vec3::ONE, plain).object(engine, "golden line", gold),
        ];
        let rolls: [Object; ROLLS] =
            array::from_fn(|number| roll(1 << number).object(engine, "roll of chips", wood));
        ChipTray {
            stand: stand.map(|object| moved(object, tray().matrix())),
            rolls: array::from_fn(|color| {
                rolls.map(|roll| Object {
                    texture: chips.face(color),
                    ..roll
                })
            }),
        }
    }

    /// The tray with so many chips of every color.
    pub fn objects(&self, chips: &Chips, rows: &Rows) -> Vec<Object> {
        let mut objects = self.stand.to_vec();
        let tray = tray().matrix();
        for (color, count) in rows.0.into_iter().enumerate() {
            // Only the face of the first chip shows, so it is a real one. The others are rolls.
            let roll = |count: usize| tray * Mat4::from_translation(behind(color, count));
            objects.extend(stack(&self.rolls[color], count - 1, roll));
            objects.extend(chips.blank(color, place(color, count - 1)));
        }
        objects
    }
}

/// True for a point in the tray, or where the chips of a full row are.
#[cfg(test)]
pub fn hits(point: Vec3) -> bool {
    let tray = tray();
    let place = tray.rotation.inverse() * (point - tray.position);
    place.x.abs() < SIZE.x / 2.0
        && (-SIZE.y..0.0).contains(&place.z)
        && (FOOT..MIDDLE + RADIUS).contains(&place.y)
}

/// True for a point in the wood of the tray or in one of these chips. What only touches isn't in it.
#[cfg(test)]
pub fn is_inside(point: Vec3, rows: &Rows) -> bool {
    let tray = tray();
    let place = tray.rotation.inverse() * (point - tray.position);
    if place.x.abs() > SIZE.x / 2.0 || !(-SIZE.y..0.0).contains(&place.z) {
        return false;
    }
    // Every point belongs to the groove whose middle is closest.
    let color = ((place.x / STEP + (COLORS - 1) as f32 / 2.0).round()).clamp(0.0, 6.0) as usize;
    let beside = place.x - aside(color);
    let in_a_board = place.z > -BOARD || place.z < BOARD - SIZE.y;
    let floor = if in_a_board || beside.abs() >= GROOVE {
        TOP
    } else {
        TOP.min(MIDDLE - (GROOVE * GROOVE - beside * beside).sqrt())
    };
    let row = behind(color, rows.0[color]);
    let from_middle = Vec2::new(beside, place.y - row.y).length();
    let gap = 1e-4;
    place.y < floor - gap || (from_middle < RADIUS - gap && place.z < row.z - gap)
}

#[cfg(test)]
impl Rows {
    pub fn count(&self, color: usize) -> usize {
        self.0[color]
    }

    /// Every row with so many chips.
    pub fn all(count: usize) -> Rows {
        Rows([count; COLORS])
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cards;
    use crate::dealing_shoe::{hits_the_holder, hits_the_shoe};
    use loadoutlab_engine::{Move, Mover};

    /// Twice the area of a face, in the direction it looks in.
    fn front(face: &Face) -> Vec3 {
        let next = face.iter().cycle().skip(1);
        face.iter().zip(next).map(|(a, b)| a.cross(*b)).sum()
    }

    #[test]
    fn all_wood_looks_up_or_away_from_the_box() {
        for face in pulled(&outline(), 0.0, -SIZE.y) {
            let (front, middle) = (front(&face), face.iter().sum::<Vec3>() / 4.0);
            let is_side = (middle.x.abs() - SIZE.x / 2.0).abs() < 1e-6;
            // In a groove the steepest pieces are almost upright, so they look up only a little.
            let outward = if is_side { front.x * middle.x } else { front.y };
            assert!(outward > 0.0, "{middle}");
        }
    }

    #[test]
    fn the_box_has_no_gap_above_the_cloth() {
        let tray = tray();
        for z in [0.0, -SIZE.y] {
            let bottom = tray.position + tray.rotation * Vec3::new(0.0, FOOT, z);
            assert!(bottom.y < 0.0, "{bottom}");
        }
    }

    #[test]
    fn a_groove_is_a_bit_wider_than_a_chip() {
        for color in 0..COLORS {
            let middle = behind(color, 0).truncate();
            for corner in outline() {
                assert!(corner.distance(middle) > RADIUS - 1e-5, "{color}: {corner}");
            }
        }
        // More than half of a chip looks out, and no roll ends above the wood.
        let start = ((MIDDLE - TOP) / GROOVE).asin();
        assert!(TOP < MIDDLE - ROOM && start < HIDDEN);
    }

    #[test]
    fn rows_fit_into_the_tray_and_rolls_have_no_gaps() {
        assert!((0..ROLLS).map(|number| 1 << number).sum::<usize>() >= MOST);
        assert!(START.iter().all(|&count| (FEWEST..=MOST).contains(&count)));
        assert!(behind(0, MOST).z < -BOARD);
        for count in 1..=16 {
            let roll = roll(count);
            let ends = roll.vertices.iter().map(|corner| corner.position[2]);
            let long = ends.fold(0.0, f32::max);
            assert!((long - count as f32 * HEIGHT).abs() < 1e-6);
        }
    }

    #[test]
    fn a_roll_looks_outward() {
        let roll = roll(2);
        for corners in roll.indices.chunks(3) {
            let [a, b, c] = [0, 1, 2]
                .map(|number| Vec3::from(roll.vertices[corners[number] as usize].position));
            let front = (b - a).cross(c - a);
            assert!(front.dot(((a + b + c) / 3.0).with_z(0.0)) > 0.0);
        }
    }

    #[test]
    fn a_single_chip_stands_where_its_roll_is() {
        for color in 0..COLORS {
            let (place, tray) = (place(color, 5), tray());
            let middle = (behind(color, 5) + behind(color, 6)) / 2.0;
            let there = tray.position + tray.rotation * middle;
            assert!(place.position.distance(there) < 1e-6);
            // Its face looks along the row to the player, and its image isn't upside down.
            assert!((place.rotation * Vec3::Y).distance(tray.rotation * Vec3::Z) < 1e-5);
            assert!((place.rotation * Vec3::NEG_Z).y > 0.9);
        }
    }

    #[test]
    fn rows_never_get_empty_or_too_full() {
        for color in 0..COLORS {
            let mut rows = Rows::new();
            for _ in 0..50 {
                let stood = rows.take(color);
                assert!(stood == rows.front(color) || rows.0[color] == FEWEST);
            }
            assert_eq!(rows.0[color], FEWEST);
            for _ in 0..50 {
                rows.add(color);
            }
            assert_eq!(rows.0[color], MOST);
            // Even the chip that comes into a full row fits before the board.
            let last = rows.landing(color, 5);
            assert_eq!(last, place(color, MOST));
            assert!(behind(color, MOST + 1).z < -BOARD);
        }
    }

    #[test]
    fn only_a_chip_outside_of_its_groove_has_a_number() {
        for color in 0..COLORS {
            for count in 0..=MOST {
                assert_eq!(number_size(place(color, count)), 0.0);
            }
            let from = Pose::at(layout::BETTING_SPOT + Vec3::Y * HEIGHT);
            assert_eq!(number_size(from), 1.0);
            // It gets smaller evenly on the way in and never jumps.
            let to = place(color, 12);
            let mut mover = Mover::new(from);
            mover.push(Move::to(to, 1.0).through(way_in(from, to)));
            let mut last = 1.0;
            while mover.is_moving() {
                mover.update(0.005);
                let size = number_size(mover.pose());
                assert!((last - 0.05..=last + 1e-6).contains(&size), "{last} {size}");
                last = size;
            }
            assert_eq!(last, 0.0);
        }
    }

    #[test]
    fn the_tray_has_the_place_for_itself() {
        let steps = |from: f32, to: f32| {
            let step = (to - from) / 60.0;
            (0..=60).map(move |number| from + step * number as f32)
        };
        let tray = tray();
        let mut highest = 0.0_f32;
        for x in steps(-SIZE.x / 2.0, SIZE.x / 2.0) {
            for z in steps(-SIZE.y, 0.0) {
                for y in steps(0.0, MIDDLE + RADIUS) {
                    let point = tray.position + tray.rotation * Vec3::new(x, y, z);
                    assert!(!hits_the_shoe(point) && !hits_the_holder(point), "{point}");
                    assert!(point.z > layout::CLOTH_BACK, "{point}");
                    highest = highest.max(point.y);
                }
            }
        }
        assert!((0.0..0.003).contains(&(HIGHEST - highest)), "{highest}");
        // The dealer's longest hand: six aces, a six and five more aces.
        for index in 0..12 {
            let card = layout::dealer_card(index);
            for x in steps(-cards::WIDTH / 2.0, cards::WIDTH / 2.0) {
                let back = card + Vec3::new(x, 0.0, -cards::LENGTH / 2.0);
                assert!(!hits(back), "{index}");
            }
        }
    }
}
