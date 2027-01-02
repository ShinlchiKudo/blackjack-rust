//! The dealer: a lady in a black evening dress with long ivory gloves. For now she is a placeholder made of
//! round shapes.
//!
//! Every part is built around the joint it hangs on: an arm around its shoulder, a hand around its wrist. So
//! only the joints have to move. Her hands say where they are (`hands.rs`), and the arms follow. The real model
//! takes the same places.

mod clay;
mod hands;

use std::f32::consts::TAU;

use loadoutlab_engine::glam::{Mat4, Quat, Vec2, Vec3};
use loadoutlab_engine::{Engine, Object, Pose, Shine, bend_arm, ease_in_out};

use crate::dealing_shoe::GOLD;
use crate::furniture::Shape;
use crate::{layout, light};
use clay::{ball, cut, hoop, melt, mold, pillow, stick, trim};
pub use hands::Hands;

const BACK: f32 = -0.515;                                   // She stands so far behind the middle of the table,
const LEAN: f32 = 0.10;                                     // and leans a bit over it, in radians.
const NECK: f32 = 0.30;                                     // Where the neck starts, above the table.
const SHOULDER: Vec3 = Vec3::new(0.143, 0.278, 0.0);        // The left shoulder, seen from the body like the neck.
const HEAD: Vec3 = Vec3::new(0.0, 0.488, 0.0);              // The middle of the head,
const HEAD_TURN: f32 = 0.16;                                // and how far she turns it to the main menu.
const UPPER_ARM: f32 = 0.265;                               // From the shoulder to the elbow,
const FOREARM: f32 = 0.245;                                 // and from there to the wrist.
const ELBOW: Vec3 = Vec3::new(0.9, -0.6, -0.5);             // The left elbow points there: out, down and back.
const ELBOW_UP: f32 = 1.3;                                  // It points so much more up when the hand is at the middle of the table.
const CURL: f32 = 0.35;                                     // How far the fingers bend: 1 is half a fist.
const SMALL: f32 = 0.93;                                    // The hand is drawn a bit too big.
pub const HAND: Vec2 = Vec2::new(0.11, 0.22);                // The box around a resting hand: its width and its length,
pub const HAND_HEIGHT: f32 = 0.075;                         // and how high it is.
const GLOVE_START: f32 = 0.18;                              // Where the glove starts on the upper arm.
const FOOT: f32 = -0.10;                                    // She ends below the table, where nobody can look.

const BELT: f32 = 0.038;                                    // Heights at the body: the belt,
const CHEST: f32 = 0.182;                                   // and the chest.
const CLOTH: f32 = 0.0025;                                  // Dress and gloves lie so far above the skin.
const PIECES: usize = 36;                                   // So many straight pieces make a belt or a bracelet.

/// The body without the arms from top to bottom: the height, half the width and half the depth.
const BODY: [[f32; 3]; 4] = [
    [0.30, 0.118, 0.066],
    [0.17, 0.126, 0.086],
    [0.03, 0.097, 0.074],
    [-0.15, 0.150, 0.112],
];

/// The fingers from the little one to the index finger: where they start, how long they are, and how far
/// they spread to the side.
const FINGERS: [[f32; 4]; 4] = [
    [-0.0300, 0.078, 0.068, -0.10],
    [-0.0105, 0.084, 0.082, -0.03],
    [0.0095, 0.085, 0.087, 0.02],
    [0.0295, 0.080, 0.079, 0.09],
];

/// What a part is made of.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Look {
    Skin,
    Hair,
    Dress,
    Glove,
    Gold,
    Lips,
    EyeWhite,
    Iris,
    Pupil,
    Lashes,
}

impl Look {
    /// The color. Gold gets it from its texture.
    fn color(self) -> Vec3 {
        let [r, g, b] = match self {
            Look::Skin => [0.83, 0.50, 0.35],
            Look::Hair => [0.085, 0.030, 0.014],
            Look::Dress => [0.018, 0.018, 0.024],
            Look::Glove => [0.86, 0.83, 0.77],
            Look::Gold => [1.0, 1.0, 1.0],
            Look::Lips => [0.52, 0.035, 0.05],
            Look::EyeWhite => [0.92, 0.92, 0.92],
            Look::Iris => [0.055, 0.14, 0.07],
            Look::Pupil => [0.012, 0.012, 0.012],
            Look::Lashes => [0.02, 0.02, 0.02],
        };
        Vec3::new(r, g, b)
    }
}

