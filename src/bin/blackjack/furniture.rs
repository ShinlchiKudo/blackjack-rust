//! The table itself: the half-round cloth with its golden print, the leather rim and the
//! wooden frame. The shapes are built in code from the numbers in `layout`, so what the player
//! sees is also what the mouse finds.

use std::f32::consts::{FRAC_PI_2, PI};

use loadoutlab_engine::glam::{Mat4, Vec2, Vec3};
use loadoutlab_engine::{Engine, MeshId, Object, TextureId, Vertex};

use crate::assets;
use crate::layout::{CLOTH_BACK, CLOTH_MIDDLE, CLOTH_RADIUS};
use crate::light;

/// How many straight pieces the round side has. More make it smoother.
const ROUND_STEPS: u16 = 128;

/// How far one copy of each image reaches on the table, in meters. The cloth keeps its weave
/// close to the original, so its tile is higher than wide.
const CLOTH_TILE: Vec2 = Vec2::new(0.2, 0.3);
const LEATHER_TILE: f32 = 0.35;
const WOOD_TILE: f32 = 0.60;

/// The colors of leather and wood. Their images are very dark, so this makes them brighter and
/// a bit less red.
const LEATHER_TINT: Vec3 = Vec3::new(1.8, 2.3, 2.75);
pub const WOOD_TINT: Vec3 = Vec3::new(1.5, 2.0, 2.85);

/// The leather rim: how wide and how high it is.
const RIM_WIDTH: f32 = 0.060;
pub const RIM_HEIGHT: f32 = 0.021;
/// How many pieces the rim has from the cloth to the wood.
const RIM_STEPS: u16 = 16;

/// The wooden frame, from the rim to the outside: how far out and how high each edge is.
const FRAME: [Vec2; 6] = [
    Vec2::new(0.056, -0.030),
    Vec2::new(0.056, 0.006),
    Vec2::new(0.058, 0.009),
    Vec2::new(0.084, 0.009),
    Vec2::new(0.088, 0.005),
    Vec2::new(0.088, -0.090),
];
/// The straight board at the dealer: how wide and how high it is.
const BOARD_WIDTH: f32 = 0.030;
const BOARD_HEIGHT: f32 = 0.007;

/// The gold of the print, close to the stitching of the oval.
const GOLD: [u8; 3] = [222, 178, 88];
/// How far above the cloth the print lies: below cards and chips.
const PRINT_HEIGHT: f32 = 0.0001;
/// The two golden lines, measured from the middle of the round side. The rules stand in
/// between.
const LINES: [f32; 2] = [0.548, 0.595];
/// How wide the image of a line is. The line itself fills only its middle, so its edges are
/// soft.
const LINE_WIDTH: f32 = 0.007;
/// How far the lines reach to both sides: almost to the straight side.
const LINE_END: f32 = 88.0 / 180.0 * PI;
/// The rules on the cloth: what they say, how high the letters are and where the middle of the
/// text is. 0 is in front of the player, more is further right. As at a real table they are
/// English in every language.
const RULES: [(&str, f32, f32); 3] = [
    ("DEALER STANDS ON ALL 17s", 0.0112, -0.95),
    ("BLACKJACK PAYS 3 TO 2", 0.0157, 0.0),
    ("INSURANCE PAYS 2 TO 1", 0.0112, 0.95),
];

/// Corners and triangles of one shape.
#[derive(Default)]
pub struct Shape {
    pub vertices: Vec<Vertex>,
    pub indices: Vec<u16>,
}

impl Shape {
    /// Adds a corner and returns its number.
    pub fn corner(&mut self, position: Vec3, uv: Vec2, color: Vec3) -> u16 {
        self.vertices.push(Vertex {
            position: position.to_array(),
            uv: uv.to_array(),
            color: color.to_array(),
        });
        (self.vertices.len() - 1) as u16
    }

    /// Adds four corners as two triangles: counter-clockwise, seen from the side that shows.
    pub fn face(&mut self, [a, b, c, d]: [u16; 4]) {
        self.indices.extend([a, b, c, a, c, d]);
    }

    /// The shape lying in its place on the table.
    pub fn object(&self, engine: &mut Engine, label: &str, texture: TextureId) -> Object {
        let mesh: MeshId = engine.mesh(label, &self.vertices, &self.indices);
        Object {
            mesh,
            texture,
            transform: Mat4::IDENTITY,
            thing: None,
        }
    }
}

