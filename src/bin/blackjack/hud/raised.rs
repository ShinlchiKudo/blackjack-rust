//! Buttons that look like real ones: a colored face with a golden rim over a dark
//! edge. Under the mouse they light up, and they go down while the mouse holds them.

use loadoutlab_engine::glam::Vec2;
use loadoutlab_engine::{Anchor, Engine, Label, Plate};

use super::{NO_PLATE, TEXT_SIZE, WHITE};

/// How high the face is, and how much of the edge shows below it.
const FACE: f32 = 58.0;
const EDGE: f32 = 9.0;
/// How far the face goes down.
const WAY_DOWN: f32 = 7.0;
/// The space left and right of the text.
const SIDE: f32 = 27.0;
/// How wide the golden rim is, and the light on the upper edge of the face.
const RIM: f32 = 2.0;
const SHINE: f32 = 1.5;

/// The whole height of a button at the table. A higher one is the same, only bigger.
pub const HEIGHT: f32 = FACE + EDGE;

/// The rim, how it looks while the button is lit, and while it doesn't work.
const GOLD: [u8; 3] = [226, 186, 100];
const BRIGHT_GOLD: [u8; 3] = [255, 236, 170];
const DULL_GOLD: [u8; 3] = [92, 86, 72];

/// The kinds of buttons.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Kind {
    /// For everything that goes on: with the hand, with the game, and for yes.
    Green,
    /// For giving up, for no and for leaving.
    Red,
    /// For everything that opens something or leads back, like the wood around the table.
    Wood,
}

impl Kind {
    /// The face from top to bottom: at the upper edge, above and below the middle, at the lower
    /// edge.
    fn face(self) -> [[u8; 3]; 4] {
        match self {
            Kind::Green => [[74, 196, 98], [38, 152, 66], [28, 132, 54], [20, 104, 42]],
            Kind::Red => [[236, 92, 80], [200, 48, 42], [178, 36, 32], [138, 22, 22]],
            Kind::Wood => [[158, 100, 58], [118, 68, 34], [102, 57, 27], [74, 39, 17]],
        }
    }

    /// The dark edge below the face.
    fn edge(self) -> [u8; 3] {
        match self {
            Kind::Green => [8, 54, 22],
            Kind::Red => [82, 10, 10],
            Kind::Wood => [38, 18, 7],
        }
    }
}

/// How a button looks right now.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum State {
    Ready,
    /// Under the mouse, or chosen in a menu.
    Lit,
    /// The mouse holds it down.
    Down,
    /// It doesn't work at the moment.
    Off,
}

impl State {
    /// The state of a button that works when `possible`. `held` says that the mouse went down
    /// on this button, or on another one.
    pub fn new(possible: bool, under_mouse: bool, held: Option<bool>) -> State {
        match (possible, under_mouse, held) {
            (false, ..) => State::Off,
            (_, true, Some(true)) => State::Down,
            (_, true, None) => State::Lit,
            _ => State::Ready,
        }
    }
}

/// How wide the button for this text is.
pub fn width(engine: &Engine, text: &str) -> f32 {
    let label = letters(text, Vec2::ZERO, 1.0, WHITE);
    engine.label_width(&label) - 2.0 * Label::PADDING.x * label.size + 2.0 * SIDE
}

/// Draws a button. `center` and `size` are those of the whole button with its edge. Everything
/// about it grows with its height.
pub fn draw(
    (plates, labels): (&mut Vec<Plate>, &mut Vec<Label>),
    text: &str,
    (center, size): (Vec2, Vec2),
    kind: Kind,
    state: State,
) {
    let flat = |center: Vec2, size: Vec2, color: [f32; 4]| Plate {
        center,
        size,
        color,
        shades: None,
    };
    let scale = size.y / HEIGHT;
    let top = center.y - size.y / 2.0;
    // A plate with these upper and lower edges, `inset` narrower on both sides.
    let between = |upper: f32, lower: f32, inset: f32, color: [f32; 4]| {
        flat(
            Vec2::new(center.x, top + (upper + lower) / 2.0 * scale),
            Vec2::new(size.x - 2.0 * inset * scale, (lower - upper) * scale),
            color,
        )
    };
    // A soft shadow from a few plates that grow.
    for spread in [2.0, 5.0, 8.0] {
        let place = center + Vec2::new(0.0, 3.0 * scale);
        plates.push(flat(place, size + spread * scale, [0.0, 0.0, 0.0, 0.16]));
    }
    let down = if state == State::Down { WAY_DOWN } else { 0.0 };
    let bottom = down + FACE;
    let shown = |color: [u8; 3]| linear(tinted(color, state));
    let rim = match state {
        State::Ready | State::Down => GOLD,
        State::Lit => BRIGHT_GOLD,
        State::Off => DULL_GOLD,
    };
    let face = kind.face().map(shown);
    plates.push(between(down, HEIGHT, 0.0, shown(kind.edge())));
    plates.push(between(down, bottom, 0.0, linear(rim)));
    // The light on the upper edge: a bright plate that the face covers up to a thin line.
    let light = if state == State::Off {
        face[0]
    } else {
        face[0].map(|part| (part + 1.0) / 2.0)
    };
    plates.push(between(down + RIM, bottom - RIM, RIM, light));
    plates.push(Plate {
        shades: Some(face),
        ..between(down + RIM + SHINE, bottom - RIM, RIM, face[0])
    });

    let middle = Vec2::new(center.x, top + (down + FACE / 2.0) * scale);
    if state == State::Off {
        labels.push(letters(text, middle, scale, [1.0, 1.0, 1.0, 0.35]));
    } else {
        let shadow = middle + Vec2::new(0.0, 2.0 * scale);
        labels.push(letters(text, shadow, scale, [0.0, 0.0, 0.0, 0.6]));
        labels.push(letters(text, middle, scale, WHITE));
    }
}