/// What a part hangs on. Of two arms and hands number 0 is the right one and 1 the left one.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Joint {
    Body,
    Head,
    Shoulder(usize),
    Elbow(usize),
    Wrist(usize),
}

/// One part of her: its shape around a joint, what it is made of, and which joint it is.
struct Part {
    name: &'static str,
    shape: Shape,
    look: Look,
    joint: Joint,
}

/// Makes the shape of a part. `room` are two corners of the space it needs, `cell` says how fine it is.
fn part(
    name: &'static str,
    look: Look,
    joint: Joint,
    room: [Vec3; 2],
    cell: f32,
    form: impl Fn(Vec3) -> f32,
) -> Part {
    Part {
        name,
        shape: mold(room, cell, look.color(), form),
        look,
        joint,
    }
}

impl Part {
    /// Cuts away what is hidden or belongs to another part: everything where `away` is more than 0.
    fn without(mut self, away: impl Fn(Vec3) -> f32) -> Part {
        self.shape = trim(&self.shape, away);
        self
    }
}

/// A golden wire or band, see `hoop`.
fn jewelry(name: &'static str, joint: Joint, places: &[Vec3], up: Vec3, size: Vec2) -> Part {
    Part {
        name,
        shape: hoop(places, up, size, Look::Gold.color()),
        look: Look::Gold,
        joint,
    }
}

/// The room around a small part: `reach` meters to every side.
fn around(middle: Vec3, reach: f32) -> [Vec3; 2] {
    [middle - Vec3::splat(reach), middle + Vec3::splat(reach)]
}

/// The body stands behind the table. Heights at the body start at the top of the table.
fn body() -> Mat4 {
    Mat4::from_translation(Vec3::Z * BACK) * Mat4::from_rotation_x(LEAN)
}

/// -1 for the right arm and 1 for the left one.
fn side(number: usize) -> f32 {
    [-1.0, 1.0][number]
}

/// Both bones of an arm whose wrist is there.
fn bones(number: usize, wrist: Vec3) -> [Pose; 2] {
    let mirrored = Vec3::new(side(number), 1.0, 1.0);
    let shoulder = body().transform_point3(SHOULDER * mirrored);
    // Beside her the arm lies on the table. In front of her the elbow has to go over the edge and the tray.
    let beside = (wrist.x / layout::DEALER_HANDS[number].0.x).clamp(0.0, 1.0);
    let elbow = ELBOW * mirrored + Vec3::Y * ELBOW_UP * (1.0 - beside);
    bend_arm(shoulder, wrist, [UPPER_ARM, FOREARM], elbow)
}

/// Where a joint is while her wrists are there.
fn place_of(joint: Joint, wrists: [Pose; 2]) -> Mat4 {
    match joint {
        Joint::Body => body(),
        // She leans forward with the body, but holds the head upright.
        Joint::Head => {
            let turn = Quat::from_rotation_y(HEAD_TURN);
            Mat4::from_rotation_translation(turn, body().transform_point3(HEAD))
        }
        Joint::Shoulder(number) => bones(number, wrists[number].position)[0].matrix(),
        Joint::Elbow(number) => bones(number, wrists[number].position)[1].matrix(),
        Joint::Wrist(number) => wrists[number].matrix(),
    }
}

/// Half the width and half the depth of the body at this height.
fn girth(height: f32) -> Vec2 {
    let below = BODY.iter().position(|row| row[0] < height);
    let lower = below.unwrap_or(BODY.len() - 1).max(1);
    let ([top, x1, z1], [bottom, x2, z2]) = (BODY[lower - 1], BODY[lower]);
    let part = ease_in_out((top - height) / (top - bottom));
    Vec2::new(x1, z1).lerp(Vec2::new(x2, z2), part)
}

