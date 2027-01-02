# Blackjack (Rust)

A Blackjack game in Rust for one player against the dealer, with real casino rules: 6 decks, the dealer stands on every 17, Blackjack pays 3:2.

> **Status:** The console game is complete and playable on Linux. The graphic version runs on the [Loadout Lab Engine](https://github.com/ShinlchiKudo/loadoutlab-engine) and supports complete rounds with animated cards and 3D chips, a main menu, and settings in English and German.

## Features

- A 6-deck shoe with a cut card and a discard pile; the shoe is reshuffled when the cut card is reached
- Every casino action: hit, stand, double, surrender, insurance and split (up to 4 hands, double after split)
- 10 tables with five fixed bets each; a new table opens with every 1000 chips
- All-in before any round with all your chips; below the smallest bet ("last chance") it is the only bet left
- The game saves itself after every action and continues where you stopped
- Statistics for the current game and for all games: win rate, biggest win, longest win streak, Blackjacks and more
- Settings in the graphic version: English or German, speed, volume, window or fullscreen, resolution, edge smoothing, VSync, a frame rate limit and your own keys
- Chips only, no real money

## Download

**[All Windows and Linux downloads, including earlier alpha versions](https://github.com/ShinlchiKudo/blackjack-rust/releases)**

Choose a release and expand its Assets section. You do not need Rust to play. Download the zip for your system, unpack it and start `blackjack.exe` (Windows) or `blackjack` (Linux). Keep the `assets` folder next to the program.

These are early alpha versions. Windows may warn about an unknown publisher, because the program isn't signed: choose "More info", then "Run anyway". If the game closes by itself, it leaves a file `error.txt` next to the program that says why.

## Playing from the source code

You need [Rust](https://www.rust-lang.org/tools/install) (stable, edition 2024). On Linux the sound of the graphic version also needs the files of ALSA for building: `sudo apt install libasound2-dev pkg-config` on Ubuntu and Debian, `alsa-lib-devel` on Fedora, `alsa-lib` on Arch.

```sh
git clone https://github.com/ShinlchiKudo/blackjack-rust.git
cd blackjack-rust
cargo run --release --bin blackjack-console
```

The graphic version starts with `cargo run --release`. Both versions share the same save. The action buttons appear at the bottom left, the button for the tables at the bottom right, and a small box with statistics at the top right. Esc opens a menu. A button at the table goes down while you hold the mouse button and works when you let go. The buttons don't show their keys; the table below and the page "Keys" in the settings list them. After a result, any click or key starts the next round.

Click a chip to select it. It rises and spins once. Click it again, click its original spot or click the gold oval to bet. Click bare cloth to cancel. You can change or confirm your selection during the spin. The chosen chip flies to the gold oval and the other four slide away. All five return for the next round. At the same table, the previous bet or the next smaller affordable bet comes back already raised. The gold chip at the left edge is chosen like the five and goes all-in, after a question. The purple one above it is the insurance: it rises while the dealer offers it, and a click says yes. During chip, card and result playback, a click skips ahead.

To compare the chip lettering and card details without opening a save, run `cargo run -- --preview-chips`. The preview starts at table 10. Either horizontal arrow switches between tables 1 and 10. Esc closes the window.

While the graphic version loads, a small window shows how far it is. Then a short intro with sound starts; any key or click skips it. After it comes the main menu: Continue (with a save), New game, Options (the settings), Statistics, Credits and Quit. Click a button, or choose one with Up and Down and press Enter. The picture then glides to your seat; a click or key ends that at once.

At the table, Esc opens a menu with Resume, Settings, Stats and Quit. It works like the main menu, and Esc closes it again.

The settings open with Options in the main menu or in the menu at the table. Up and Down choose a row, Left and Right change its value, and the speed and the volume are sliders you can also drag. Changes count once you press "Apply"; Esc drops them. At the first start the game speaks the language of your computer: German, or else English. The volume starts at 50 %. A window has to be smaller than your screen. In fullscreen you can choose any usual resolution up to the one of your screen (at most 4K): fewer pixels make less work for the graphics card, and the texts stay sharp. Edge smoothing removes the small steps along the edges of cards and chips: off, MSAA 2×, 4× or 8×, as far as your graphics card can do it, or TAA. More MSAA looks better but needs more power. TAA mixes several frames: everything that lies still gets completely smooth, also fine patterns, and moving edges are a bit rougher. VSync fits the frames to your screen, and FPS limits how many are drawn per second: 30, 60, 120, 240 or unlimited. It starts with 60. Without a limit the graphics card works as hard as it can, and some cards hum then.

If you have an NVIDIA RTX card and build the game yourself on Windows, you can add DLAA and DLSS with `cargo run --release --features dlss`. The [engine's README](https://github.com/ShinlchiKudo/loadoutlab-engine#dlaa-and-dlss-on-nvidia-cards) says what that needs. With DLSS the settings show one more row for its quality. The versions to download don't have them.

On the page "Keys" you can give Hit, Stand, Double, Surrender, Split, All-in, Tables, Statistics and Quit another letter: press the row, then the new letter. If another action already has it, the two swap. Y and N can't be chosen, because they answer questions. The table below shows the default keys; the console version always uses them.

Every choice is a single key press; only your name is typed and confirmed with Enter.

| Key | Action |
| --- | --- |
| 1 to 5 | Place a bet immediately |
| Up / Down, Enter | Choose and press a button in the menus or a row in the settings of the graphic game |
| Left / Right | Cycle through the five chips and the gold one in the graphic game; in the settings, change the value |
| Enter / Space | Bet the selected chip in the graphic game; with the gold one the game asks first |
| A | Go all-in; the game asks first, unless it is the only bet left |
| T | Change the table |
| 1 to 9, 0 | In the table choice: pick a table (0 is table 10); any other key keeps your table |
| I | Show the statistics |
| H | Hit |
| S | Stand |
| D | Double |
| R | Surrender |
| P | Split |
| Y | Yes (all-in, insurance, moving to a smaller table); any other key says no |
| N | New game (at game over; in the console version also at the start) |
| M | Graphic version: main menu, at game over |
| Esc | Graphic version: at the table, the menu; in the menu, the settings and the name entry, back |
| Q | Graphic version: leave the table, then M for the main menu or D for the desktop; in the middle of a round the bet is lost |

To quit, close the window (or press Ctrl+C in the console version, Quit in the main menu or Q and D at the table in the graphic one). The game is saved in your Documents folder:

- Windows: `C:\Users\<name>\Documents\Blackjack\`
- Linux: `~/Documents/Blackjack/` (or the localized folder, for example `~/Dokumente/Blackjack/`)

`save.json` holds the current game, `stats.json` the statistics of all games. The graphic version keeps its settings there, too, in `settings.toml`. You can also change it in a text editor: a value that makes no sense counts as the default.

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
| `main.rs` | The screens (main menu, name entry, table, menu at the table, table choice, statistics, settings with the keys, credits, quit question); turns keys and clicks into actions, saves, and puts the cards on the table |
| `loading.rs` | The loading screen: its picture and its bar |
| `intro.rs` | What comes before the main menu: the intro, and how to skip it |
| `credits.rs` | What the credits say, and where every line is at which moment |
| `menu.rs` | The buttons of the main menu and of the menu at the table, and how Up and Down go through them |
| `settings.rs` | The settings: their defaults and limits, reading and writing `settings.toml` |
| `settings_menu.rs` | The chosen row and the changes in the settings until "Apply" |
| `keys.rs` | The nine keys that can be changed, and how two of them swap |
| `texts.rs` | The texts in the chosen language, with the player's keys in them |
| `camera.rs` | The view of the main menu, the view from the seat, and the glide between them |
| `playback.rs` | Shows the events one after the other: first their cards move, then their texts; the result numbers |
| `table_cards.rs` | Every card on the table: where it lies and how it moves there (dealt, turned over, split, collected) |
| `dealing_shoe.rs` | The transparent shoe and the holder for the used cards, with the real number of cards, and the ways through the gap |
| `shuffling.rs` | The shuffling in the middle of the table, and the way of the used cards back into the shoe |
| `chip_tray.rs` | The dealer's chip tray: the wood, the rows of chips, and the ways of the chips into it and out of it |
| `hud.rs` | Which texts and buttons are on each screen, and where |
| `hud/menu_view.rs` | How the main menu, the entry of the name and the menu at the table look |
| `hud/credits_view.rs` | How the credits look |
| `hud/raised.rs` | The green, red and brown buttons that look 3D |
| `hud/settings_view.rs` | How the settings look: rows, arrows and the sliders |
| `layout.rs` | Where the cards, the chips, the shoe and the discard pile lie, how big the cloth is, and where the player sees it from |
| `dealer.rs` | The lady behind the table: her dress, gloves, jewelry and face |
| `dealer/hands.rs` | The ways of her hands: to the shoe, along with a card, and back to rest |
| `dealer/clay.rs` | Soft round shapes that melt together, and the triangles on their surface |
| `furniture.rs` | The table itself: cloth, leather rim, wooden frame and golden print |
| `room.rs` | The casino around the table: the carpet, and the round wall with the picture of the hall |
| `light.rs` | The casino lamp with its shadows, and how gold, wood and chips shine |
| `sign.rs` | The small wooden sign with the whole bet of the round, or with the dealer's Blackjack |
| `cards.rs` | Loads the card images |
| `preview.rs` | Shows cards and chips in a separate preview without loading a game |
| `chips.rs` | Selection, hit testing and rendering both faces of each chip |
| `chips/motion.rs` | Interruptible hover, rise, spin and return movements |
| `chips/stakes.rs` | The bets on the table: one chip per hand, two after a double |
| `chips/settling.rs` | The chips of a settled bet on their way to the player or the dealer |
| `chips/special.rs` | The gold chip for the all-in and the purple one for insurance |
| `assets.rs` | Finds the `assets` folder: next to the program, or in this repo with `cargo run` |

Its texts are in one language file each, `assets/lang/en.ftl` and `assets/lang/de.ftl`.

Tests cover the main menu, the settings, the keys, both languages, the camera, chip sizing, selection, animation, hit testing and 66 library tests, among them whole rounds with fixed cards (soft 17, split Aces, resplit, insurance, tables, game over).

```sh
cargo test
```

## Art

The card images in `assets/cards/` are made with AI: the parts (suit symbols, faces, ornaments, logo) come from Nano Banana 3, and a script (`build_cards.py`) puts them together into all 53 cards. The chip artwork in `assets/chips/` was created with Nano Banana 3 and prepared with Imagegen. The intro in `assets/intro/` was made with ChatGPT, also its sound, and so was the picture of the loading screen. The font is [Fredoka](https://github.com/google/fonts/tree/main/ofl/fredoka) (SIL Open Font License). Every asset with its source and license is listed in [`assets/CREDITS.md`](assets/CREDITS.md).

## What's next

- Check the lettering at small window sizes
- The rest of the look: the dealer gets a real model, and her hands collect the cards, pay and shuffle
- Testing the finished downloads on Windows
- More card games on the same engine, starting with Solitaire

## License

The code and the artwork are licensed under either of

- Apache License, Version 2.0 ([LICENSE-APACHE](LICENSE-APACHE))
- MIT license ([LICENSE-MIT](LICENSE-MIT))

at your option.

The Loadout Lab logo is not covered by this license: all rights reserved. It appears on the card back (`assets/cards/back.png`), in the `logo_3d` files under `assets/cards/parts/` and in the intro (`assets/intro/loadout-lab.webm`). You may share it as part of this unchanged game; for your own version, please use a different card back and leave out the intro.

The fonts (SIL Open Font License) and the table cloth from Poly Haven (CC0) keep their own licenses; see [`assets/CREDITS.md`](assets/CREDITS.md).

The libraries inside the program keep their own licenses, too. The script [`licenses.py`](.github/scripts/licenses.py) collects their texts for every new download, in the folder `licenses` next to the game.

Unless you explicitly state otherwise, any contribution intentionally submitted for inclusion in the work by you, as defined in the Apache-2.0 license, shall be dual licensed as above, without any additional terms or conditions.

## Changelog

### Unreleased

- The table stands in a casino now: a dark red carpet around it, and behind the main menu a big hall with lamps, tables and slot machines.
- A dealer stands behind the table: a lady in a black evening dress with long ivory gloves. For now she is made of simple shapes. The main menu shows the table from farther back, so all of her is in the picture.
- The dealer deals with her own hands: she takes every card out of the shoe and turns it over right there, and she turns over her face-down card like the page of a book.
- The king, the queen and the jack have new pictures. The figures look out of the gold frame at the top, and the suit is only in the corners of the card.
- Spades, hearts, diamonds and clubs have an engraved pattern on all cards.
- The shoe is a transparent dealing shoe now, and the used cards lie in a transparent holder. Both show how many cards there really are, and a yellow cut card shows when the shoe will be shuffled.
- Cards slide out of the shoe through the gap at its front.
- When the cut card is reached, the cards are shuffled in the middle of the table before they go back into the shoe, card by card. After the first second any key or a click skips it.
- The dealer has a wooden chip tray with a row for every color. Winnings come out of it, lost bets go into it, and the rows grow and shrink with them.
- The dealer's total no longer counts the face-down card after a surrender or a bust.

### v0.6.0-alpha

- The game starts with an intro, a short video with sound. Any key or click skips it.
- The menus have a new look: a golden title, and buttons in green, wood brown and red that go down when you press them.
- New in the main menu: the credits. They run over the screen as in a film; Esc or "Back" ends them.
- A small window with a bar shows how far loading is. The empty white window at the start is gone.
- New setting: the volume. It starts at 50 %. So far only the intro has sound.
- Edge smoothing has a new kind: TAA. It mixes several frames, so the table, cards and chips get completely smooth while they lie still. Moving cards and chips stay sharp and leave no trail. The game still starts with MSAA 4×.
- The frame rate limit starts at 60 now. If your settings already say something else, they stay as they are.
- The rows of the settings are a little closer together.
- Every download now contains the license texts of all libraries, in the folder `licenses`.
- For NVIDIA RTX cards there are DLAA and DLSS with three qualities, but only if you build the game yourself with the feature `dlss`. The downloads don't have them.

Your save and your settings from an earlier version still work. This version was played only on Windows so far, not on Linux.

### v0.5.0-alpha

- The table is a real half-round Blackjack table now: a padded leather rim, a wooden frame, and the rules printed in gold on the cloth.
- You see the whole table from your seat, from a bit higher and farther back.
- A warm lamp lights the table. Gold, wood and chips shine in it, and cards, chips, the sign and the shoe throw soft shadows.
- The small statistics stand at the top right beside the shoe, and "Choose your bet:" right above the chips.
- Your bet stands on a small wooden sign beside the dealer's cards.
- Hit, Stand, Double and Split are green buttons that go down when you press them, Surrender is a red one, and the button for the tables is a small casino table.
- The table and your money stand at the top left, the money in green letters like on a bank note. Everything at the edges now stays at the edge of the window, whatever its shape.
- Chips slide over the rim to you and back. The messages "Double!" and "Split!" are gone; cards and chips show it.
- "Push!" slides out of the oval in orange letters and fades away, and a golden "BlackJack!" goes to you together with the chips. When the dealer has Blackjack, the small sign turns over and says so.
- "Bust!" and "Dealer bust!" are gone; a total over 21 is red. The insurance is asked right beside the purple chip.
- New setting: edge smoothing for cards, chips and the table, off or MSAA 2×, 4× or 8×. The game offers only what your graphics card can do and starts with 4×.

Your save and your settings from an earlier version still work. The new look was played on Linux and Windows, the edge smoothing only on Windows so far.

### v0.4.1-alpha

- The gold chip for the all-in and the purple one for insurance now lie on your side, at the left edge, with "All-in" and "Insurance" on them. The gold one is chosen like the five bet chips, also with Left and Right, and asks before it bets everything. The purple one rises while the dealer offers insurance.
- The buttons "All-in" and "Next round" are gone. After a result, any click or key goes on.
- "Tables" stands at the bottom right, and the small statistics under the shoe. The messages stand right under the discard pile.
- Money is shown in dollars in English and in euros in German. The chips still show plain numbers.
- "Choose your bet:" stands in the middle above the chips, and the buttons no longer show their keys. The keys still work.
- New settings: VSync on or off, and a frame rate limit (30, 60, 120, 240 or unlimited). VSync is on at first; before, it depended on the graphics driver.

Your save and your settings from an earlier version still work. The new settings and the new table were played on Linux; Windows isn't tested yet.

### v0.4.0-alpha

**Menus and settings**

- The game starts with a main menu beside the table: Continue, New game, Options, Statistics and Quit. From there the picture glides to your seat.
- Esc opens a menu at the table: Resume, Settings, Stats and Quit. At the top right only the button for the tables and the small statistics are left.
- The settings: language, speed (50 % to 300 %), window or fullscreen, resolution and your own keys. They count once you press "Apply" and are kept for the next start.
- The graphic version speaks English and German. At the first start it takes the language of your computer.
- In fullscreen you can choose any usual resolution up to the one of your screen, at most 4K. Texts always stay sharp.
- Nine keys can be changed. If a key is already taken, the two actions swap.

**At the table**

- Go all-in before any round: click the gold chip or the button, or press A. The game asks first. The console version can do it, too.
- Insurance has a purple chip: click it to say yes.
- The dealer pays with chips. Won chips slide to you, lost ones to the dealer.
- A double lays a second chip, and after a split every hand has its own. The whole bet of the round stands next to the gold oval.
- The messages are shorter and stand at the left edge above your cards. The flying number shows what you win or lose.
- "Push!" can be read for two seconds, and the news about a new table disappears after five.

**Fixed**

- A bet key pressed right at the end of a round no longer leaves the old cards on the table.

Your save from an earlier version still works. Fullscreen on Linux and real 4K screens aren't tested yet.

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
