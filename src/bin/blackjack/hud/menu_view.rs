//! How the menus look: the main menu, the entry of the name, and the menu at the table (ESC).
//!
//! Their raised buttons all have the same size and stand one below the other. The main menu and
//! the entry of the name have the golden title above them.

use loadoutlab_engine::glam::Vec2;
use loadoutlab_engine::{Anchor, Key, Label, Picture};

use super::raised::Kind;
use super::{CURSOR, Click, Hud, MENU_LEFT, RaisedButton, TEXT_SIZE, View, WHITE};
use super::{label, row_text};
use crate::menu::{MenuItem, TableItem};

const TITLE: Vec2 = Vec2::new(960.0, 130.0);        // The middle of the golden title.
const TITLE_SIZE: Vec2 = Vec2::new(1228.8, 160.0);  // How big its picture is.
const TITLE_SHADOW: Vec2 = Vec2::new(3.0, 5.0);     // How far its shadow lies beside it.

const BUTTON: Vec2 = Vec2::new(430.0, 86.0);        // The size of a button.
const STEP: f32 = 100.0;                            // How far the next one lies below it.

const GREETING: f32 = 350.0;                        // "Welcome back", right above the buttons.
const MAIN_MENU: f32 = 440.0;                       // The first button of the main menu.

const QUESTION: f32 = 330.0;                        // "What's your name?"
const NAME: f32 = 400.0;                            // The name typed so far.
const SAVE_REPLACED: f32 = 470.0;                   // What happends to the old save.
const NAME_BUTTONS: f32 = 570.0;                    // The first button below them.

const TABLE_MENU: Vec2 = Vec2::new(960.0, 360.0);   // The first button of the menu at the table.

/// The golden title in the player's language, with its shadow.
fn title(hud: &mut Hud, view: &View) {
    let gold = Picture {
        texture: view.look.title(view.settings.current.language),
        center: TITLE,
        size: TITLE_SIZE,
        color: [1.0; 4],
    };
    // The same picture in black, a bit lower. What is drawn first lies below.
    hud.pictures.push(Picture {
        center: TITLE + TITLE_SHADOW,
        color: [0.0, 0.0, 0.0, 0.6],
        ..gold
    });
    hud.pictures.push(gold);
}

/// Raised buttons one below the other; `first` is the middle of the first one.
fn column(
    hud: &mut Hud,
    view: &View,
    first: Vec2,
    buttons: impl IntoIterator<Item = RaisedButton>,
) {
    for (index, button) in buttons.into_iter().enumerate(){
        let center = first + Vec2::Y * STEP * index as f32;
        hud.add_raised(view, button, (center, BUTTON));
    }
}

/// The middle of a button at this height that starts at the left edge of the menu.
fn beside_the_table(y: f32) -> Vec2 {
    Vec2::new(MENU_LEFT + BUTTON.x / 2.0, y)
}

/// A line of text without a plate, right above the left edge of the buttons.
fn line(text: String, y: f32) -> Label {
    let x = MENU_LEFT - Label::PADDING.x * TEXT_SIZE;       // Every label keeps some space around its text. It goes back by that much.
    row_text(text, x, y, WHITE)
}

/// The main menu: whose game can go on, and the six buttons.
pub fn main_menu(hud: &mut Hud, view: &View) {
    title(hud, view);
    if view.has_save {
        let values = [
            ("name", view.rules.name().into()),
            ("chips", view.rules.chips().into()),
        ];
        hud.add_with_shadow(line(view.texts.with("welcome-back", &values), GREETING));
    }
    let buttons = MenuItem::ALL.map(|item| RaisedButton {
        text: view.texts.get(item.text()),
        click: Click::Item(item),
        possible: item.is_possible(view.has_save),
        kind: match item {
            MenuItem::Continue => Kind::Green,
            MenuItem::NewGame | MenuItem::Options | MenuItem::Statistics | MenuItem::Credits => {
                Kind::Wood
            }
            MenuItem::Quit => Kind::Red,
        },
    });
    column(hud, view, beside_the_table(MAIN_MENU), buttons);
}