/// The body with the shoulders, without arms and neck.
fn torso(point: Vec3) -> f32 {
    let size = girth(point.y);
    let flat = Vec2::new(point.x, point.z);
    let side = ((flat / size).length() - 1.0) * size.min_element();
    let mut form = cut(side, NECK - 0.006 - point.y, 0.05);
    let right = SHOULDER * Vec3::new(-1.0, 1.0, 1.0);
    form = melt(form, stick(point, right, SHOULDER, [0.041; 2]), 0.045);
    // Both sides are the same, so one of them is enough.
    let chest = Vec3::new(0.052, CHEST, 0.046);
    let beside = point.with_x(point.x.abs());
    form = melt(
        form,
        ball(beside, chest, Vec3::new(0.056, 0.056, 0.052)),
        0.04,
    );
    form.max(FOOT - point.y)
}

/// The neck. It goes up into the head.
fn neck(point: Vec3) -> f32 {
    let (from, to) = (Vec3::Y * (NECK - 0.01), HEAD - Vec3::Y * 0.05);
    stick(point, from, to, [0.039, 0.036])
}

/// The skin of the body.
fn bust(point: Vec3) -> f32 {
    melt(torso(point), neck(point), 0.035)
}

/// The round neckline of the dress: less than 0 where the skin shows.
fn neckline(point: Vec3) -> f32 {
    // At the back it is closed a bit higher.
    let deep = if point.z > 0.0 { 0.098 } else { 0.07 };
    let from_neck = Vec2::new(point.x / 0.083, (point.y - NECK - 0.022) / deep);
    (from_neck.length() - 1.0) * 0.08
}

/// The holes for the arms, in the same way.
fn arm_hole(point: Vec3) -> f32 {
    let middle = SHOULDER + Vec3::new(0.030, -0.020, 0.0);
    ball(
        point.with_x(point.x.abs()),
        middle,
        Vec3::new(0.050, 0.085, 0.10),
    )
}

/// The place on the skin of the body at this height. An angle of 0 is at the front, a quarter turn at the left.
fn on_skin(angle: f32, height: f32) -> Vec3 {
    let (sin, cos) = angle.sin_cos();
    let place = |away: f32| Vec3::new(sin * away, height, cos * away);
    // The surface is somewhere in between. Every step halves what is left.
    let (mut inside, mut outside) = (0.0, 0.2);
    for _ in 0..16 {
        let middle = (inside + outside) / 2.0;
        if bust(place(middle)) < 0.0 {
            inside = middle;
        } else {
            outside = middle;
        }
    }
    place(outside + CLOTH)
}

/// Goes once around in `PIECES` steps.
fn once_around(place: impl Fn(f32) -> Vec3) -> Vec<Vec3> {
    let angle = |number: usize| TAU * number as f32 / PIECES as f32;
    (0..PIECES).map(|number| place(angle(number))).collect()
}

/// A hand. The wrist is at 0, the fingers point along z and the thumb to x; y is the back of the hand.
fn hand(point: Vec3) -> f32 {
    let point = point / SMALL;
    let thick = 0.0077;
    let mut form = pillow(
        point,
        Vec3::Z * 0.052,
        Vec3::new(0.039, 0.011, 0.046),
        0.0108,
    );
    let wrist = stick(point, Vec3::Z * -0.01, Vec3::Z * 0.03, [0.024, 0.022]);
    form = melt(form, wrist, 0.02);
    for [x, z, length, spread] in FINGERS {
        let mut from = Vec3::new(x, 0.0, z);
        let mut down = 0.05_f32;
        let mut finger = f32::MAX;
        // Every finger has three parts: how long they are, and how far they bend.
        for (part, bend) in [(0.48, 0.35), (0.29, 0.75), (0.23, 0.55)] {
            down += bend * CURL;
            let way = Vec3::new(spread.sin(), -down.sin(), down.cos()) * length * part;
            finger = finger.min(stick(point, from, from + way, [thick, thick * 0.94]));
            from += way;
        }
        form = melt(form, finger, 0.007);
    }
    let bends = [
        Vec3::new(0.026, -0.004, 0.022),
        Vec3::new(0.048, -0.010, 0.053),
        Vec3::new(0.050, -0.018, 0.082),
    ];
    let ball_of_thumb = stick(point, bends[0], bends[1], [0.0123, 0.009]);
    let thumb = stick(point, bends[1], bends[2], [0.009, 0.0079]);
    melt(form, melt(ball_of_thumb, thumb, 0.004), 0.012) * SMALL
}

