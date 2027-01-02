//! Soft round shapes, as if they were made of clay.
//!
//! A shape is a function that says how far a point is away from the surface: more than 0 outside, less than 0
//! inside. Two such numbers are easy to melt together or to cut from each other. At the end `mold` puts
//! triangles on the surface, `trim` cuts it along a line like cloth, and `hoop` bends a wire to a ring.

use std::array;
use std::f32::consts::TAU;

use loadoutlab_engine::glam::{Vec2, Vec3};

use crate::furniture::Shape;

/// The eight corners of a small cube, and which two of them every edge joins.
const CORNERS: [[usize; 3]; 8] = [
    [0, 0, 0],
    [1, 0, 0],
    [0, 1, 0],
    [1, 1, 0],
    [0, 0, 1],
    [1, 0, 1],
    [0, 1, 1],
    [1, 1, 1],
];
const EDGES: [[usize; 2]; 12] = [
    [0, 1],
    [2, 3],
    [4, 5],
    [6, 7],
    [0, 2],
    [1, 3],
    [4, 6],
    [5, 7],
    [0, 4],
    [1, 5],
    [2, 6],
    [3, 7],
];

/// How many sides the wire of a hoop has.
const HOOP_SIDES: u16 = 6;

/// A ball, or an egg: `size` is its radius in every direction. Far away from it the number is only roughly right.
pub fn ball(point: Vec3, middle: Vec3, size: Vec3) -> f32 {
    let from_middle = point - middle;
    let part = (from_middle / size).length();
    let steep = (from_middle / (size * size)).length();
    if steep < 1e-6 {
        -size.min_element()
    } else {
        part * (part - 1.0) / steep
    }
}

/// A stick with round ends. `thick` is its radius at the start and at the end.
pub fn stick(point: Vec3, from: Vec3, to: Vec3, thick: [f32; 2]) -> f32 {
    let (way, here) = (to - from, point - from);
    let part = (here.dot(way) / way.length_squared()).clamp(0.0, 1.0);
    here.distance(way * part) - (thick[0] + (thick[1] - thick[0]) * part)
}

/// A box with round edges. `half` is half its size, and `round` the radius of the edges.
pub fn pillow(point: Vec3, middle: Vec3, half: Vec3, round: f32) -> f32 {
    let beside = (point - middle).abs() - half + Vec3::splat(round);
    beside.max(Vec3::ZERO).length() + beside.max_element().min(0.0) - round
}

/// Melts two shapes together. Where they meet, `soft` meters of the edge get round.
pub fn melt(a: f32, b: f32, soft: f32) -> f32 {
    let part = (0.5 + 0.5 * (b - a) / soft).clamp(0.0, 1.0);
    b + (a - b) * part - soft * part * (1.0 - part)
}

/// What is left of the first shape without the second one. The new edge gets round, too.
pub fn cut(shape: f32, away: f32, soft: f32) -> f32 {
    -melt(-shape, away, soft)
}

/// The direction in which `form` grows fastest. On the surface that is straight away from it.
fn outward(form: impl Fn(Vec3) -> f32, point: Vec3) -> Vec3 {
    let step = 1e-4;
    let grows = |way: Vec3| form(point + way * step) - form(point - way * step);
    let steep = Vec3::new(grows(Vec3::X), grows(Vec3::Y), grows(Vec3::Z));
    steep.normalize_or_zero()
}

