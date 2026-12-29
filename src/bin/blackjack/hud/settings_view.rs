//! How the settings look: the list with its arrows and the sliders, and the page with the keys.
//!
//! Every row is a plate over the whole width, with the name at the left and the value at the
//! right. Opened from the main menu they stand at its left edge, at the table in the middle.

use loadoutlab_engine::glam::Vec2;
use loadoutlab_engine::{Anchor, DlssQuality, Engine, Key, Label, Plate, Smoothing};

use super::{Click, DIMMED, GREEN, Hud, KEYS, MENU_TITLE, NO_PLATE, PLATE};
use super::{TITLE_SIZE, View, WHITE};
use super::{centered, label, row_text, side_by_side};
use crate::settings_menu::{KeyRow, Row};

/// The size of a row, in the list and on the page with the keys. Ten of them have to fit.
const ROW: Vec2 = Vec2::new(960.0, 62.0);
/// How far a row lies below the one above it.
const STEP: f32 = 72.0;
/// The middle of the title and of the first row.
const PAGE: [f32; 2] = [100.0, 205.0];
/// The middle of the buttons below the list, and below the page with the keys: it has a row less.
const LIST_BUTTONS: f32 = 952.0;
const KEYS_BUTTONS: f32 = 880.0;

// From the left edge of a row to:

/// its name,
const NAME: f32 = 32.0;
/// the middle of the arrow to the left, of the value and of the arrow to the right,
const LEFT_ARROW: f32 = 440.0;
const VALUE: f32 = 678.0;
const RIGHT_ARROW: f32 = 916.0;
/// both ends of a slider, and the middle of the number next to it.
const SLIDER: (f32, f32) = (505.0, 745.0);
const PERCENT: f32 = 820.0;

/// How thick a slider is, and how big its round handle.
const SLIDER_HEIGHT: f32 = 12.0;
const HANDLE: f32 = 30.0;

/// A slider right of its handle.
const SLIDER_REST: [f32; 4] = [1.0, 1.0, 1.0, 0.3];

/// Stands where a row leads to another screen.
const LEADS_ON: &str = "…";

/// The left edge of the rows.
fn left_edge(outside: bool) -> f32 {
    if outside {
        MENU_TITLE.x
    } else {
        KEYS.x - ROW.x / 2.0
    }
}

/// Which place of a slider is at the mouse: 0 is its left end, 1 the right one.
pub fn slider_at(mouse: Vec2, outside: bool) -> f32 {
    let start = left_edge(outside) + SLIDER.0;
    ((mouse.x - start) / (SLIDER.1 - SLIDER.0)).clamp(0.0, 1.0)
}

/// The list of the settings.
pub fn list(hud: &mut Hud, engine: &Engine, view: &View) {
    let (menu, texts) = (view.settings, view.texts);
    let left = left_edge(view.outside);
    let [title, first] = PAGE;
    hud.add(heading(texts.get("settings-title"), left, title));
    let rows = Row::ALL
        .into_iter()
        .filter(|&row| row != Row::Apply && menu.is_shown(row));
    for (index, row) in rows.enumerate() {
        let y = first + STEP * index as f32;
        let possible = menu.is_possible(row);
        hud.add_plate_button(row_plate(left, y), Click::Row(row), possible);
        let color = if possible { WHITE } else { DIMMED };
        hud.add(row_text(texts.get(row.text()), left + NAME, y, color));
        let settings = &menu.draft;
        let value = match row {
            Row::Language => settings.language.name().to_string(),
            Row::Speed => texts.with("settings-percent", &[("percent", settings.speed.into())]),
            Row::Volume => texts.with("settings-percent", &[("percent", settings.volume.into())]),
            Row::Window if settings.fullscreen => texts.get("settings-fullscreen"),
            Row::Window => texts.get("settings-in-window"),
            Row::Resolution => {
                let (width, height) = settings.resolution(menu.screen);
                format!("{width} × {height}")
            }
            Row::Smoothing => match settings.smoothing.among(&menu.smoothings) {
                Smoothing::Off => texts.get("settings-off"),
                Smoothing::Msaa2 => "MSAA 2×".to_string(),
                Smoothing::Msaa4 => "MSAA 4×".to_string(),
                Smoothing::Msaa8 => "MSAA 8×".to_string(),
                Smoothing::Taa => "TAA".to_string(),
                Smoothing::Dlaa => "DLAA".to_string(),
                Smoothing::Dlss => "DLSS".to_string(),
            },
            Row::DlssQuality => texts.get(match settings.dlss_quality {
                DlssQuality::Performance => "settings-performance",
                DlssQuality::Balanced => "settings-balanced",
                DlssQuality::Quality => "settings-quality",
            }),
            Row::Vsync if settings.vsync => texts.get("settings-on"),
            Row::Vsync => texts.get("settings-off"),
            Row::FrameRate => match settings.frame_rate {
                Some(limit) => limit.to_string(),
                None => texts.get("settings-unlimited"),
            },
            Row::Keys | Row::Apply => LEADS_ON.to_string(),
        };
        let middle = match menu.slider(row) {
            Some(part) => {
                slider(hud, left, y, row, part);
                PERCENT
            }
            None => VALUE,
        };
        hud.add(centered(value, left + middle, y, color));
        if row == Row::Keys {
            continue;
        }
        for (arrow, x, right) in [("<", LEFT_ARROW, false), (">", RIGHT_ARROW, true)] {
            let possible = menu.can_step(row, right);
            let color = if possible { WHITE } else { DIMMED };
            let arrow = centered(arrow.to_string(), left + x, y, color);
            hud.add_button(arrow, Click::Step(row, right), possible);
        }
    }
    let apply = (
        texts.get(Row::Apply.text()),
        Click::Row(Row::Apply),
        menu.is_possible(Row::Apply),
    );
    let back = (texts.get("key-esc-back"), Click::Key(Key::Escape), true);
    button_row(hud, engine, left, LIST_BUTTONS, [apply, back]);
}

