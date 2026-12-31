//! The casino around the table: a carpet, and a round wall with one wide picture of the hall.
//!
//! The hall is out of focus, so the table stays what the player looks at. The wall can only be seen
//! from the main menu and on the way to the seat. At the seat there is nothing but carpet around the table.

use std::f32::consts::{PI, TAU};

use loadoutlab_engine::glam::{Vec2, Vec3};
use loadoutlab_engine::{Engine, Object};

use crate::assets;
use crate::furniture::{self, Shape};

const FLOOR: f32 = -0.75;                   // The table is 75 cm high.
const WALL: f32 = 5.0;                      // How far away the wall is, on every side,
const HEIGHT: f32 = 2.0;                    // and how high. No window shows more of it.

const HALL: &str = "textures/room-hall.png";
const WIDTH: f32 = 100.0 / 180.0 * PI;      // How much of the circle the picture fills,
const MIDDLE: f32 = -57.0 / 180.0 * PI;     // and where its middle is. 0 is behind the dealer, less is further left.
const BENDS: u16 = 40;                      // The picture is made of this many flat pieces.
const HALL_LIGHT: f32 = 2.0;                // Far away from the lamp everything is dark. This makes up for it.

const TILE: f32 = 1.5;                      // How far one copy of the carpet reaches.
const RINGS: u16 = 24;                      // The carpet is made of rings,
const PARTS: u16 = 72;                      // and every ring of this many parts.
const CARPET_LIGHT: f32 = 1.6;              // How bright the carpet is beside the table,
const UNDER_TABLE: f32 = 0.12;              // how much of that is left under it,
const AT_WALL: f32 = 0.8;                   // and how much at the wall.

/// The place on the floor in this direction, seen from the middle of the table. It is `away` meters far.
fn floor_at(angle: f32, away: f32) -> Vec3 {
    Vec3::new(angle.sin() * away, FLOOR, -angle.cos() * away)
}

/// How bright the carpet is. The table stands in its own shadow, and far away it gets a bit darker again.
fn carpet_light(away: f32) -> f32 {
    let from_table = ((away - 0.55) / 0.7).clamp(UNDER_TABLE, 1.0);
    let to_wall = ((away - 0.8) / (WALL - 1.6)).clamp(0.0, 1.0);
    CARPET_LIGHT * from_table * (1.0 - to_wall * (1.0 - AT_WALL))
}

/// The carpet: rings around the middle of the table, narrow ones first because the light changes there.
fn carpet() -> Shape {
    let mut shape = Shape::default();
    for ring in 0..=RINGS {
        // A bit further than the wall, so there is no gap between the two.
        let away = 1.01 * WALL * (f32::from(ring) / f32::from(RINGS)).powf(1.4);
        for part in 0..=PARTS {
            let place = floor_at(TAU * f32::from(part) / f32::from(PARTS), away);
            let uv = Vec2::new(place.x, place.z) / TILE;
            shape.corner(place, uv, Vec3::splat(carpet_light(away)));
        }
    }
    let row = PARTS + 1;
    for ring in 0..RINGS {
        for part in 0..PARTS {
            let near = ring * row + part;
            let far = near + row;
            shape.face([near, near + 1, far + 1, far]);
        }
    }
    shape
}

/// The wall with the picture. Very wide windows look past its sides, so it hangs there two more times.
/// Those are mirrored, and no edge shows.
fn wall() -> Shape {
    let mut shape = Shape::default();
    for bend in 0..=3 * BENDS {
        // 0 is the left side of the picture in the middle, 1 its right side.
        let along = f32::from(bend) / f32::from(BENDS) - 1.0;
        let u = if along < 0.0 {
            -along
        } else if along > 1.0 {
            2.0 - along
        } else {
            along
        };
        let foot = floor_at(MIDDLE + WIDTH * (along - 0.5), WALL);
        let light = Vec3::splat(HALL_LIGHT);
        shape.corner(foot + Vec3::Y * HEIGHT, Vec2::new(u, 0.0), light);
        shape.corner(foot, Vec2::new(u, 1.0), light);
    }
    for bend in 0..3 * BENDS {
        let left = 2 * bend;
        shape.face([left, left + 1, left + 3, left + 2]);
    }
    shape
}