/// Puts triangles on the surface of `form`, in one color. Everything between `low` and `high` is filled with
/// small cubes, `cell` meters wide. Every cube the surface runs through gets one corner, and neighbors are
/// connected. Small cubes show finer details, but cost more triangles.
pub fn mold([low, high]: [Vec3; 2], cell: f32, color: Vec3, form: impl Fn(Vec3) -> f32) -> Shape {
    let count = ((high - low) / cell)
        .ceil()
        .to_array()
        .map(|n| n as usize + 1);
    let number = |[x, y, z]: [usize; 3]| (z * count[1] + y) * count[0] + x;
    let all = |count: [usize; 3]| {
        (0..count[2]).flat_map(move |z| {
            (0..count[1]).flat_map(move |y| (0..count[0]).map(move |x| [x, y, z]))
        })
    };
    let place = |at: [usize; 3]| low + Vec3::from(at.map(|n| n as f32)) * cell;
    let depth: Vec<f32> = all(count).map(|at| form(place(at))).collect();

    // The corner of a cube is the middle of all places where its edges cross the surface. In a bend that is
    // a bit below the surface, so it goes up to it.
    let mut shape = Shape::default();
    let mut corners = vec![None; depth.len()];
    for cube in all(count.map(|n| n - 1)) {
        let ends = CORNERS.map(|corner| {
            let at = array::from_fn(|axis| cube[axis] + corner[axis]);
            (place(at), depth[number(at)])
        });
        let crossed = EDGES
            .map(|edge| edge.map(|end| ends[end]))
            .into_iter()
            .filter(|[(_, a), (_, b)]| (*a < 0.0) != (*b < 0.0))
            .map(|[(from, a), (to, b)]| from.lerp(to, a / (a - b)));
        let (sum, hits) = crossed.fold((Vec3::ZERO, 0), |(sum, n), hit| (sum + hit, n + 1));
        if hits > 0 {
            let middle = sum / hits as f32;
            let up = -form(middle).clamp(-cell / 2.0, cell / 2.0);
            let corner = middle + outward(&form, middle) * up;
            corners[number(cube)] = Some(shape.corner(corner, Vec2::ZERO, color));
        }
    }

    // Around every line of the grid that crosses the surface there are four cubes: one face.
    for at in all(count) {
        for axis in 0..3 {
            let mut next = at;
            next[axis] += 1;
            if next[axis] == count[axis] {
                continue;
            }
            let (here, there) = (depth[number(at)] < 0.0, depth[number(next)] < 0.0);
            if here == there {
                continue;
            }
            let (one, two) = ((axis + 1) % 3, (axis + 2) % 3);
            let around = [(1, 1), (0, 1), (0, 0), (1, 0)].map(|(a, b)| {
                let mut cube = at;
                cube[one] = cube[one].checked_sub(a)?;
                cube[two] = cube[two].checked_sub(b)?;
                corners[number(cube)]
            });
            // The surface must not touch the end of the grid, or a piece of it is missing.
            let [Some(a), Some(b), Some(c), Some(d)] = around else {
                panic!("more room around the shape at {}", place(at));
            };
            // Counter-clockwise, seen from outside.
            shape.face(if here { [a, b, c, d] } else { [d, c, b, a] });
        }
    }
    shape
}

/// Cuts away where `away` is more than 0. The edge is a clean line, as thin as cloth.
pub fn trim(shape: &Shape, away: impl Fn(Vec3) -> f32) -> Shape {
    let mut rest = Shape::default();
    for corners in shape.indices.chunks(3) {
        let corner = |number: usize| {
            let vertex = shape.vertices[usize::from(corners[number % 3])];
            let place = Vec3::from(vertex.position);
            (place, away(place), vertex.color)
        };
        // Once around the triangle. Where it crosses the line, there is a new corner.
        let mut left = Vec::new();
        for number in 0..3 {
            let (here, next) = (corner(number), corner(number + 1));
            if here.1 <= 0.0 {
                left.push(here.0);
            }
            if (here.1 <= 0.0) != (next.1 <= 0.0) {
                left.push(here.0.lerp(next.0, here.1 / (here.1 - next.1)));
            }
        }
        let color = corner(0).2.into();
        let numbers: Vec<u16> = left
            .iter()
            .map(|&place| rest.corner(place, Vec2::ZERO, color))
            .collect();
        for pair in numbers.windows(2).skip(1) {
            rest.indices.extend([numbers[0], pair[0], pair[1]]);
        }
    }
    rest
}