/// Small folds of the glove around a joint; they end a few centimeters away from it.
fn folds(away: f32, deep: f32, narrow: f32) -> f32 {
    deep * (away * narrow).sin() * (-away * narrow / 10.0).exp()
}

/// One arm with its glove and its jewelry. The left one (1) is the one beside the shoe.
fn arm(number: usize) -> Vec<Part> {
    let (upper_arm, forearm) = (Joint::Shoulder(number), Joint::Elbow(number));
    let upper = |point: Vec3| stick(point, Vec3::ZERO, Vec3::Z * UPPER_ARM, [0.0425, 0.031]);
    let room = [Vec3::new(-0.06, -0.06, -0.06), Vec3::new(0.06, 0.06, 0.32)];
    let muscle = Vec3::Z * FOREARM * 0.28;
    let bangle = |name: &'static str, joint: Joint, along: f32, reach: f32, thick: f32| {
        let wire = once_around(|angle| Vec3::new(angle.cos() * reach, angle.sin() * reach, along));
        jewelry(name, joint, &wire, Vec3::Z, Vec2::splat(thick))
    };
    let hand_room = [Vec3::new(-0.08, -0.07, -0.05), Vec3::new(0.08, 0.04, 0.19)];
    vec![
        part("arm", Look::Skin, upper_arm, room, 0.013, upper)
            .without(|p| p.z - GLOVE_START - 0.005),
        part("glove", Look::Glove, upper_arm, room, 0.010, |p| {
            upper(p) - CLOTH + folds(p.distance(Vec3::Z * UPPER_ARM), 0.001, 150.0)
        })
        .without(|p| GLOVE_START - p.z),
        bangle("golden edge", upper_arm, GLOVE_START, 0.0365, 0.0022),
        part("forearm", Look::Glove, forearm, room, 0.0095, |p| {
            let thick = stick(p, Vec3::ZERO, muscle, [0.031, 0.0325]);
            let thin = stick(p, muscle, Vec3::Z * FOREARM, [0.0325, 0.0215]);
            let at_wrist = folds(p.distance(Vec3::Z * FOREARM), 0.0007, 260.0);
            melt(thick, thin, 0.012) - CLOTH + folds(p.length(), 0.001, 150.0) + at_wrist
        }),
        bangle("bracelet", forearm, FOREARM - 0.030, 0.0285, 0.0028),
        part(
            "hand",
            Look::Glove,
            Joint::Wrist(number),
            hand_room,
            0.0042,
            |p| {
                // Both thumbs point to each other.
                hand(p.with_x(-side(number) * p.x))
            },
        ),
    ]
}

/// The body with the dress, the belt and the necklace.
fn figure() -> Vec<Part> {
    let room = [Vec3::new(-0.22, -0.13, -0.15), Vec3::new(0.22, 0.50, 0.15)];
    let belt = once_around(|angle| on_skin(angle, BELT));
    let necklace = once_around(|angle| {
        // It hangs down at the front.
        let front = (0.5 + 0.5 * angle.cos()).powi(3);
        on_skin(angle, NECK + 0.045 - 0.062 * front)
    });
    vec![
        part("bust", Look::Skin, Joint::Body, room, 0.013, bust)
            .without(|p| neckline(p).min(arm_hole(p)) - 0.012),
        part("dress", Look::Dress, Joint::Body, room, 0.015, |p| {
            torso(p) - CLOTH
        })
        .without(|p| -neckline(p))
        .without(|p| -arm_hole(p)),
        jewelry(
            "belt",
            Joint::Body,
            &belt,
            Vec3::Y,
            Vec2::new(0.0075, 0.0022),
        ),
        jewelry(
            "necklace",
            Joint::Body,
            &necklace,
            Vec3::Y,
            Vec2::splat(0.0018),
        ),
    ]
}