/// Everything around the table.
pub fn room(engine: &mut Engine) -> [Object; 2] {
    let floor = furniture::tiles(engine, "room-carpet");
    let hall = engine
        .load_texture(assets::path(HALL))
        .unwrap_or_else(|error| panic!("could not load {HALL}: {error}"));
    [
        carpet().object(engine, "carpet", floor),
        wall().object(engine, "wall", hall),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::camera::Camera;

    /// The corners of every triangle and the direction it shows.
    fn fronts(shape: &Shape) -> Vec<(Vec3, Vec3)> {
        let place = |i: u16| Vec3::from(shape.vertices[usize::from(i)].position);
        shape
            .indices
            .chunks(3)
            .map(|t| (place(t[0]), place(t[1]), place(t[2])))
            .map(|(a, b, c)| (a, (b - a).cross(c - a)))
            .collect()
    }

    #[test]
    fn the_carpet_looks_up_and_the_wall_looks_at_the_table() {
        // In the middle the first ring starts with a single point, so half of its triangles are empty.
        assert!(fronts(&carpet()).iter().all(|(_, front)| front.y >= 0.0));
        let to_table = |&(corner, front): &(Vec3, Vec3)| front.dot(-corner.with_y(0.0)) > 0.0;
        assert!(fronts(&wall()).iter().all(to_table));
    }

    /// Where a look from `eye` meets the wall: the angle and how high above the floor. None if it
    /// meets the floor before.
    fn on_wall(eye: Vec3, look: Vec3) -> Option<(f32, f32)> {
        let (from, along) = (Vec2::new(eye.x, eye.z), Vec2::new(look.x, look.z));
        let (a, half_b) = (along.length_squared(), from.dot(along));
        let c = from.length_squared() - WALL * WALL;
        let way = (-half_b + (half_b * half_b - a * c).sqrt()) / a;
        let hit = eye + look * way;
        (hit.y > FLOOR).then(|| (hit.x.atan2(-hit.z), hit.y - FLOOR))
    }

    #[test]
    fn no_window_looks_past_the_room() {
        let sides = [0.0, 3.0].map(|part| MIDDLE + WIDTH * (part - 1.5));
        // The engine's camera sees 45 degrees from top to bottom.
        let up = 22.5_f32.to_radians().tan();
        let mut camera = Camera::outside();
        camera.sit_down();
        let mut walls = 0;
        loop {
            let (eye, target) = camera.view();
            let ahead = (target - eye).normalize();
            let right = ahead.cross(Vec3::Y).normalize();
            // From a narrow window to one that is almost four times as wide as high.
            for aspect in [0.5, 4.0 / 3.0, 16.0 / 9.0, 64.0 / 27.0, 32.0 / 9.0] {
                for step in -20_i8..=20 {
                    // The upper edge of the picture. Everything below it looks at a lower place.
                    let aside = f32::from(step) / 20.0 * up * aspect;
                    let look = ahead + right * aside + right.cross(ahead) * up;
                    if let Some((angle, high)) = on_wall(eye, look) {
                        assert!(high < HEIGHT && sides[0] < angle && angle < sides[1]);
                        walls += 1;
                    }
                }
            }
            if !camera.is_moving() {
                break;
            }
            camera.update(0.05);
        }
        assert!(walls > 100);
    }

    #[test]
    fn at_the_seat_there_is_only_carpet() {
        let mut camera = Camera::outside();
        camera.sit_down();
        camera.finish();
        let (eye, target) = camera.view();
        let ahead = (target - eye).normalize();
        let up = Vec3::X.cross(ahead) * 22.5_f32.to_radians().tan();
        assert!(on_wall(eye, ahead + up).is_none());
    }

    #[test]
    fn the_picture_of_the_hall_is_not_stretched() {
        // A PNG file says at its start how wide and how high it is.
        let file = std::fs::read(assets::path(HALL)).unwrap();
        let size = |at: usize| u32::from_be_bytes(file[at..at + 4].try_into().unwrap()) as f32;
        let (picture, on_wall) = (size(16) / size(20), WIDTH * WALL / HEIGHT);
        assert!((picture / on_wall - 1.0).abs() < 0.01);
    }
}