/// The page with the keys.
pub fn keys(hud: &mut Hud, engine: &Engine, view: &View) {
    let (menu, texts) = (view.settings, view.texts);
    let left = left_edge(view.outside);
    let [title, first] = PAGE;
    hud.add(heading(texts.get("settings-keys"), left, title));
    for (index, row) in KeyRow::all().enumerate() {
        let KeyRow::Command(command) = row else {
            continue;
        };
        let y = first + STEP * index as f32;
        hud.add_plate_button(row_plate(left, y), Click::KeyRow(row), true);
        let name = texts.get(&format!("name-{}", command.name()));
        hud.add(row_text(name, left + NAME, y, WHITE));
        let waits = menu.waits_for_letter && menu.key_row == row;
        let (value, color) = match (waits, menu.refused) {
            (true, false) => (texts.get("keys-press-letter"), GREEN),
            (true, true) => (texts.get("keys-not-usable"), GREEN),
            _ => (menu.draft.keys.letter(command).to_string(), WHITE),
        };
        hud.add(Label {
            anchor: Anchor::Right,
            ..row_text(value, left + ROW.x - NAME, y, color)
        });
    }
    let defaults = (
        texts.get("keys-defaults"),
        Click::KeyRow(KeyRow::Defaults),
        true,
    );
    let back = (texts.get("key-esc-back"), Click::Key(Key::Escape), true);
    button_row(hud, engine, left, KEYS_BUTTONS, [defaults, back]);
}

/// The title above the rows.
fn heading(text: String, left: f32, y: f32) -> Label {
    Label {
        size: TITLE_SIZE,
        ..label(text, Vec2::new(left, y), Anchor::Left, WHITE)
    }
}

/// The plate of one row; `y` is its middle.
fn row_plate(left: f32, y: f32) -> Plate {
    Plate {
        center: Vec2::new(left + ROW.x / 2.0, y),
        size: ROW,
        color: PLATE,
        shades: None,
    }
}

/// The slider of a row: a line, brighter up to the round handle. `part` is where the handle is, from
/// 0 at the left end to 1 at the right one.
fn slider(hud: &mut Hud, left: f32, y: f32, row: Row, part: f32) {
    let (start, end) = (left + SLIDER.0, left + SLIDER.1);
    let handle = start + (end - start) * part;
    let line = |from: f32, to: f32, color| Plate {
        center: Vec2::new((from + to) / 2.0, y),
        size: Vec2::new(to - from, SLIDER_HEIGHT),
        color,
        shades: None,
    };
    hud.plates.push(line(start, end, SLIDER_REST));
    hud.plates.push(line(start, handle, WHITE));
    hud.plates.push(Plate {
        center: Vec2::new(handle, y),
        size: Vec2::splat(HANDLE),
        color: WHITE,
        shades: None,
    });
    // An invisible plate over all of it, so the thin line is easy to hit.
    let area = Plate {
        size: Vec2::new(end - start + 2.0 * HANDLE, ROW.y),
        ..line(start, end, NO_PLATE)
    };
    hud.add_plate_button(area, Click::Slider(row), true);
}

/// Two buttons side by side below the rows.
fn button_row(
    hud: &mut Hud,
    engine: &Engine,
    left: f32,
    y: f32,
    buttons: [(String, Click, bool); 2],
) {
    let mut labels = buttons.each_ref().map(|(text, _, possible)| {
        let color = if *possible { WHITE } else { DIMMED };
        label(text.clone(), Vec2::new(0.0, y), Anchor::Left, color)
    });
    side_by_side(engine, &mut labels, left);
    for (label, (_, click, possible)) in labels.into_iter().zip(buttons) {
        hud.add_button(label, click, possible);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::settings::{SPEEDS, VOLUMES};

    #[test]
    fn the_mouse_reaches_every_value_of_a_slider() {
        for (row, scale) in [(Row::Speed, SPEEDS), (Row::Volume, VOLUMES)] {
            for outside in [true, false] {
                let start = left_edge(outside) + SLIDER.0;
                let end = left_edge(outside) + SLIDER.1;
                let at = |x: f32| scale.at(slider_at(Vec2::new(x, 0.0), outside));
                assert_eq!((at(start), at(end)), (scale.lowest, scale.highest));
                assert_eq!((at(start - 500.0), at(end + 500.0)), (at(start), at(end)));
                // The handle stands where the mouse is, for every value.
                let mut value = Some(scale.lowest);
                while let Some(now) = value {
                    let mut hud = Hud::default();
                    slider(&mut hud, left_edge(outside), 0.0, row, scale.part(now));
                    let handle = slider_at(hud.plates[2].center, outside);
                    assert_eq!(scale.at(handle), now);
                    value = scale.next(now, true);
                }
            }
        }
    }
}