/// The text of a button without a plate of its own.
fn letters(text: &str, position: Vec2, scale: f32, color: [f32; 4]) -> Label {
    Label {
        plate: NO_PLATE,
        size: TEXT_SIZE * scale,
        ..super::label(text.to_string(), position, Anchor::Center, color)
    }
}

/// Lighter under the mouse, dark and nearly gray while the button doesn't work.
fn tinted(color: [u8; 3], state: State) -> [u8; 3] {
    let gray = color.iter().map(|&part| f32::from(part)).sum::<f32>() / 3.0;
    color.map(|part| {
        let part = f32::from(part);
        let part = match state {
            State::Ready | State::Down => part,
            State::Lit => part * 1.22 + 14.0,
            State::Off => 0.30 * gray + 0.18 * part + 16.0,
        };
        // Everything above 255 stays 255.
        part as u8
    })
}

/// From the numbers of a paint program to the ones the engine mixes light with.
pub fn linear(color: [u8; 3]) -> [f32; 4] {
    let [red, green, blue] = color.map(|part| {
        let part = f32::from(part) / 255.0;
        if part <= 0.04045 {
            part / 12.92
        } else {
            ((part + 0.055) / 1.055).powf(2.4)
        }
    });
    [red, green, blue, 1.0]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_button_lights_up_goes_down_and_ignores_the_mouse_when_it_is_off() {
        for (possible, under_mouse, held, state) in [
            (true, false, None, State::Ready),
            (true, true, None, State::Lit),
            (true, true, Some(true), State::Down),
            // The mouse holds it, but has moved away: letting go does nothing.
            (true, false, Some(true), State::Ready),
            // The mouse holds another button.
            (true, true, Some(false), State::Ready),
            (false, true, None, State::Off),
        ] {
            assert_eq!(State::new(possible, under_mouse, held), state);
        }
    }

    #[test]
    fn the_whole_button_stays_in_its_place_in_every_state() {
        let center = Vec2::new(200.0, 1000.0);
        let states = [State::Ready, State::Lit, State::Down, State::Off];
        // One at the table, and a bigger one in a menu.
        for (state, scale) in states
            .into_iter()
            .flat_map(|state| [(state, 1.0), (state, 1.3)])
        {
            let size = Vec2::new(150.0, HEIGHT * scale);
            let (mut plates, mut labels) = (Vec::new(), Vec::new());
            draw(
                (&mut plates, &mut labels),
                "Hit",
                (center, size),
                Kind::Green,
                state,
            );
            // After the shadow every plate lies inside, and the edge reaches the bottom.
            for plate in &plates[3..] {
                let room = size / 2.0 - plate.size / 2.0 - (plate.center - center).abs();
                assert!(room.min_element() > -0.001, "{state:?}");
            }
            let edge = plates[3];
            let bottom = edge.center.y + edge.size.y / 2.0;
            assert!((bottom - center.y - size.y / 2.0).abs() < 0.001);
            for label in labels {
                assert_eq!(label.text, "Hit");
                assert_eq!(label.size, TEXT_SIZE * scale);
            }
        }
    }

    #[test]
    fn white_and_black_stay_white_and_black() {
        assert_eq!(linear([255; 3]), [1.0; 4]);
        assert_eq!(linear([0; 3]), [0.0, 0.0, 0.0, 1.0]);
    }
}