/// One point on the edge of the cloth, seen from above: y of a `Vec2` is z at the table.
struct Edge {
    place: Vec2,
    /// The direction away from the cloth.
    outward: Vec2,
    /// How long the edge is up to here.
    along: f32,
}

/// The edge of the cloth without its straight side: from the dealer's left end around the
/// player to the right end.
fn edges() -> Vec<Edge> {
    let straight = CLOTH_MIDDLE - CLOTH_BACK;
    let mut edges = vec![Edge {
        place: Vec2::new(-CLOTH_RADIUS, CLOTH_BACK),
        outward: Vec2::NEG_X,
        along: 0.0,
    }];
    for step in 0..=ROUND_STEPS {
        let angle = PI * (f32::from(step) / f32::from(ROUND_STEPS) - 0.5);
        let outward = Vec2::new(angle.sin(), angle.cos());
        edges.push(Edge {
            place: Vec2::new(0.0, CLOTH_MIDDLE) + outward * CLOTH_RADIUS,
            outward,
            along: straight + CLOTH_RADIUS * (angle + FRAC_PI_2),
        });
    }
    edges.push(Edge {
        place: Vec2::new(CLOTH_RADIUS, CLOTH_BACK),
        outward: Vec2::X,
        along: 2.0 * straight + CLOTH_RADIUS * PI,
    });
    edges
}

/// The cloth: a half circle, with a narrow straight piece at the dealer.
fn cloth() -> Shape {
    let mut shape = Shape::default();
    let corner = |shape: &mut Shape, place: Vec2| {
        let position = Vec3::new(place.x, 0.0, place.y);
        shape.corner(position, place / CLOTH_TILE, Vec3::ONE)
    };
    // Every triangle starts in the middle of the straight side.
    let middle = corner(&mut shape, Vec2::new(0.0, CLOTH_BACK));
    let rim: Vec<u16> = edges()
        .iter()
        .map(|edge| corner(&mut shape, edge.place))
        .collect();
    for pair in rim.windows(2) {
        shape.indices.extend([middle, pair[0], pair[1]]);
    }
    shape
}

/// Pulls a profile along the edge of the cloth. Each point of the profile says how far out and
/// how high it is, going outward. One copy of the image is `tile` meters long.
fn band(profile: &[Vec2], tile: f32, paint: impl Fn(Vec2) -> Vec3) -> Shape {
    let mut shape = Shape::default();
    let count = profile.len() as u16;
    // How far each point is from the first one, on the way over the profile.
    let mut across = vec![0.0];
    for pair in profile.windows(2) {
        across.push(across[across.len() - 1] + pair[0].distance(pair[1]));
    }
    for edge in edges() {
        for (index, point) in profile.iter().enumerate() {
            let flat = edge.place + edge.outward * point.x;
            let position = Vec3::new(flat.x, point.y, flat.y);
            let uv = Vec2::new(across[index], edge.along) / tile;
            shape.corner(position, uv, paint(*point));
        }
    }
    let rows = shape.vertices.len() as u16 / count;
    for row in 0..rows - 1 {
        for index in 0..count - 1 {
            let inner = row * count + index;
            shape.face([inner + 1, inner + count + 1, inner + count, inner]);
        }
    }
    shape
}

/// The leather rim, half round like a cushion.
fn rim() -> Shape {
    let profile: Vec<Vec2> = (0..=RIM_STEPS)
        .map(|step| {
            let angle = PI * f32::from(step) / f32::from(RIM_STEPS);
            let out = RIM_WIDTH * (1.0 - angle.cos()) / 2.0;
            // The first point lies a bit under the cloth's edge, so there is no gap.
            Vec2::new(out - 0.002, RIM_HEIGHT * angle.sin().max(0.0).powf(0.8))
        })
        .collect();
    band(&profile, LEATHER_TILE, |point| {
        // Where the cushion touches cloth and wood, less light gets in.
        let contact = 0.55 + 0.45 * (point.y / 0.012).min(1.0);
        LEATHER_TINT * contact
    })
}