/// The entry of the name: the question, the name typed so far, and what happens to an old save.
pub fn name_entry(hud: &mut Hud, view: &View, name: &str) {
    title(hud, view);
    hud.add_with_shadow(line(view.texts.get("ask-name"), QUESTION));
    // The dark plate stays here, so it looks like a field to write in.
    let field = Vec2::new(MENU_LEFT, NAME);
    hud.add(label(format!("{name}{CURSOR}"), field, Anchor::Left, WHITE));
    if view.has_save {
        hud.add_with_shadow(line(view.texts.get("save-replaced"), SAVE_REPLACED));
    }
    let keys = [
        ("key-ok", Key::Enter, Kind::Green),
        ("key-esc-back", Key::Escape, Kind::Wood),
    ];
    let buttons = keys.map(|(text, key, kind)| RaisedButton {
        text: view.texts.get(text),
        click: Click::Key(key),
        possible: true,
        kind,
    });
    column(hud, view, beside_the_table(NAME_BUTTONS), buttons);
}

/// The menu at the table: its buttons stand in the middle of the screen.
pub fn table_menu(hud: &mut Hud, view: &View) {
    let buttons = TableItem::ALL.map(|item| RaisedButton {
        text: view.texts.get(item.text()),
        click: Click::TableItem(item),
        possible: true,
        kind: match item {
            TableItem::Resume => Kind::Green,
            TableItem::Settings | TableItem::Statistics => Kind::Wood,
            TableItem::Quit => Kind::Red,
        },
    });
    column(hud, view, TABLE_MENU, buttons);
}

#[cfg(test)]
mod tests {
    use super::super::{Look, Place};
    use super::*;
    use crate::Screen;
    use crate::assets;
    use crate::playback::Playback;
    use crate::settings::{Language, Settings};
    use crate::settings_menu::SettingsMenu;
    use crate::texts::Texts;
    use blackjack::rules::Blackjack;
    use blackjack::stats::Stats;

    /// What one of the menus puts on the screen, in English.
    fn drawn(has_save: bool, menu: impl Fn(&mut Hud, &View)) -> Hud {
        let settings = Settings::first(Some("en"));
        let texts = Texts::load(settings.language, &settings.keys);
        let settings = SettingsMenu::new(settings);
        let rules = Blackjack::new("Flo", Stats::default());
        let view = View {
            screen: &Screen::MainMenu,
            outside: true,
            has_save,
            rules: &rules,
            playback: &Playback::for_menu(&rules),
            texts: &texts,
            settings: &settings,
            chip_selected: false,
            asks_all_in: false,
            mouse: None,
            held: None,
            chosen: None,
            look: Look::default(),
        };
        let mut hud = Hud::default();
        menu(&mut hud, &view);
        hud
    }

    #[test]
    fn the_main_menu_greets_a_saved_player_and_dims_what_does_not_work() {
        for has_save in [true, false] {
            let hud = drawn(has_save, main_menu);
            let greeted = hud.labels.iter().any(|label| label.text.contains("Flo"));
            assert_eq!(greeted, has_save);
            assert_eq!(hud.buttons.len(), MenuItem::ALL.len());
            for (button, item) in hud.buttons.iter().zip(MenuItem::ALL) {
                assert_eq!(button.click, Click::Item(item));
                assert_eq!(button.possible, item.is_possible(has_save));
            }
            // The title and its shadow.
            assert_eq!(hud.pictures.len(), 2);
        }
    }

    #[test]
    fn no_button_touches_another_one_or_leaves_the_screen() {
        let menus: [fn(&mut Hud, &View); 3] = [
            main_menu,
            |hud, view| name_entry(hud, view, "Flo"),
            table_menu,
        ];
        for menu in menus {
            let hud = drawn(true, menu);
            let mut last = 0.0;
            for button in &hud.buttons {
                let Place::Area(center, size) = button.place else {
                    panic!("the buttons of the menus look raised");
                };
                assert!(center.y - size.y / 2.0 > last + 8.0);
                last = center.y + size.y / 2.0;
            }
            assert!(last < 1080.0);
        }
    }

    #[test]
    fn every_language_has_a_title_in_the_shape_of_its_place() {
        for language in Language::ALL {
            let name = format!("textures/title-{}.png", language.code());
            let file = std::fs::read(assets::path(&name)).expect("the title");
            // Width and height stand at a fixed place in every PNG file.
            let number = |at: usize| {
                let bytes = file[at..at + 4].try_into().unwrap();
                u32::from_be_bytes(bytes) as f32
            };
            let shape = TITLE_SIZE.x / TITLE_SIZE.y;
            assert!((number(16) / number(20) - shape).abs() < 0.001, "{name}");
        }
    }
}