/// The skin of the face, seen from the middle of the head.
fn face(point: Vec3) -> f32 {
    let beside = point.with_x(point.x.abs());
    let skull = ball(point, Vec3::Y * 0.016, Vec3::new(0.072, 0.088, 0.084));
    let chin = ball(
        point,
        Vec3::new(0.0, -0.046, 0.024),
        Vec3::new(0.044, 0.050, 0.052),
    );
    let (bridge, tip) = (Vec3::new(0.0, 0.010, 0.076), Vec3::new(0.0, -0.017, 0.090));
    let nose = stick(point, bridge, tip, [0.0045, 0.0082]);
    let ear = ball(
        beside,
        Vec3::new(0.073, -0.006, -0.002),
        Vec3::new(0.008, 0.019, 0.012),
    );
    let form = melt(melt(skull, chin, 0.05), nose, 0.012);
    melt(form, ear, 0.007)
}

/// The hair: a cap with a parting at the side, a wave over the forehead and a bun on top.
fn hair(point: Vec3) -> f32 {
    let strands = 0.0012 * ((point.x * 1.3 + point.y * 0.35).abs() * 190.0).sin();
    let cap = ball(
        point,
        Vec3::new(0.0, 0.026, -0.008),
        Vec3::new(0.0815, 0.093, 0.092),
    );
    let wave = ball(
        point,
        Vec3::new(-0.022, 0.082, 0.046),
        Vec3::new(0.058, 0.030, 0.042),
    );
    let from_parting = (point.x - 0.020).abs();
    let hairline = 0.058 - from_parting * 0.42 - (0.060 - point.z).max(0.0) * 1.35;
    let front = cut(melt(cap, wave, 0.03) + strands, point.y - hairline, 0.004);
    let bun = ball(
        point,
        Vec3::new(0.0, 0.098, -0.062),
        Vec3::new(0.050, 0.046, 0.048),
    );
    let turns = 0.0016 * (Vec2::new(point.x, point.y - 0.11).length() * 260.0).sin();
    melt(front, bun + turns, 0.012)
}

/// The head with the hair and a simple face.
fn head() -> Vec<Part> {
    let joint = Joint::Head;
    let room = [Vec3::new(-0.12, -0.14, -0.15), Vec3::new(0.12, 0.17, 0.13)];
    let mouth = Vec3::new(0.0, -0.047, 0.081);
    let mut parts = vec![
        part("face", Look::Skin, joint, room, 0.007, face).without(|p| -hair(p) - 0.010),
        part("hair", Look::Hair, joint, room, 0.010, hair).without(|p| -face(p) - 0.006),
        part(
            "lips",
            Look::Lips,
            joint,
            around(mouth, 0.026),
            0.0020,
            |p| {
                let p = p - mouth;
                // The mouth goes around the face, and its corners go up: she smiles a little.
                let bent = p + Vec3::new(0.0, -18.0, 9.0) * p.x * p.x;
                let upper = ball(bent, Vec3::Y * 0.0027, Vec3::new(0.0170, 0.0034, 0.0048));
                let lower = ball(bent, Vec3::Y * -0.0031, Vec3::new(0.0160, 0.0042, 0.0052));
                upper.min(lower)
            },
        ),
    ];
    for side in [-1.0, 1.0] {
        let eye = Vec3::new(side * 0.0285, 0.006, 0.0765);
        // Places around the eye. More x is always away from the nose.
        let at = move |x: f32, y: f32, z: f32| eye + Vec3::new(side * x, y, z);
        let near = around(eye, 0.033);
        let size = Vec3::new(0.0140, 0.0125, 0.0080);
        parts.push(part("eye", Look::EyeWhite, joint, near, 0.0030, |p| {
            ball(p, eye, size)
        }));
        parts.push(part("iris", Look::Iris, joint, near, 0.0022, |p| {
            ball(
                p,
                at(0.0, -0.0010, 0.0052),
                Vec3::new(0.0078, 0.0092, 0.0036),
            )
        }));
        parts.push(part("pupil", Look::Pupil, joint, near, 0.0016, |p| {
            ball(
                p,
                at(0.0, -0.0010, 0.0076),
                Vec3::new(0.0040, 0.0048, 0.0022),
            )
        }));
        // The lid covers the upper part of the eye, and the lashes are its edge.
        let lid = part("eyelid", Look::Skin, joint, near, 0.0028, |p| {
            ball(p, eye, size + Vec3::splat(0.0012))
        });
        parts.push(lid.without(|p| eye.y + 0.0068 - p.y));
        let arch = |p: Vec3, places: [Vec3; 3], [a, b, c]: [f32; 3]| {
            let inner = stick(p, places[0], places[1], [a, b]);
            inner.min(stick(p, places[1], places[2], [b, c]))
        };
        parts.push(part("lashes", Look::Lashes, joint, near, 0.0018, |p| {
            let places = [
                at(-0.0136, 0.0046, 0.0036),
                at(0.0, 0.0072, 0.0092),
                at(0.0180, 0.0082, 0.0004),
            ];
            arch(p, places, [0.0011, 0.0018, 0.0010])
        }));
        parts.push(part("eyebrow", Look::Hair, joint, near, 0.0020, |p| {
            let places = [
                at(-0.0120, 0.0235, 0.0040),
                at(0.005, 0.0262, 0.0010),
                at(0.0185, 0.0205, -0.0080),
            ];
            arch(p, places, [0.0022, 0.0021, 0.0011])
        }));
        let ear = Vec3::new(side * 0.0775, -0.036, 0.004);
        parts.push(part(
            "earring",
            Look::Gold,
            joint,
            around(ear, 0.015),
            0.0028,
            |p| ball(p, ear, Vec3::new(0.0062, 0.0096, 0.0062)),
        ));
    }
    parts
}

