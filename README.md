# Blackjack (Rust)

A Blackjack game in Rust for one player against the dealer, with real casino rules: 6 decks, the dealer stands on every 17, Blackjack pays 3:2.

> **Status:** the text version in the console is complete and playable (tested on Linux). A graphic 2.5D version on the [Loadout Lab Engine](https://github.com/ShinlchiKudo/loadoutlab-engine) is being built: so far it shows the table and deals the first cards.

## Features

- A 6-deck shoe with a cut card and a discard pile; the shoe is reshuffled when the cut card is reached
- Every casino action: hit, stand, double, surrender, insurance and split (up to 4 hands, double after split)
- 10 tables with five fixed bets each; a new table opens with every 1000 chips
- "Last chance": below the smallest bet, the player goes all-in with the chips that are left
- The game saves itself after every action and continues where you stopped
- Statistics for the current game and for all games: win rate, biggest win, longest win streak, Blackjacks and more
- Chips only, no real money

## Playing

You need [Rust](https://www.rust-lang.org/tools/install) (stable, edition 2024).

```sh
git clone https://github.com/ShinlchiKudo/blackjack-rust.git
cd blackjack-rust
cargo run --release --bin blackjack-console
```

The graphic version starts with `cargo run --release`. It is still being built: so far a key from 1 to 5 places a bet and deals the first cards. Both versions share the same save.

Every choice is a single key press; only your name is typed and confirmed with Enter.

| Key | Action |
| --- | --- |
| 1 to 5 | Pick a bet |
| T | Change the table |
| 1 to 9, 0 | In the table choice: pick a table (0 is table 10); any other key keeps your table |
| I | Show the statistics |
| H | Hit |
| S | Stand |
| D | Double |
| R | Surrender |
| P | Split |
| Y | Yes (insurance, moving to a smaller table); any other key says no |
| N | New game (at the start and at game over) |

To quit, close the window (or press Ctrl+C). The game is saved in your Documents folder:

- Windows: `C:\Users\<name>\Documents\Blackjack\`
- Linux: `~/Documents/Blackjack/` (or the localized folder, for example `~/Dokumente/Blackjack/`)

`save.json` holds the current game, `stats.json` the statistics of all games.

## How the code is built

The project is one Cargo package with a library and two programs:

- **Library `blackjack`** (`src/lib.rs`): all rules as a state machine, without any screen or keyboard code
- **Graphic program `blackjack`** (`src/bin/blackjack/`): shows the game on the Loadout Lab Engine
- **Console program `blackjack-console`** (`src/bin/blackjack-console/`): reads keys and prints text

A front-end talks to the rules in three steps: ask what the game is waiting for (`phase()`), send the player's choice (`apply(action)`), and show the events that come back. The console version prints them; the graphic version will turn them into animations. That way both versions share exactly the same rules.

| Module | What it does |
| --- | --- |
| `card.rs` | Suits, ranks and cards |
| `shoe.rs` | The 6-deck shoe with cut card, discard pile and reshuffle |
| `hand.rs` | A hand with its total (soft Aces), Blackjack and bust |
| `payout.rs` | Payouts for every result and for insurance |
| `table.rs` | The 10 tables and their bets |
| `rules.rs` | The whole game: phases, actions and events |
| `save.rs` | Saving and loading as JSON |
| `stats.rs` | The statistics |

Tests: 63 unit tests, among them whole rounds with fixed cards (soft 17, split Aces, resplit, insurance, tables, game over).

```sh
cargo test
```

## Art

The card images in `assets/cards/` are made with AI: the parts (suit symbols, faces, ornaments, logo) come from Nano Banana 3, and a script (`build_cards.py`) puts them together into all 53 cards. The font is [Fredoka](https://github.com/google/fonts/tree/main/ofl/fredoka) (SIL Open Font License). Every asset with its source and license is listed in [`assets/CREDITS.md`](assets/CREDITS.md).

## What's next

- The graphic 2.5D version on the Loadout Lab Engine, with keyboard and mouse, in English and German
- Testing on Windows
- More card games on the same engine, starting with Solitaire

## License

The code is licensed under either of

- Apache License, Version 2.0 ([LICENSE-APACHE](LICENSE-APACHE))
- MIT license ([LICENSE-MIT](LICENSE-MIT))

at your option.

The card images in `assets/cards/` are not covered by this license: all rights reserved. The font and the textures keep their own licenses; see [`assets/CREDITS.md`](assets/CREDITS.md).

Unless you explicitly state otherwise, any contribution intentionally submitted for inclusion in the work by you, as defined in the Apache-2.0 license, shall be dual licensed as above, without any additional terms or conditions.