/// A wire or a band through these places and back to the first one, counter-clockwise seen from `up`. `size`
/// is half its height and half its thickness.
pub fn hoop(places: &[Vec3], up: Vec3, size: Vec2, color: Vec3) -> Shape {
    let mut shape = Shape::default();
    let count = places.len();
    for (number, &place) in places.iter().enumerate() {
        let along = places[(number + 1) % count] - places[(number + count - 1) % count];
        let out = along.cross(up).normalize();
        for side in 0..HOOP_SIDES {
            let (sin, cos) = (TAU * f32::from(side) / f32::from(HOOP_SIDES)).sin_cos();
            shape.corner(
                place + up * sin * size.x + out * cos * size.y,
                Vec2::ZERO,
                color,
            );
        }
    }
    let all = count as u16 * HOOP_SIDES;
    for first in (0..all).step_by(HOOP_SIDES.into()) {
        for side in 0..HOOP_SIDES {
            let (here, above) = (first + side, first + (side + 1) % HOOP_SIDES);
            let next = |corner: u16| (corner + HOOP_SIDES) % all;
            shape.face([here, next(here), next(above), above]);
        }
    }
    shape
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;

    const ROOM: [Vec3; 2] = [Vec3::splat(-0.06), Vec3::splat(0.06)];

    /// The corners of every triangle.
    fn triangles(shape: &Shape) -> Vec<[Vec3; 3]> {
        let place = |number: u16| Vec3::from(shape.vertices[usize::from(number)].position);
        let corners = shape.indices.chunks(3);
        corners
            .map(|c| [place(c[0]), place(c[1]), place(c[2])])
            .collect()
    }

    /// The direction a triangle looks in; its length is twice the area.
    fn front([a, b, c]: [Vec3; 3]) -> Vec3 {
        (b - a).cross(c - a)
    }

    /// A ball with a radius of 5 cm.
    fn round(point: Vec3) -> f32 {
        ball(point, Vec3::ZERO, Vec3::splat(0.05))
    }

    #[test]
    fn a_ball_is_round_and_looks_outward() {
        for triangle in triangles(&mold(ROOM, 0.006, Vec3::ONE, round)) {
            assert!(front(triangle).dot(triangle[0]) > 0.0);
            assert!(triangle.iter().all(|c| (c.length() - 0.05).abs() < 1e-4));
        }
    }

    #[test]
    fn a_shape_has_no_holes() {
        // A ball with a stick in it and a bite taken out of it.
        let shape = mold(ROOM, 0.006, Vec3::ONE, |point| {
            let arm = stick(point, Vec3::ZERO, Vec3::X * 0.04, [0.01; 2]);
            let bite = ball(point, Vec3::new(0.0, 0.03, 0.03), Vec3::splat(0.02));
            cut(melt(round(point * 1.5), arm, 0.01), bite, 0.005)
        });
        let mut edges = HashMap::new();
        for corners in shape.indices.chunks(3) {
            for (from, to) in [(0, 1), (1, 2), (2, 0)] {
                *edges.entry((corners[from], corners[to])).or_insert(0) += 1;
            }
        }
        // Every edge belongs to two triangles, and they go along it in opposite directions.
        for (&(from, to), count) in &edges {
            assert_eq!(edges.get(&(to, from)), Some(count));
        }
    }

    #[test]
    fn a_trimmed_ball_ends_at_the_line() {
        let whole = mold(ROOM, 0.006, Vec3::ONE, round);
        let half = triangles(&trim(&whole, |point| point.y - 0.01));
        let highest = half.iter().flatten().map(|corner| corner.y);
        assert!((highest.fold(-1.0, f32::max) - 0.01).abs() < 1e-5);
        for triangle in half {
            assert!(front(triangle).dot(triangle[0]) >= 0.0);
        }
        // Nothing gets lost on the other side.
        let same = trim(&whole, |_| -1.0);
        assert_eq!(same.indices.len(), whole.indices.len());
    }

    #[test]
    fn a_hoop_is_closed_and_looks_away_from_its_wire() {
        let places: Vec<Vec3> = (0..24)
            .map(|number| (TAU * number as f32 / 24.0).sin_cos())
            .map(|(sin, cos)| Vec3::new(sin, 0.0, cos) * 0.05)
            .collect();
        let hoop = hoop(&places, Vec3::Y, Vec2::new(0.006, 0.002), Vec3::ONE);
        for triangle in triangles(&hoop) {
            let middle = triangle.iter().sum::<Vec3>() / 3.0;
            let wire = middle.with_y(0.0).normalize() * 0.05;
            assert!(front(triangle).dot(middle - wire) > 0.0);
        }
    }

    #[test]
    fn melting_fills_the_edge_and_cutting_rounds_it() {
        // Far away from each other nothing changes.
        assert!((melt(0.01, 0.08, 0.02) - 0.01).abs() < 1e-6);
        assert!((cut(-0.01, 0.08, 0.02) + 0.01).abs() < 1e-6);
        // Where both surfaces meet, there is a bit more clay, or a bit less.
        assert!(melt(0.0, 0.0, 0.02) < 0.0);
        assert!(cut(0.0, 0.0, 0.02) > 0.0);
    }

    #[test]
    #[should_panic(expected = "more room around the shape")]
    fn a_shape_needs_room_around_it() {
        mold(ROOM, 0.01, Vec3::ONE, |point| {
            ball(point, Vec3::ZERO, Vec3::splat(0.08))
        });
    }
}