/// Everything she is made of.
fn parts() -> Vec<Part> {
    [figure(), head(), arm(0), arm(1)]
        .into_iter()
        .flatten()
        .collect()
}

/// The lady behind the table, ready to be drawn.
pub struct Dealer(Vec<(Joint, Object)>);

impl Dealer {
    /// Makes all her shapes.
    pub fn load(engine: &mut Engine) -> Dealer {
        let mut shiny = |color: [u8; 3], shine: Shine| {
            let texture = engine.solid_texture(color);
            engine.set_shine(texture, shine);
            texture
        };
        let soft = shiny([255; 3], light::SKIN_SHINE);
        let satin = shiny([255; 3], light::SATIN_SHINE);
        let gold = shiny(GOLD, light::GOLD_SHINE);
        let matte = engine.white();
        let object = |(number, part): (usize, Part)| {
            let texture = match part.look {
                Look::Skin | Look::EyeWhite | Look::Iris | Look::Pupil => soft,
                Look::Dress | Look::Glove | Look::Hair | Look::Lips => satin,
                Look::Gold => gold,
                Look::Lashes => matte,
            };
            let stands_still = matches!(part.joint, Joint::Body | Joint::Head);
            let object = Object {
                // So the engine knows how it moved.
                thing: (!stands_still).then_some(("dealer", number)),
                ..part.shape.object(engine, part.name, texture)
            };
            (part.joint, object)
        };
        Dealer(parts().into_iter().enumerate().map(object).collect())
    }

    /// The objects of all parts while her wrists are there.
    pub fn objects(&self, wrists: [Pose; 2]) -> impl Iterator<Item = Object> {
        self.0.iter().map(move |&(joint, object)| Object {
            transform: place_of(joint, wrists),
            ..object
        })
    }
}

/// How far a point is from her hands and forearms while her wrists are there. Less than 0 is inside.
#[cfg(test)]
pub fn from_hands(wrists: [Pose; 2], point: Vec3) -> f32 {
    let distance = |number: usize| {
        let wrist = wrists[number];
        let elbow = bones(number, wrist.position)[1].position;
        let seen = wrist.rotation.inverse() * (point - wrist.position);
        // The whole hand is closer to the wrist than this. That saves most of the work.
        let shape = match seen.length() - 0.17 {
            outside if outside > 0.0 => outside,
            _ => hand(seen.with_x(-side(number) * seen.x)),
        };
        stick(point, elbow, wrist.position, [0.033, 0.024]).min(shape)
    };
    distance(0).min(distance(1))
}

/// True for a point in one of the resting hands or in the forearm behind it.
#[cfg(test)]
pub fn hits_a_hand(point: Vec3) -> bool {
    from_hands(Hands::new().wrists(), point) < 0.0
}

