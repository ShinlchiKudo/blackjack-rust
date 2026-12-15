use std::io::{self, Write};
use std::time::Duration;

use crossterm::cursor::MoveTo;
use crossterm::event::{self, Event, KeyCode, KeyEventKind, KeyModifiers};
use crossterm::execute;
use crossterm::terminal::{self, Clear, ClearType};

/// Waits for a single key press and returns it right away (no Enter needed).
/// Letters come back in upper case, so 'h' and 'H' are the same.
/// Keys without a character (arrows, Esc, …) come back as '\0'.
/// Ctrl+C quits the game.
pub fn read_key() -> char {
    io::stdout().flush().ok();

    // Raw mode: the console hands over every key at once instead of waiting for Enter.
    // It is only on while we wait, so normal printing keeps working.
    terminal::enable_raw_mode().expect("Could not switch the console to raw mode");

    // Throw away keys that were pressed while the game was busy (e.g. during a pause).
    while event::poll(Duration::ZERO).unwrap_or(false) {
        let _ = event::read();
    }

    let key = loop {
        if let Ok(Event::Key(key)) = event::read() {
            // Some systems (Windows) also send an event when the key is released.
            if key.kind != KeyEventKind::Press {
                continue;
            }
            if key.modifiers.contains(KeyModifiers::CONTROL) && key.code == KeyCode::Char('c') {
                terminal::disable_raw_mode().ok();
                println!();
                std::process::exit(0);
            }
            break match key.code {
                KeyCode::Char(c) => c.to_ascii_uppercase(),
                KeyCode::Enter => '\n',
                _ => '\0',
            };
        }
    };

    terminal::disable_raw_mode().ok();
    key
}

/// Reads a whole line, confirmed with Enter (only used for the name).
pub fn read_line() -> String {
    io::stdout().flush().ok();
    let mut line = String::new();
    io::stdin().read_line(&mut line).ok();
    line.trim().to_string()
}

pub fn clear_screen() {
    execute!(io::stdout(), Clear(ClearType::All), MoveTo(0, 0)).ok();
}

pub fn pause(millis: u64) {
    io::stdout().flush().ok();
    std::thread::sleep(Duration::from_millis(millis));
}
