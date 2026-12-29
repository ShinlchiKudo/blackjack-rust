//! The main menu and the menu at the table (Esc): their buttons, and how the arrow keys go
//! through them.

/// A button of the main menu.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum MenuItem {
    Continue,
    NewGame,
    Options,
    Statistics,
    Credits,
    Quit,
}

impl MenuItem {
    /// All of them, from the top down.
    pub const ALL: [MenuItem; 6] = [
        MenuItem::Continue,
        MenuItem::NewGame,
        MenuItem::Options,
        MenuItem::Statistics,
        MenuItem::Credits,
        MenuItem::Quit,
    ];

    /// The name of its text in the language file.
    pub fn text(self) -> &'static str {
        match self {
            MenuItem::Continue => "menu-continue",
            MenuItem::NewGame => "menu-new-game",
            MenuItem::Options => "menu-options",
            MenuItem::Statistics => "menu-statistics",
            MenuItem::Credits => "menu-credits",
            MenuItem::Quit => "menu-quit",
        }
    }

    /// False for the dimmed one: "Continue" needs a save.
    pub fn is_possible(self, has_save: bool) -> bool {
        self != MenuItem::Continue || has_save
    }

    /// The one chosen at the start: the first that works.
    pub fn first(has_save: bool) -> MenuItem {
        if has_save {
            MenuItem::Continue
        } else {
            MenuItem::NewGame
        }
    }

    /// The next one below (`down`) or above that works. It goes around at the ends.
    pub fn next(self, down: bool, has_save: bool) -> MenuItem {
        let count = MenuItem::ALL.len();
        let step = if down { 1 } else { count - 1 };
        let mut index = self as usize;
        // "Quit" always works, so this comes to an end.
        loop {
            index = (index + step) % count;
            if MenuItem::ALL[index].is_possible(has_save) {
                return MenuItem::ALL[index];
            }
        }
    }
}

/// A button of the menu at the table.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum TableItem {
    Resume,
    Settings,
    Statistics,
    Quit,
}

impl TableItem {
    /// All of them, from the top down.
    pub const ALL: [TableItem; 4] = [
        TableItem::Resume,
        TableItem::Settings,
        TableItem::Statistics,
        TableItem::Quit,
    ];

    /// The name of its text in the language files.
    pub fn text(self) -> &'static str {
        match self {
            TableItem::Resume => "table-menu-resume",
            TableItem::Settings => "table-menu-settings",
            TableItem::Statistics => "table-menu-stats",
            TableItem::Quit => "table-menu-quit",
        }
    }

    /// The next one below (`down`) or above. It goes around at the ends.
    pub fn next(self, down: bool) -> TableItem {
        let count = TableItem::ALL.len();
        let step = if down { 1 } else { count - 1 };
        TableItem::ALL[(self as usize + step) % count]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// All buttons the arrow key reaches, one after the other, until it is back.
    fn way(down: bool, has_save: bool) -> Vec<MenuItem> {
        let first = MenuItem::first(has_save);
        let mut way = vec![first];
        loop {
            let next = way[way.len() - 1].next(down, has_save);
            if next == first {
                return way;
            }
            way.push(next);
        }
    }

    #[test]
    fn the_arrow_keys_skip_dimmed_buttons_and_go_around() {
        use MenuItem::{Continue, Credits, NewGame, Options, Quit, Statistics};
        assert_eq!(way(true, true), MenuItem::ALL);
        assert_eq!(
            way(false, true),
            [Continue, Quit, Credits, Statistics, Options, NewGame]
        );
        assert_eq!(
            way(true, false),
            [NewGame, Options, Statistics, Credits, Quit]
        );
        assert_eq!(
            way(false, false),
            [NewGame, Quit, Credits, Statistics, Options]
        );
    }

    #[test]
    fn the_first_button_works_and_every_button_knows_its_place() {
        for has_save in [true, false] {
            assert!(MenuItem::first(has_save).is_possible(has_save));
        }
        for (index, item) in MenuItem::ALL.into_iter().enumerate() {
            assert_eq!(item as usize, index);
        }
    }

    #[test]
    fn the_menu_at_the_table_goes_around() {
        for (index, item) in TableItem::ALL.into_iter().enumerate() {
            assert_eq!(item as usize, index);
            assert_eq!(item.next(true).next(false), item);
        }
        assert_eq!(TableItem::Quit.next(true), TableItem::Resume);
        assert_eq!(TableItem::Resume.next(false), TableItem::Quit);
    }
}
