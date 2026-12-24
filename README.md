# Blackjack (Rust)

A Blackjack game in Rust for one player against the dealer, with real casino rules: 6 decks, the dealer stands on every 17, Blackjack pays 3:2.

> **Status:** The console game is complete and playable on Linux. The graphic version runs on the [Loadout Lab Engine](https://github.com/ShinlchiKudo/loadoutlab-engine) and supports complete rounds with animated cards and selectable 3D chips.

## Features

- A 6-deck shoe with a cut card and a discard pile; the shoe is reshuffled when the cut card is reached
- Every casino action: hit, stand, double, surrender, insurance and split (up to 4 hands, double after split)
- 10 tables with five fixed bets each; a new table opens with every 1000 chips
- "Last chance": below the smallest bet, the player goes all-in with the chips that are left
- The game saves itself after every action and continues where you stopped
- Statistics for the current game and for all games: win rate, biggest win, longest win streak, Blackjacks and more
- Chips only, no real money

## Download

**[All Windows and Linux downloads, including earlier alpha versions](https://github.com/ShinlchiKudo/blackjack-rust/releases)**

Choose a release and expand its Assets section. You do not need Rust to play. Download the zip for your system, unpack it and start `blackjack.exe` (Windows) or `blackjack` (Linux). Keep the `assets` folder next to the program.

These are early alpha versions. Windows may warn about an unknown publisher, because the program isn't signed: choose "More info", then "Run anyway". If the game closes by itself, it leaves a file `error.txt` next to the program that says why.

## Playing from the source code

You need [Rust](https://www.rust-lang.org/tools/install) (stable, edition 2024).

```sh
git clone https://github.com/ShinlchiKudo/blackjack-rust.git
cd blackjack-rust
cargo run --release --bin blackjack-console
```

The graphic version starts with `cargo run --release`. Both versions share the same save. The action buttons appear at the bottom left, with settings, tables, quit and statistics at the top right.

Click a chip to select it. It rises and spins once. Click it again, click its original spot or click the gold oval to bet. Click bare cloth to cancel. You can change or confirm your selection during the spin. The chosen chip flies to the gold oval and the other four slide away. All five return for the next round. At the same table, the previous bet or the next smaller affordable bet comes back already raised. During chip, card and result playback, a click skips ahead.

To compare the chip lettering and card details without opening a save, run `cargo run -- --preview-chips`. The preview starts at table 10. Either horizontal arrow switches between tables 1 and 10. Esc closes the window.

Every choice is a single key press; only your name is typed and confirmed with Enter.

| Key | Action |
| --- | --- |
| 1 to 5 | Place a bet immediately |
| Left / Right | Cycle through the five chips in the graphic game |
| Enter / Space | Confirm the selected chip in the graphic game |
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
| Esc | Graphic version: at the table, the settings (for now only the statistics); in the name entry, back to your saved game |
| Q | Graphic version: leave the table, then M for the main menu (the start screen for now) or D for the desktop; in the middle of a round the bet is lost |

To quit, close the window (or press Ctrl+C in the console version, Q and D in the graphic one). The game is saved in your Documents folder:

- Windows: `C:\Users\<name>\Documents\Blackjack\`
- Linux: `~/Documents/Blackjack/` (or the localized folder, for example `~/Dokumente/Blackjack/`)

`save.json` holds the current game, `stats.json` the statistics of all games.

## How the code is built

The project is one Cargo package with a library and two programs:

- **Library `blackjack`** (`src/lib.rs`): all rules as a state machine, without any screen or keyboard code
- **Graphic program `blackjack`** (`src/bin/blackjack/`): shows the game on the Loadout Lab Engine
- **Console program `blackjack-console`** (`src/bin/blackjack-console/`): reads keys and prints text

A front-end talks to the rules in three steps: ask what the game is waiting for (`phase()`), send the player's choice (`apply(action)`), and show the events that come back. The console version prints them; the graphic version shows them on the table, one after the other. That way both versions share exactly the same rules.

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

The graphic program has a few files of its own in `src/bin/blackjack/`:

| File | What it does |
| --- | --- |
| `main.rs` | The screens (start, name entry, table, table choice, statistics, settings, quit question); turns keys and clicks into actions, saves, and puts the cards on the table |
| `playback.rs` | Shows the events one after the other: first their cards move, then their texts; the result numbers |
| `table_cards.rs` | Every card on the table: where it lies and how it moves there (dealt, turned over, split, collected) |
| `hud.rs` | Which texts and buttons are on each screen, and where |
| `layout.rs` | Where the cards, the chips, the shoe and the discard pile lie |
| `cards.rs` | Loads the card images |
| `preview.rs` | Shows cards and chips in a separate preview without loading a game |
| `chips.rs` | Selection, hit testing and rendering both faces of each chip |
| `chips/motion.rs` | Interruptible hover, rise, spin and return movements |
| `assets.rs` | Finds the `assets` folder: next to the program, or in this repo with `cargo run` |

Its texts are in a language file, `assets/lang/en.ftl`.

Tests cover chip sizing, selection, animation, hit testing and 63 library tests, among them whole rounds with fixed cards (soft 17, split Aces, resplit, insurance, tables, game over).

```sh
cargo test
```

## Art

The card images in `assets/cards/` are made with AI: the parts (suit symbols, faces, ornaments, logo) come from Nano Banana 3, and a script (`build_cards.py`) puts them together into all 53 cards. The chip artwork in `assets/chips/` was created with Nano Banana 3 and prepared with Imagegen. The font is [Fredoka](https://github.com/google/fonts/tree/main/ofl/fredoka) (SIL Open Font License). Every asset with its source and license is listed in [`assets/CREDITS.md`](assets/CREDITS.md).

## What's next

- Check the lettering at small window sizes and animate the flight to the betting spot
- A main menu, settings with German and the final look of the table
- Testing on Windows
- More card games on the same engine, starting with Solitaire

## License

The code is licensed under either of

- Apache License, Version 2.0 ([LICENSE-APACHE](LICENSE-APACHE))
- MIT license ([LICENSE-MIT](LICENSE-MIT))

at your option.

The card images in `assets/cards/` are not covered by this license: all rights reserved. The font and the textures keep their own licenses; see [`assets/CREDITS.md`](assets/CREDITS.md).

Unless you explicitly state otherwise, any contribution intentionally submitted for inclusion in the work by you, as defined in the Apache-2.0 license, shall be dual licensed as above, without any additional terms or conditions.

## Changelog

### v0.3.0-alpha

- The chosen chip flies to the gold oval in a short arc and lands flat. The other four slide out of view. The first card follows after the landing.
- All five chips slide back in for the next round. The previous bet or the next smaller affordable bet returns already raised. After a table change they come back with the new values.
- The chips stay on the table during the round and behind menus, where they don't react to the mouse.
- The next round starts half a second after the result instead of three seconds.
- A click or key press during the flight finishes the chips and cards at once.
- The "Bet" label appears together with the cards, so it no longer covers the chips.

### v0.2.0-alpha

- Choose one of five 3D chips with the mouse or arrow keys. Click the selected chip or the gold oval, or press Enter or Space to bet. Keys 1 to 5 still bet immediately.
- The selected chip rises and spins once. Both sides show its value. Switch chips or place the bet at any time during the spin.
- At the same table, the previous bet or the next smaller affordable bet starts raised. Click bare cloth to clear the selection.
- The table now has black Floral Jacquard cloth from [Poly Haven](https://polyhaven.com/a/floral_jacquard), a stitched gold betting oval and messages at the lower left.
- Chip values have smoother edges and more room for four digits. A separate preview shows tables 1 and 10 without opening a save.

### 2026-12-21: Betting chips on the table

- The graphic game shows five 40 mm chips in a shallow arc during betting
- The values change with the table. The on-screen buttons still handle bets and can overlap the first two chips
- Release packages include the finished chip images and omit the source artwork

### 2026-12-20: Versions to download

- The game can be downloaded for Windows and Linux and starts with a double click, without Rust
- GitHub builds both zip files (Actions > Release > Run workflow, with a version like `v0.1.0-alpha`)
- The graphic version finds its files next to the program, so it runs from any folder
- On Windows no console window opens behind the game; after a crash `error.txt` says what went wrong

### 2026-12-20: The mouse in the graphic version

- Every key is also a button: a click does what the key written on it does; the button under the mouse lights up, dimmed ones don't
- The table has a new layout: the bets, the actions and the answers to questions at the bottom left; at the top right "(Esc) Settings", "(T) Tables", "(Q) Quit" and a small box with rounds, win rate, biggest win and win streak
- Esc opens a first settings screen (for now with the statistics); the statistics lead back to it
- Q asks "Leave the table?": M goes to the start screen, D closes the game; in the middle of a round the question says that the bet is lost
- A click beside the buttons does nothing, only while things move it skips ahead like any key

### 2026-12-19: Moving cards in the graphic version

- The cards slide out of the shoe face down and turn face up at their places; the dealer's second card turns over at the reveal
- The card of a double lies sideways; after a split the hands move apart before each gets its card
- When the next round starts, all cards slide to the discard pile
- Each hand's result glides out of its bet: "+100" in green into your chips (the total grows when it arrives), "−100" in red down
- Any key finishes all movements at once

### 2026-12-19: Start, table choice and statistics in the graphic version

- The graphic version starts like the console version: "Welcome back" with your save (N starts a new game), or the name entry (up to 16 characters, Enter confirms; Esc goes back to your save)
- T in the bet menu shows the opened tables in rows of five, your table in green; a table's key sits down there
- I in the bet menu shows the statistics of this game and of all games side by side
- "(T) Change table" and "(I) Stats" join the bets in the row of keys; "Press T to change tables." follows a new table

### 2026-12-19: Whole rounds in the graphic version

- The graphic version plays whole rounds: hit, stand, double, surrender, split, insurance, "Last chance" and game over
- Chips, bets, totals and messages are on the screen; keys that aren't possible right now are dimmed
- The dealer draws card by card, and any key skips ahead
- The game saves after every action, in the same save as the console version
- All texts of the graphic version come from a language file (`assets/lang/en.ftl`)