/// The wooden frame around the rim. Its grain runs along the frame.
fn frame() -> Shape {
    let mut shape = band(&FRAME, WOOD_TILE, |point| {
        // The outside gets darker towards the floor.
        WOOD_TINT * (1.0 + point.y.min(0.0) * 7.0)
    });
    turn_image(&mut shape);
    shape
}

/// Lays the image across: what ran up the image now runs from left to right.
fn turn_image(shape: &mut Shape) {
    for vertex in &mut shape.vertices {
        vertex.uv.swap(0, 1);
    }
}

/// The board at the straight side: its top and the narrow side towards the player.
fn board() -> Shape {
    let mut shape = Shape::default();
    let end = CLOTH_RADIUS + FRAME[FRAME.len() - 1].x;
    let far = CLOTH_BACK - BOARD_WIDTH;
    // One face between two lines from left to right, each with its height, z and place on the
    // image.
    let mut face = |near: [f32; 3], back: [f32; 3]| {
        let corners = [(-end, near), (end, near), (end, back), (-end, back)];
        let corners = corners.map(|(x, [y, z, v])| {
            let position = Vec3::new(x, y, z);
            shape.corner(position, Vec2::new(x / WOOD_TILE, v), WOOD_TINT)
        });
        shape.face(corners);
    };
    let (front, top) = (BOARD_HEIGHT / WOOD_TILE, BOARD_WIDTH / WOOD_TILE);
    let edge = [BOARD_HEIGHT, CLOTH_BACK, top];
    face(edge, [BOARD_HEIGHT, far, 0.0]);
    face([0.0, CLOTH_BACK, top + front], edge);
    shape
}

/// A strip on the cloth along the round side, `radius` away from its middle. The image lies on
/// it once, from the angle `from` to the angle `to`, readable for the player.
fn strip(radius: f32, width: f32, from: f32, to: f32) -> Shape {
    let mut shape = Shape::default();
    // As fine as the edge of the cloth.
    let steps = ((to - from) / PI * f32::from(ROUND_STEPS)).ceil() as u16;
    for step in 0..=steps {
        let part = f32::from(step) / f32::from(steps);
        let (sin, cos) = (from + (to - from) * part).sin_cos();
        for (side, v) in [(-0.5, 0.0), (0.5, 1.0)] {
            let reach = radius + width * side;
            let position = Vec3::new(sin * reach, PRINT_HEIGHT, CLOTH_MIDDLE + cos * reach);
            shape.corner(position, Vec2::new(part, v), Vec3::ONE);
        }
    }
    for step in 0..steps {
        let inner = 2 * step;
        shape.face([inner + 1, inner + 3, inner + 2, inner]);
    }
    shape
}

/// The golden print: two lines and the rules between them.
fn print(engine: &mut Engine) -> Vec<Object> {
    let line = engine
        .load_decal(assets::path("textures/gold-line.png"))
        .expect("could not load the golden line");
    engine.set_shine(line, light::GOLD_SHINE);
    let mut objects = Vec::new();
    for radius in LINES {
        let shape = strip(radius, LINE_WIDTH, -LINE_END, LINE_END);
        objects.push(shape.object(engine, "golden line", line));
    }
    let radius = (LINES[0] + LINES[1]) / 2.0;
    for (text, height, middle) in RULES {
        let (texture, aspect) = engine
            .text_texture(text, GOLD)
            .expect("the print needs the font");
        engine.set_shine(texture, light::GOLD_SHINE);
        let half = height * aspect / radius / 2.0;
        let shape = strip(radius, height, middle - half, middle + half);
        objects.push(shape.object(engine, text, texture));
    }
    objects
}

/// Loads one of the images that repeat.
pub fn tiles(engine: &mut Engine, name: &str) -> TextureId {
    engine
        .load_tiles(assets::path(&format!("textures/{name}.png")))
        .unwrap_or_else(|error| panic!("could not load {name}: {error}"))
}

/// The polished wood of the frame.
pub fn wood(engine: &mut Engine) -> TextureId {
    let wood = tiles(engine, "table-wood");
    engine.set_shine(wood, light::WOOD_SHINE);
    wood
}