/// Points all over her arms and hands, for tests.
#[cfg(test)]
pub struct Skin(Vec<(&'static str, Joint, Vec3)>);

#[cfg(test)]
impl Skin {
    pub fn new() -> Skin {
        let parts = [arm(0), arm(1)].into_iter().flatten();
        let points = parts.flat_map(|part| {
            let corners = part.shape.vertices.into_iter().step_by(7);
            corners.map(move |corner| (part.name, part.joint, corner.position.into()))
        });
        Skin(points.collect())
    }

    /// Where the points are while her wrists are there, and the names of their parts.
    pub fn points(&self, wrists: [Pose; 2]) -> impl Iterator<Item = (&'static str, Vec3)> {
        let joints = [0, 1].map(|number| {
            [
                Joint::Shoulder(number),
                Joint::Elbow(number),
                Joint::Wrist(number),
            ]
            .map(|joint| (joint, place_of(joint, wrists)))
        });
        self.0.iter().map(move |&(name, joint, point)| {
            let (_, place) = joints
                .iter()
                .flatten()
                .find(|(other, _)| *other == joint)
                .unwrap();
            (name, place.transform_point3(point))
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::chip_tray;
    use crate::dealing_shoe::{hits_the_holder, hits_the_shoe};

    /// The corners of a part, where they are at the table while her wrists are there.
    fn places(part: &Part, wrists: [Pose; 2]) -> impl Iterator<Item = Vec3> {
        let place = place_of(part.joint, wrists);
        let corners = part.shape.vertices.iter();
        corners.map(move |corner| place.transform_point3(corner.position.into()))
    }

    #[test]
    fn she_has_few_enough_triangles() {
        // The engine draws each of them twice, the second time for the shadows.
        let count = |part: &Part| part.shape.indices.len() / 3;
        let all: usize = parts().iter().map(count).sum();
        assert!(all < 45_000, "{all}");
    }

    #[test]
    fn a_resting_arm_reaches_its_hand_with_a_bent_elbow() {
        for (number, (wrist, _)) in layout::DEALER_HANDS.into_iter().enumerate() {
            let [upper, fore] = bones(number, wrist);
            let end = fore.position + fore.rotation * Vec3::Z * FOREARM;
            assert!(end.distance(wrist) < 1e-4, "{end}");
            // The elbow is beside her, behind the edge of the table and above it.
            assert!(fore.position.x * side(number) > upper.position.x * side(number) + 0.1);
            assert!(fore.position.z < layout::CLOTH_BACK && fore.position.y > 0.1);
        }
    }

    #[test]
    fn a_hand_fits_into_its_box() {
        for (number, hand) in layout::DEALER_HANDS.into_iter().enumerate() {
            let middle = layout::under_hand(hand);
            let parts = arm(number);
            let part = parts.iter().find(|part| part.name == "hand").unwrap();
            for place in places(part, Hands::new().wrists()) {
                let seen = Quat::from_rotation_y(-hand.1) * (place - middle);
                assert!(seen.x.abs() < HAND.x / 2.0, "{seen}");
                assert!(seen.z.abs() < HAND.y / 2.0, "{seen}");
                assert!(seen.y < HAND_HEIGHT, "{seen}");
            }
        }
    }

    #[test]
    fn the_hands_rest_on_the_table_and_touch_nothing_there() {
        let wrists = Hands::new().wrists();
        for part in parts() {
            let lowest = places(&part, wrists)
                .map(|place| place.y)
                .fold(1.0, f32::min);
            if part.name == "hand" {
                assert!((0.0..0.004).contains(&lowest), "{lowest}");
            }
            // Deeper down the engine doesn't know shadows.
            assert!(lowest > -0.2, "{}: {lowest}", part.name);
            for place in places(&part, wrists) {
                let hit = chip_tray::hits(place) || hits_the_shoe(place) || hits_the_holder(place);
                assert!(!hit, "{}: {place}", part.name);
                let at_the_board =
                    (layout::CLOTH_BACK - 0.03..layout::CLOTH_BACK).contains(&place.z);
                assert!(place.y > 0.01 || !at_the_board, "{}: {place}", part.name);
            }
        }
    }
}
