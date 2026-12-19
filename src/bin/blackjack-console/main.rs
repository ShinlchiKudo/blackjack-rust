//! The console (text) version of Blackjack. The rules live in the library
//! (`src/lib.rs`); this program only reads keys and prints.

mod console;

fn main() {
    console::run();
}