/// Everything the table is made of, with its print. The font must be loaded.
pub fn table(engine: &mut Engine, wood: TextureId) -> Vec<Object> {
    let fabric = tiles(engine, "table-fabric");
    let leather = tiles(engine, "table-fabric_leather");
    let mut objects = vec![
        cloth().object(engine, "cloth", fabric),
        rim().object(engine, "leather rim", leather),
        frame().object(engine, "wooden frame", wood),
        board().object(engine, "wooden board", wood),
    ];
    objects.extend(print(engine));
    objects
}

/// True when a flat chip with this middle and radius doesn't touch the leather rim, also when
/// it isn't near it.
#[cfg(test)]
pub fn clears_rim(chip: Vec3, radius: f32, height: f32) -> bool {
    let from_middle = Vec2::new(chip.x, (chip.z - CLOTH_MIDDLE).max(0.0)).length();
    let out = from_middle - CLOTH_RADIUS;
    out + radius < 0.0 || out - radius > RIM_WIDTH || chip.y - height / 2.0 > RIM_HEIGHT
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::layout::{BETTING_SPOT, CAMERA_EYE, MENU_EYE};

    /// The three corners of every triangle.
    fn triangles(shape: &Shape) -> Vec<[Vec3; 3]> {
        let place = |i: &u16| Vec3::from(shape.vertices[usize::from(*i)].position);
        shape
            .indices
            .chunks(3)
            .map(|t| [place(&t[0]), place(&t[1]), place(&t[2])])
            .collect()
    }

    /// The side of a triangle that shows; its length is twice the area.
    fn front([a, b, c]: [Vec3; 3]) -> Vec3 {
        (b - a).cross(c - a)
    }

    #[test]
    fn the_cloth_is_a_closed_half_circle_facing_up() {
        let cloth = triangles(&cloth());
        assert!(cloth.iter().all(|&t| front(t).y > 0.0));
        let area: f32 = cloth.iter().map(|&t| front(t).y / 2.0).sum();
        let round = PI * CLOTH_RADIUS * CLOTH_RADIUS / 2.0;
        let straight = 2.0 * CLOTH_RADIUS * (CLOTH_MIDDLE - CLOTH_BACK);
        assert!((area - round - straight).abs() < 0.001);
    }

    #[test]
    fn rim_and_frame_look_up_and_outward_and_never_down() {
        for shape in [rim(), frame()] {
            for triangle in triangles(&shape) {
                assert!(front(triangle).length() > 0.0);
                assert!(front(triangle).y > -1e-9);
            }
        }
        // The outside of the frame looks away from the middle of the table.
        let outside = triangles(&frame());
        let low = outside
            .iter()
            .filter(|t| t.iter().any(|corner| corner.y < -0.08));
        for &triangle in low {
            let middle = Vec3::new(0.0, 0.0, CLOTH_MIDDLE);
            let away = triangle[0].with_y(0.0) - middle;
            assert!(front(triangle).dot(away) > 0.0);
        }
    }

    #[test]
    fn the_board_shows_its_top_and_its_front() {
        for triangle in triangles(&board()) {
            for eye in [CAMERA_EYE, MENU_EYE] {
                assert!(front(triangle).dot(eye - triangle[0]) > 0.0);
            }
        }
    }

    #[test]
    fn the_print_lies_on_the_cloth_and_clear_of_the_oval() {
        for radius in LINES {
            let line = strip(radius, LINE_WIDTH, -LINE_END, LINE_END);
            for triangle in triangles(&line) {
                assert!(front(triangle).y > 0.0);
                for corner in triangle {
                    let flat = Vec2::new(corner.x, corner.z - CLOTH_MIDDLE);
                    assert!(flat.length() < CLOTH_RADIUS - 0.002);
                    assert!(corner.distance(BETTING_SPOT) > 0.2);
                }
            }
        }
        // The rules fit between the lines.
        let free = LINES[1] - LINES[0] - LINE_WIDTH;
        assert!(RULES.iter().all(|&(_, height, _)| height < free));
    }

    #[test]
    fn the_print_reads_from_left_to_right() {
        let strip = strip(0.5, 0.02, -0.3, 0.3);
        let first = strip.vertices[0];
        let last = strip.vertices[strip.vertices.len() - 1];
        assert!(first.position[0] < last.position[0] && first.uv[0] < last.uv[0]);
        // The top of the letters points to the dealer.
        assert!(first.position[2] < last.position[2] && first.uv[1] < last.uv[1]);
    }
}
