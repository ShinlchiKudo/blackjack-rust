//! How the credits look: golden headings and white names over the darkened table.

use loadoutlab_engine::{Engine, FontId, Label, Plate};

use super::raised;
use super::settings_view::back;
use super::{GOLD, Hud, KEYS, MENU_LEFT, NO_PLATE, View, WHITE, WORD_GOLD};
use super::{centered, raised_row};
use crate::credits::{Credits, Style, Words};

const DARK: f32 = 0.9;              // How dark the table behind them gets, from 0 to 1.
const EDGE: f32 = 150.0;            // This close to the window's edge the lines fade.
const BEYOND: f32 = 40.0;           // The dark plate is bigger, so nobody sees its round corners.

/// The credits as they are right now, and the button that leads back.
pub fn credits(hud: &mut Hud, engine: &Engine, view: &View, credits: &Credits) {
    let (top_left, bottom_right) = engine.window_corners();
    let middle = (top_left + bottom_right) / 2.0;
    let window = bottom_right - top_left;
    let darkness = credits.darkness(window.y);
    hud.plates.push(Plate {
        center: middle,
        size: window + BEYOND,
        color: [0.0, 0.0, 0.0, DARK * darkness],
        shades: None,
    });
    for (line, down) in credits.lines(window.y) {
        let to_the_edge = window.y / 2.0 - down.abs();
        let solid = (to_the_edge / EDGE).clamp(0.0, 1.0) * darkness;
        if solid == 0.0 {
            continue;
        }
        let text = match line.words {
            Words::Same(text) => text.to_string(),
            Words::Translated(name) => view.texts.get(name),
        };
        let ([red, green, blue, _], size, font) = match line.style {
            Style::Title => (raised::linear(GOLD), 150.0, view.look.money),
            Style::Maker => (WHITE, 42.0, FontId::default()),
            Style::Heading => (raised::linear(WORD_GOLD), 30.0, FontId::default()),
            Style::Name => (WHITE, 46.0, FontId::default()),
            Style::Text => (WHITE, 30.0, FontId::default()),
            Style::Goodbye => (raised::linear(GOLD), 80.0, view.look.money),
        };
        hud.add_with_shadow(Label {
            size,
            font,
            plate: NO_PLATE,
            ..centered(text, middle.x, middle.y + down, [red, green, blue, solid])
        });
    }
    raised_row(hud, engine, view, vec![back(view)], MENU_LEFT, KEYS.y);
}
