# Blackjack – Game Concept

Florian Schörgenhuber · Dec 25, 2026

A Blackjack game for one player against the dealer, with real casino rules: 6 decks, the dealer stands on 17, Blackjack pays 3:2. It starts as a text game in the console; the finished game has graphics.

Status (Dec 25, 2026): the Blackjack rules, the console version, saving and statistics are finished. The graphic version runs on the Loadout Lab Engine (its own repo `loadoutlab-engine`, with its own concept): feature 1 (the cards on the table), feature 2 (whole rounds, start, table choice, statistics), feature 3 (movement) and feature 4, part 1 (the mouse: every key is also a button, the new table layout, the settings and the quit question) are done. Feature 4, part 2 is underway. The engine reports Left and Right (4.2.1). The engine builds rounded discs (4.2.2). The five chips show the current bets with smoother lettering (4.2.3c). The stitched gold oval is in place on black Jacquard cloth (4.2.4). Chip selection (4.2.5) now includes interruptible selection animations (4.2.6). The developer checked the chips in regular play on Windows and was happy with them. The chosen chip now flies to the betting spot and all five return for the next round (4.2.7). The developer checked that in regular play as well and was very happy with it. Details are in Current state of the code.

## Goal and scope

- One player against the dealer, playing with chips (no real money)
- Every casino action: hit, stand, double, surrender, insurance and split
- 10 tables with fixed bets; a new table opens with every 1000 chips
- The game is saved: the player continues where they stopped (see Saving)
- First a text game in the console, played with single key presses
- The finished game: 2.5D graphics, played with keyboard or mouse
- Not planned: several players

## Rules

Standard casino rules: 6 decks, the dealer stands on 17, Blackjack pays 3:2. All chip amounts are whole numbers, and every division rounds down.

### Shoe

- 6 standard decks of 52 cards, so 312 cards, shuffled together
- After every shuffle, a cut card is placed at a random position 52 to 104 cards before the end
- When the cut card is reached, the current round is played to the end; the shoe is reshuffled before the next round
- Used cards go to a discard pile after every round; the reshuffle puts them back into the shoe

### Card values

- 2 to 10: the number on the card; Jack, Queen, King: 10
- Ace: 11, or 1 if 11 would put the hand over 21 (Ace + Ace + 9 = 21)
- Blackjack: exactly 2 cards worth 21 (an Ace and a 10-value card)
- Bust: a hand over 21

### Chips and betting

- A new game starts with 1000 chips at table 1
- Bets are fixed: each table offers 5 bets, chosen with the keys 1 to 5 (see Tables); the bet is taken right away
- A bet is only possible with enough chips for it
- Last chance: with fewer chips than table 1's smallest bet (20), the player goes all-in with the chips that are left, so no chips are ever stuck
- At 0 chips the game is over: N starts a new game with 1000 chips, any other key quits
- No "play again?" question after each round; the player quits by closing the window

### Dealing and the dealer

- Deal order: player, dealer, player, dealer; only the dealer's first card is shown
- If the dealer or the player has Blackjack after the deal (and after insurance), the round ends at once
- The dealer draws until 17 or more and stands on every 17, also a soft 17 (with an Ace counted as 11)
- The dealer does not play when the player busted or surrendered

### Player actions

| Action | Key | Allowed when | What happens |
|---|---|---|---|
| Hit | H | Any time during the turn | One more card; bust ends the turn, 21 stands automatically |
| Stand | S | Any time during the turn | The turn ends |
| Double | D | First two cards only, and chips at least equal to the bet | The bet is doubled, exactly one card, the turn ends |
| Surrender | R | First two cards only, not after a split | The hand gives up, half the bet comes back, the dealer does not play |
| Insurance | Y, any other key says no | Dealer's first card is an Ace, the player has no Blackjack and enough chips; asked before the Blackjack check | Costs half the bet; pays 2:1 if the dealer has Blackjack, otherwise it is lost |
| Split | P | A pair of the same rank, and chips for a second bet | Two hands, each with the same bet (see Split) |

### Split

- Only pairs of the same rank can be split: Ace + Ace, Queen + Queen, 7 + 7
- The new hand gets a bet equal to the first one, taken from the chips
- Each hand gets a second card and is played on its own, one after the other
- A new pair can be split again, up to 4 hands
- Every split hand may double, as long as it has 2 cards and the chips are enough
- Split Aces: each Ace gets exactly one card, then the hand stands; Aces can't be split again
- 21 with two cards after a split counts as 21, not as Blackjack (pays 1:1)
- Insurance stays one per round, no matter how many hands

### Payouts

The player gets back the chips below; the bet was already taken when it was placed.

| Result | Chips back | Net result |
|---|---|---|
| Win (dealer busts, or higher total) | bet × 2 | + bet |
| Blackjack (player only) | bet + bet × 3 / 2 | + 1.5 × bet, rounded down |
| Push (same total, or both Blackjack) | bet | 0 |
| Loss (bust, lower total, dealer Blackjack) | 0 | − bet |
| Surrender | bet / 2 | − half the bet |
| Insurance, dealer has Blackjack | insurance × 3 | + 2 × insurance |

A doubled hand uses the same rows with the doubled bet.

## Tables

Ten tables with five fixed bets each. A new table opens with every 1000 chips, up to table 10 at 10 000 chips.

### How tables work

- Table 1 is always open; table N opens the first time the player has N × 1000 chips
- An opened table stays open until game over (or a new game), even when the chips drop below its opening amount again
- Before each bet the player sees the current table and its 5 bets; T changes the table
- The table choice (T) shows all opened tables with their bet range; the player may sit at any of them, also at one where they can't pay any bet
- In the table choice the keys 1 to 9 pick tables 1 to 9 and the key 0 picks table 10; any other key keeps the current table; the key of a table that isn't open yet keeps the current table too and shows "Table 7 isn't open yet."
- A higher table only offers bigger bets; rules and payouts stay the same
- With more than 10 000 chips the player stays at table 10, the highest one
- When the player reaches a new table for the first time, a message says so; the player stays at their table until they press T

### Moving to a smaller table

- When the player can't pay the smallest bet of their table, the game asks whether to move to a smaller table: Y moves, any other key stays
- Yes: the player moves to the highest opened table whose smallest bet they can pay
- No: the player stays at the table but can't bet there
- The question comes (1) after a round, when the chips fall below the table's smallest bet, and (2) every time the player tries to bet at such a table
- If only some bets are too expensive but the smallest one can be paid, there is no question, only "You don't have enough chips for this bet!"
- At table 1 there is no question; below 20 chips "Last chance" applies
- Below 20 chips at a higher table there is no question either: the player moves to table 1 at once and "Last chance" applies

### Bets per table

Table 1 has the bets 20, 40, 100, 200 and 300. Table N has N times these bets. The key above each column picks that bet.

| Table | Opens at | 1 | 2 | 3 | 4 | 5 |
|---|---|---|---|---|---|---|
| 1 | Start | 20 | 40 | 100 | 200 | 300 |
| 2 | 2000 | 40 | 80 | 200 | 400 | 600 |
| 3 | 3000 | 60 | 120 | 300 | 600 | 900 |
| 4 | 4000 | 80 | 160 | 400 | 800 | 1200 |
| 5 | 5000 | 100 | 200 | 500 | 1000 | 1500 |
| 6 | 6000 | 120 | 240 | 600 | 1200 | 1800 |
| 7 | 7000 | 140 | 280 | 700 | 1400 | 2100 |
| 8 | 8000 | 160 | 320 | 800 | 1600 | 2400 |
| 9 | 9000 | 180 | 360 | 900 | 1800 | 2700 |
| 10 | 10 000 | 200 | 400 | 1000 | 2000 | 3000 |

### Why these steps

- Smallest bet 2 %: at the opening amount, a player survives 50 lost rounds in a row. The calm way to play.
- Biggest bet 30 %: three lost max bets in a row nearly empty the chips. Risky, but possible.
- Overlap: neighbouring tables share bets (table 1 and 2 both have 40 and 200), so moving up is no big jump.
- Steps of 20: half a bet (surrender, insurance) and 3:2 (Blackjack) always give whole tens, so no odd chips are left over.
- Same game, bigger stakes: table 10 plays exactly like table 1, just like in a real casino.

## Saving

- The game keeps the player's name, chips, opened tables and the table the player sits at
- The player quits by closing the window, so the state is saved after every action (every bet, insurance, double, split, table change and round)
- Closing the window in the middle of a round loses the bet; it doesn't give the chips back
- On the next start the game continues with exactly this state: "Welcome back Flo! You have 2340 chips." / "(Any Key) Continue (N) New game"
- N starts a new game: the name is asked again and the old save is replaced
- The saved state is only reset by game over (the save file is deleted) or a new game
- The shoe is not saved; every start has a freshly shuffled shoe
- The save file is a small JSON file in the user's Documents folder, so the game works the same on Windows and Linux:
  - Windows: `C:\Users\<name>\Documents\Blackjack\save.json`
  - Linux: `~/Documents/Blackjack/save.json` (or the localized folder, for example `~/Dokumente`)
- The all-time statistics are a second file in the same folder, `stats.json`; it is never deleted

## Statistics

Decided Dec 15, 2026. The game keeps two sets of the same numbers side by side:

- This game: reset at game over and at a new game; saved in `save.json`
- All time: all games together, never reset; saved in `stats.json` (later the base for Steam achievements)

What is counted:

- Rounds played; won / lost / push; win rate (won rounds in percent of all rounds, rounded down)
- Biggest win and biggest loss in one round; most chips ever; longest win streak
- Blackjacks; doubles (and how many doubled hands won); splits; surrenders; insurances; highest table opened

How a round counts:

- A round counts by its net result: all hands and the insurance together, compared with the chips before the bet
- More chips back than bet: win. Fewer: loss. Exactly the same: push
- So a split round with one won and one lost hand (same bets) is a push
- Win streak: won rounds in a row; a push doesn't end it, a loss does
- Only a natural Blackjack counts as Blackjack (21 with two cards after a split doesn't)

Where the player sees them:

- Key I in the bet menu: both sets side by side
- At game over: a short summary of the game that just ended

## Round flow

One round from bet to discard; a Blackjack skips both turns.

1. Reshuffle if the cut card was reached
2. Pick table and bet
3. Deal 2 cards each
4. Insurance if the dealer shows an Ace
5. Anyone has Blackjack? Yes: settle the Blackjack, go to step 9
6. Player turn: H, S, D, R or P (the only place with choices)
7. Bust or surrendered? Yes: the dealer skips, go to step 8. No: the dealer draws until 17
8. Settle the round
9. Discard all cards
10. Chips left? Yes: next round (step 1). No: game over; N starts a new game, any other key quits

## What the player sees

The game starts as a text game in the console. Decisions are single key presses that react at once; only the name is typed and confirmed with Enter. The finished game shows the same things with graphics.

- A card shows as "Rank of Suit", for example "Ace of Spades"
- A hand shows its cards joined with ", " and the total in brackets, for example "Ace of Spades, King of Hearts (21)"
- Before the dealer's turn, only the dealer's first card is shown, with its value

| Situation | Message |
|---|---|
| Start | Welcome to the Casino / What's your name? / Welcome Flo! |
| Start with a save | Welcome to the Casino / Welcome back Flo! You have 2340 chips. / (Any Key) Continue (N) New game |
| Bet menu | Table 1 · You have 1000 chips. Choose your bet: |
| Bet keys | (1) 20 (2) 40 (3) 100 (4) 200 (5) 300 (T) Change table (I) Stats |
| Bet too expensive | You don't have enough chips for this bet! |
| Last chance | Last chance! You go all-in with 10 chips. |
| Wrong key at the bet | !! Press 1 to 5, T or I !! |
| Statistics (key I) | A table "Statistics / This game / All time" with one row per number |
| Change table | Choose a table: (1) 20–300 (2) 40–600 (3) 60–900, only opened tables are shown, (0) is table 10 |
| New table | New table unlocked: Table 3! / Press T to change tables. |
| Smallest bet too expensive | You can't pay the smallest bet here. Move to table 2? (Y) Yes (Any Key) No |
| Moved down | You move to table 2. |
| Table not open (table choice) | Table 7 isn't open yet. |
| Bet placed | You bet 100 chips, 900 left. |
| Hands | Your hand: … (15) / Dealer hand: Four of Spades (4) |
| Insurance | Dealer shows an Ace. Insurance for 50 chips? (Y) Yes (Any Key) No |
| Turn | (H) Hit (S) Stand (D) Double (R) Surrender (P) Split |
| Wrong key in the turn | !! Press H, S, D, R or P !! |
| Not allowed | You can't double now! / You can't surrender now! / You can't split now! |
| Split | Split! Hand 1: … / Hand 2: … / Now playing hand 1 |
| Double | Double! Your bet is now 200. Your hand: … |
| Turn ends | Bust! / 21! Stand |
| Dealer | Dealer hand: … / Dealer bust! |
| Result | You win 100 chips. / You lose 100 chips. / Push! |
| Blackjack | BlackJack! You win 150 chips! / Dealer has Blackjack! You lose 100 chips. / Push! Both have Blackjack! |
| Surrender | You surrender and get 50 chips back. |
| Insurance result | Insurance pays 100 chips! / No Blackjack. You lose your insurance (50 chips). |
| After each result | You have 1000 chips. |
| Reshuffle | Cut card reached, shuffling the shoe… |
| Game over | You're out of chips. Game over! / This game: 42 rounds · 47% won · biggest win 450 · most chips 2340 · longest win streak 5 / (N) New game (Any Key) Quit |

## Finished game

The finished game is a 2.5D Blackjack game on an own game engine. Blackjack is the first game on that engine; more card games, like Solitaire, can follow.

- Graphics: colorful, sculpted 2.5D with crisp card artwork, legible numbers and smooth edges. See Look and camera in the engine concept.
- Mouse: the main way to play (decided Dec 19, 2026): buttons on the screen for every action, from hit, stand, double, surrender and split to insurance; the five bets lie as chips on the table (click a chip to select it, then click it again or click the betting spot to place it)
- Keyboard: every action also has a key (1 to 5 still place a bet at once; Left and Right select a chip, Space or Enter places it); the keys can be changed in the settings
- Screens (decided Dec 19, 2026): a main menu (Continue, New game, Options, Statistics, Quit) instead of the welcome back screen; at the table Esc opens the settings; the quit button asks "Main menu?" or "Desktop?". Details and the planned layout are in the engine concept (Wishes for the finished look)
- Languages: English and German (all texts come from language files, so more can be added)
- Extras (decided Dec 15, 2026): statistics (done, see Statistics) and a speed setting (dealer speed, pause after the result; comes with the engine's settings)
- The console (text) version stays as a quick test and debug version of the rules
- Chips are never sold for real money (that would make it real gambling)

### Visual polish for later

The current cards and chips are accepted for feature 4.2. Use the preview of tables 1 and 10 to compare future changes at 768 × 432, 1280 × 720 and 2560 × 1368.

- [ ] Make dealer ranks and suit symbols easier to read in small windows. Check overlapping hands, especially the exposed corners.
- [ ] Add contact shadows under cards and chips. Use subtle lighting to bring out the gold stitching while keeping the oval unlit during selection.
- [ ] Keep four-digit values sharp on the 40 mm chips and check the gold rim details.
- [ ] Check card and chip edges at rest and in motion. Keep the artwork crisp as lighting and shadows are added.

### Bet chip design (feature 4, part 2)

- **Decided:** For a double, put a matching chip beside the first one. On a split, move the original chip with its hand and fly a matching chip to the new hand. Keep each bet aligned with its hand on further splits.
- **Decided:** Keep the original betting oval on the felt when splitting. Place chips on the dealer side of their hands without adding spots.
- **Decided:** Insurance uses a purple chip showing the insurance cost, with its own spot if space allows. Last Chance uses a gold chip showing the remaining balance. Florian created both designs with Nano Banana 3.
- **Replaced:** Silver was too hard to distinguish from the white betting chip.
- **Decided:** Chip sounds come with the rest of the audio after version 1.
- The new originals in `assets/chips/parts/originals/` are `Chip_All_In.webp` (gold and black) and `Chip_Insurence.webp` (purple and gold). Both still need transparent textures.
- **Decided:** Settle each hand separately. Chips slide to the player on a win or push and to the dealer on a loss or surrender. Keep the animated result numbers. On surrender, show the refund (half the bet rounded down).
- **Replaced:** The pale white hover outline and gold selection outline from 4.2.5.
- **Decided:** Hover lifts a chip by 2 mm. On an explicit click or arrow selection, the chip rises above its own slot, spins once around its upright axis and stays up with its face parallel to the screen. Both sides show the same readable value. Start with the center 35 mm above the cloth and 10 mm toward the dealer. Allow 0.20 s to rise, 0.45 s to spin and 0.05 s to settle.
- **Decided:** Selection remains responsive throughout. Both the moving chip and its original slot accept clicks. On a switch or cancellation the old chip returns from its current pose in 0.20 s. Automatic preselection slides in already upright (since 4.2.7; before that it appeared in place at once).
- **Decided:** Click a chip to select it. Click it again or click the betting spot to place the bet, with no time limit. The spot stays unlit even when a chip is selected. Allow 1 mm beyond the chip radius. Clicking another chip switches selection. Clicking bare cloth clears it.
- **Decided:** Use a 60 × 110 mm oval betting spot between the player's cards and the dealer, toward the middle of the table. Use glossy gold print on the black patterned cloth (`assets/textures/table-fabric.jpg`). Put the four suit symbols between a thicker outer oval and a thinner inner oval. Give the dark gold stitching a raised appearance with highlights and shadows. All face the player (spades at the top, hearts on the right, diamonds at the bottom, clubs on the left).
- **Decided:** Keep the cards in place if possible. Move the player's cards toward the player only if more room is needed on the dealer side.
- **Decided:** Center the oval at x = 0, z = −0.037 m. Temporarily place all table messages and questions at the lower left above the action rows. Keep hand totals and payouts with the hands.
- **Open:** Review the lower-left display immediately after the chip feature. Decide which messages to keep, including whether the chips alone make the betting prompt redundant. Check long messages and split hands.
- **Decided:** All chips keep their colors and can be selected. Check affordability only when placing a bet. The existing rules handle insufficient chips and offers to move down.
- **Decided:** At the same table, preselect the last bet or the highest affordable smaller bet. Start without a selection after changing tables, starting a new game or loading a save. The selection is never saved.
- **Decided:** Left and Right cycle through the five chips, wrapping at both ends. With no selection, Right selects white and Left selects black. Space and Enter place the selected bet and do nothing without a selection. Keys 1 to 5 still place bets immediately.
- **Decided:** Start with five 40 mm chips in a shallow arc. Keep this size after the first review of tables 1 and 10. All five slide up together, ease just past their places and settle back gently.
- **Decided:** Once a bet is accepted, the chosen chip flies to the betting spot in a short arc with a slight turn while the other four slide down out of view together.
- **Decided (Dec 24, 2026):** 4.2.7 covers the flight, the other four chips sliding away and the return of all five for the next round. Payouts, doubles, splits and the special chips follow as their own steps.
- **Decided (Dec 24, 2026):** The chip takes off at once from the pose it has at that moment, also in the middle of its spin or flat on the cloth with keys 1 to 5. On the way it tips flat and swings about 30 degrees to the side and back. It lands flat with a readable value. The first card leaves the shoe after the landing.
- **Decided (Dec 24, 2026):** When the chips return, the preselected one slides in already upright. After a table change all five chips slide in again with the new values.
- **Decided (Dec 24, 2026):** The chips stay visible but don't react while a menu or the question about a smaller table is open. The selection is kept. They used to vanish at once.
- **Decided (Dec 24, 2026):** The “Bet 100” label appears only once the player's cards lie on the table, so it doesn't cover the chips sliding away. It stays for now, because doubles and splits change the bet before they have their own chips.
- **Decided (Dec 24, 2026):** A refused bet starts no flight. Any key or click finishes the flight together with the cards. The chips at the top left drop when the chip lands. On the first look at the table the chips slide in.
- **Decided (Dec 24, 2026):** Until payouts are built, the placed chip flies back to its slot. At last chance the five chips stay away. At game over the placed chip stays until the new game.
- **Note:** The rules can move the player to table 1 at the end of a round. The chips keep the values of the old table until that round is over on the screen.
- **Decided:** In the graphic game, wait 0.5 seconds after playback, then bring the chips back as the cards are collected if betting resumes. Built in 4.2.7. The console keeps its own pause.
- **Decided:** From the smallest to the largest bet, the five chips are white, red, green, blue and black. The colors stay in that order at every table.
- **Decided:** Build the chips in code with rounded edges, a slightly raised rim and a shallow recess in the center. Continue the eight gold markings down the side. Show the full value in dark brown without separators (for example `1000`).
- Florian created five 1024 × 1024 WebP images with Nano Banana 3 in `assets/chips/parts/originals/`. Each has eight gold rim markings and a magenta background. Five transparent 1254 × 1254 PNGs in `assets/chips/` were prepared with Imagegen. Small differences in the rim and shading remain. The current artwork is accepted for this stage.
- **Open:** Keep Fredoka for now and revisit the font during the graphics pass. Another idea is lettering inspired by dollar bills.

### Engine and code structure

- The engine gets its own GitHub repo; every game is its own repo that pulls the engine in (as a git dependency)
- This repo is one Cargo package with a library and two programs:
  - Library `blackjack` (`src/lib.rs`): the rules as a state machine, without any screen or keyboard code
  - Graphic program `blackjack` (`src/bin/blackjack/`): the game on the Loadout Lab Engine; a plain `cargo run` starts it
  - Console program `blackjack-console` (`src/bin/blackjack-console/`): the console version; it only reads keys and prints; `cargo run --bin blackjack-console`
- How a front-end uses the rules: look at `phase()`, send the player's choice with `apply(action)`, show the returned events (print them, or animate cards and chips). A refused action returns an error and changes nothing.
- `card` and `shoe` are kept generic, so Solitaire can reuse them later

### GitHub downloads

- **Decided:** Version Blackjack independently of the engine. Use version tags such as `v0.2.0-alpha` for game releases. Increment the minor number for new features and the patch number for fixes during alpha development.
- **Decided:** Keep all earlier releases, tags and ZIP files available, including alpha builds after the first stable release. Link the full release archive from the README and every new release.
- For each release, update the package version in Cargo.toml and Cargo.lock, then add a matching `### v0.2.0-alpha` heading under `## Changelog` in README.md with the new version's changes. Push the engine first if needed, then the game. Run Actions → Release on the game commit with the matching tag. The workflow checks the version, reads the notes, rejects existing tags and publishes both ZIPs together.

### Release on Steam (notes)

- Players get the compiled game (`cargo build --release` gives `blackjack.exe` on Windows); they don't need Rust
- Steam Direct fee: $100 per game, paid back once the game earns $1,000
- Steamworks (achievements, Steam Cloud for the save file) through the Rust crate `steamworks`
- Linux and Steam Deck players can run the Windows version through Proton, or get a native Linux build
- Simulated gambling with free chips is allowed, but it raises the age rating (decided in Steam's content survey)

## How a front-end talks to the rules

The rules are a library (`blackjack`) that never waits for input, never prints and never draws. A front-end (the console version and the graphic version) uses it in three steps:

1. Ask what the game is waiting for: `phase()`. To enable or disable buttons: `can_double()`, `can_split()`, `can_surrender()`, `is_last_chance()`.
2. Send the player's choice: `apply(action)`. A refused action returns an error and changes nothing.
3. Show what happened: `apply` returns a list of events in order. The engine turns each event into an animation or a message and plays them one after the other.

The rules work out a whole step at once (for example the dealer's complete turn); the engine decides how fast to show it, and that is where the speed setting comes in. While `dealer_hole_hidden()` is true, the dealer's second card is face down. Chips, tables, the player's hands, the dealer's hand and both statistics can be read at any time.

| Phase (what the game waits for) | Possible actions |
|---|---|
| Betting | Bet (1 to 5), LastChance (all-in below 20 chips), ChangeTable |
| MoveDownOffer | MoveDown (yes or no) |
| Insurance | Insurance (yes or no) |
| PlayerTurn | Hit, Stand, Double, Surrender, Split |
| RoundOver | NextRound (clears the table) |
| GameOver | NewGame |

| Event | Could look like this on screen |
|---|---|
| Reshuffled | The shoe is shuffled (cut card reached) |
| BetPlaced | Chips move from the player's stack to the betting spot |
| Dealt | Two cards each; the dealer's second card lands face down |
| InsuranceNotAffordable, InsuranceTaken, InsuranceWon, InsuranceLost | Insurance chips are placed, paid out or taken |
| BlackjackSettled | The round ends at once: the dealer's card flips, Blackjack payout or loss |
| Hit, Doubled | A card flies to the hand (doubled: a second bet appears next to the first) |
| Bust, TwentyOne | The hand is marked as bust or as 21 |
| Stood, Surrendered | The hand is finished, or gives up (half the bet comes back when it is settled) |
| Split, NextHand | The hand splits into two and each gets a card; the next hand is highlighted |
| DealerReveals, DealerDraws, DealerBust | The dealer's second card flips; the dealer draws card by card; bust |
| HandSettled | One hand's result: chips are paid, pushed or taken |
| RoundEnded | The new chip count |
| TableUnlocked, MovedToTable | A new table opens; the player moves to another table |

## Open questions

- Blackjack rules: none
- Engine and the finished look: see the open questions in the engine concept

## Current state of the code

- Rust, edition 2024; one package `blackjack` with a library (rules) and two programs (graphic version and console version)
- Crates: `rand` 0.10 (shuffling, seedable `StdRng`), `crossterm` 0.29 (single key presses),
  `serde` + `serde_json` (save file as JSON), `dirs` 7 (Documents folder on Windows and Linux)

Library (`src/lib.rs`, no screen or keyboard code):
- `card.rs`: `Suit`, `Rank` (with `ALL` and `value()`, Ace = 11), `Card` with `Display` ("Ace of Spades")
- `shoe.rs`: `Shoe` with 6 decks, own random generator (`new()`, `seeded(seed)` to replay a game),
  cut card 52 to 104 before the end, discard pile, `needs_reshuffle()`, `discard()`, `reshuffle()`;
  `draw()` never crashes (an empty shoe takes the discard pile back); `stacked()` for tests
- `hand.rs`: `Hand` with `total()` (soft Aces), `is_soft()`, `is_blackjack()`, `is_bust()`,
  `is_pair()`, `split_off()`, `take_cards()`, `Display` "… (21)"
- `payout.rs`: `Outcome`, `payout()`, `insurance_cost()`, `insurance_payout()`
- `table.rs`: `COUNT`, `bets()`, `smallest_bet()`, `opened_by()`, `best_payable()`, `key()` / `from_key()`
- `stats.rs`: `Stats` (all counters), `starting()`, `record_round(net)`, `note_chips()`,
  `note_table()`, `win_rate()`
- `save.rs`: `SaveData` (version, name, chips, table, highest_table, stats), `path()`, `load()` (None
  when missing, broken or 0 chips), `store()` (temp file, then rename), `delete()`;
  `load_all_time()` / `store_all_time()` for `stats.json`; `VERSION` = 2, older saves still load
- `rules.rs`: `Blackjack` (the whole game), `Phase` (Betting, MoveDownOffer, Insurance, PlayerTurn,
  RoundOver, GameOver), `Action` (Bet, LastChance, ChangeTable, MoveDown, Insurance, Hit, Stand,
  Double, Surrender, Split, NextRound, NewGame), `Event` (what happened, with copies of the hands),
  `ActionError`; queries `can_double()`, `can_split()`, `can_surrender()`, `is_last_chance()`,
  `dealer_hole_hidden()`, `save_data()`, `game_stats()`, `all_time_stats()`; cards stay on the
  table until `NextRound`; `new(name, all_time)` and `from_save(data, all_time)`
- Tests: 63 unit tests, among them whole rounds with fixed cards (`Shoe::stacked`): soft 17, split Aces,
  resplit to 4 hands, double after split, insurance, Last chance, tables, move down, game over,
  statistics

Console version (`src/bin/blackjack-console/`: `main.rs` and `console/`):
- `console/mod.rs`: the loop (phase → key → action → print events), dealer pause 0.7 s,
  3 s pause after the result, saves `save.json` and `stats.json` after every successful action
  (before printing); key I shows the statistics, game over shows a summary
- `console/input.rs`: `read_key()` (raw mode only while waiting, upper case, Ctrl+C quits),
  `read_line()`, `clear_screen()`, `pause()`
- `console/text.rs`: all English texts of the console version in one place

Graphic version (`src/bin/blackjack/`, on the Loadout Lab Engine; features 1 to 3 and feature 4, part 1 of the engine's version 1):
- `main.rs`: `Screen` says what the player looks at and what the keys do: `WelcomeBack` (N → `NameEntry`, any other key saves and goes to the table), `NameEntry { name }` (letters type, at most `NAME_LENGTH` 16, no control characters; Backspace deletes; Enter confirms the trimmed name, an empty one does nothing; Esc goes back to `WelcomeBack`, only with a save), `Table` (the rules' `phase()` decides), `TableChoice` (`table::from_key`, then `ChangeTable`; any other key keeps the table; always back to the table), `Statistics` (any key goes back). `BlackjackGame` (rules, screen, `has_save`, texts, cards, furniture, playback, `result_time`, `save_error`) implements the engine's `Game`; `start` sets the camera, loads the font, the texts and the card images, builds the table top, the shoe and the discard pile, and loads the save: with a save `Blackjack::from_save` and `WelcomeBack`, without one an empty `Blackjack::new("", …)` that is neither shown nor saved, and `NameEntry`; `new_game(name)` builds the real game with the all-time statistics, saves (only now the old save is replaced) and says "Welcome Flo!"; `key_pressed` goes by the screen; at the table, while events are playing any key only shows the rest of them, otherwise `phase()` decides what the key means (T and I in the bet menu open the table choice and the statistics); `letter(key)` makes a key an upper-case letter (other keys are ' '); `update`: plays the next events; only on the `Table` screen it starts the next round after `RESULT_TIME` (0.5 s) and sends `LastChance` by itself (so nothing happens behind the start or a menu); then `show()`; `act()` applies an action, saves first and then hands the events to the playback, a refused action shows a message (a closed table: "Table 7 isn't open yet."); `save()` writes `save.json` and `stats.json` like the console version and deletes the save at game over; `show()` builds `engine.objects` (the furniture and `playback.table_cards.objects()`) and `engine.labels` (through `hud::View`) again for every frame. Feature 4, part 1 (the mouse): `show()` also keeps `hud.buttons` in `buttons` and gives the button under `engine.mouse()` the `HOVER_PLATE`, only when it is possible and nothing is playing; `clicked()`: while the table plays events (`is_playing()`) any click finishes them, otherwise a click on a button (`button_at()`, through `engine.label_at`) calls `key_pressed` with its key. During ordinary betting, uncovered table targets go to `chips::target_at` and `Selection`. New screens: `Settings` (I → `Statistics { from_settings: true }`, any other key → `Table`), `Statistics { from_settings }` (any key back to the settings or the table), `QuitQuestion` (M → `leave_for_main_menu()`, D saves and closes, any other key → `Table`). At the table Esc opens `Settings` and Q the `QuitQuestion` before the phase decides (Q not at game over, where it is any key and quits). `leave_for_main_menu()` saves and starts again from `save_data()` like a new start (`resume()`, shared with `start`): `WelcomeBack`, or with 0 chips the name entry; a bet in the middle of a round is lost
- `playback.rs`: the rules are always at the end of a step, the player sees it event by event. `Shown` is the table as the player sees it (table, chips, dealer, `hole_hidden`, hands with bet and result, the active hand, messages); `Playback`: `play(events)`, `update(seconds, …)`, `finish(…)` (shows the rest at once), `say(message)`, `is_running()`; `pause_after(event)` says what gets the pause of 0.7 s (`PAUSE`); every event comes in two steps: `move_cards(event)` starts its cards in `table_cards` (Dealt: player, dealer, player, the hole card face down; Hit; Doubled sideways; Split: `split()`, then a card for each of the two hands; DealerReveals and BlackjackSettled flip the hole card; DealerDraws), and once they lie still `show(event)` changes `Shown`, so totals and messages appear when the card has landed; pauses: `CARD_PAUSE` 0.2 s after Dealt, DealerReveals and DealerDraws, `PAUSE` 0.7 s after the messages to read; `SPEED` 1.0 multiplies all seconds (for the speed setting). Result numbers: `Glide` (text, win, hand, hands, payout, progress) from HandSettled and BlackjackSettled, "+win" or "−loss" (`gain`, `loss` in en.ftl), none for a push, `GLIDE` 0.8 s, all at the same time; `shown_chips()` is `shown.chips` minus the payouts still on their way, so the total jumps when a number arrives. `is_running()` is true while events wait, cards move or numbers fly; `finish()` ends all of it at once. When nothing is running anymore, `catch_up()` takes over exactly what the rules say; when the rules hold no cards anymore (after NextRound or NewGame) but cards lie on the table, it calls `collect()`; after the last `TableUnlocked` in a row "Press T to change tables." follows
- `hud.rs` (feature 4, part 1: `hud()` returns `Hud { labels, buttons }`; a `Button` is a label's place, its `Key` and `possible`; `KeyButton` (text, key, color, possible) and `button()` build them, "(Any Key)" buttons press the space bar; `key_rows(…, Align)` centers the rows of the start screens and menus and starts the table's rows at the left edge (x 40); the table's buttons: Yes/No, the actions in two rows (Hit, Stand, Double / Surrender, Split), Next round, New game/Quit; `top_right()`: "(Esc) Settings", "(T) Tables" (only in the bet menu), "(Q) Quit" (not at game over), right-aligned at `RIGHT_EDGE` 1880, stacked by `one_below_the_other()` with `COLUMN_GAP` 10 from y 56, and below them the stats box (`BOX_SIZE` 28: rounds and win rate, biggest win, win streak with the best one; it reads `playback.shown.stats`, a copy of the game statistics that `catch_up()` takes over only when everything is shown, so the box doesn't count a round before its result is on the table); dimmed ones there are no buttons, since T and Q mean something else then; `HOVER_PLATE` (0.3, 0.3, 0.3, 0.85); measured: the column spans x 1564 to 1880 and y 26 to 350, over the right part of the shoe until the camera moves; feature 3: the chips label shows `playback.shown_chips()`; `glide_label()`: a win flies with `ease_in_out` from its bet (`bet_position()`) to the middle of the chips label in `GREEN`, a loss sinks `SINK` 120 units in `RED` and fades, letters and plate): which labels are on each screen and where, in the engine's 1920 × 1080 units; `View` bundles what it reads (screen, `has_save`, rules, playback, texts). Start screens: the title "Welcome to the Casino" (`TITLE_SIZE` 64) above the text, no table and chips; the typed name ends with a cursor `|` that doesn't blink (labels center every line, so a blinking cursor would shift the name). Table: table and chips, totals, bets or results, messages and questions, the action buttons (dimmed when unavailable). The Tables button sits at the top right while betting. Press T to choose a table or I to see statistics. Statistics are also available through Settings; questions and keys wait until the playback is done. Table choice: "Choose a table:", the opened tables as keys "(1) 20–300", `TABLES_PER_ROW` 5 per row, the current one green, "(Any Key) Back" alone in the bottom row. Statistics: three labels side by side (names, this game, all time; `STATS_ROWS` and `stats_values` give the 13 rows of the console), each on its own plate. `key_rows` stacks rows of keys upwards from the bottom (`ROW_STEP` 70), `side_by_side` centers labels in a row; colors and sizes are constants at the top. Measured with the font: the statistics span 1054 × 632 units
- `table_cards.rs`: every card on the table as a thing of its own: `TableCard` (card, `Place`: `Dealer(index)`, `Player { hand, index }` or `Discard`, `sideways`, a `Mover` from the engine); `TableCards` (the cards, the number of hands, the waiting steps): `deal(card, place, face_up, sideways)` (starts in the shoe face down at `layout::shoe_start()`, slides `SLIDE` 0.3 s with `layout::SLIDE_LIFT` 1 cm, then flips `FLIP` 0.15 s with `FLIP_LIFT`, half the card's width, so it never cuts into the table; sideways is a quarter turn around y), `flip(place)`, `split(hand, hands)` (renumbers the places, all player cards slide `REARRANGE` 0.3 s to their new places), `collect()` (all cards slide `COLLECT` 0.35 s to `layout::discard_top()`, turning face down on the way, then disappear), `lie_on_table()`, `is_moving()`, `update()`, `finish()`, `objects(&Cards)`. New cards and flips are steps that wait until every card lies still, so cards come one after the other; split and collect move all cards together. Face down is half a turn around z, as in `cards.rs`
- `assets/lang/en.ftl`: all texts of the graphic version (Fluent), read when the game starts; the code asks for the names
- `cards.rs`: `Cards` loads the 52 faces (file names from the code: `format!("{rank:?}_{suit:?}")` in lower case) and the back from `assets/cards` (through `assets::path`); `objects(card, transform)` gives the two sides of a card in a pose (without a turn the face faces up and the back, turned over, faces down; a card face down is the whole card turned over, half a turn around z); `back(place)` for the top of the discard pile; `WIDTH` 63 mm, `LENGTH` 88 mm
- `assets.rs`: `path(name)` gives a file in the `assets` folder: the one next to the program (the downloaded game), otherwise the one in this repo (`CARGO_MANIFEST_DIR`, with `cargo run`). every asset file is loaded through it
- `layout.rs`: where everything lies, in meters: the camera's eye (0, 0.36, 0.4) looking at (0, 0, -0.03) (view B); the dealer's cards from (-0.011, 0.0005, -0.16), the player's from (-0.011, 0.0005, 0.1), so there is room in front of them for the bet and the keys; `CARD_STEP` (0.022, 0.0005, -0.012), so the cards overlap and each corner with the value stays visible; all hands lie centered, `HAND_STEP` 22 cm apart, closer together with 3 or 4 hands (`ALL_HANDS`, 60 cm for all of them); `dealer_card()` and `player_card()` give points (`Vec3`), `beside()` and `in_front()` say where a hand's total and bet stand; the shoe (a box 11 × 9 × 20 cm) at (0.34, 0, -0.22), the discard pile (1.2 cm high, its top shows a back) at (-0.34, 0, -0.22); `shoe_start()` (inside the shoe, 1 mm above the felt), `discard_top()` (just above the pile's top card), `SLIDE_LIFT`; `furniture()` builds the table top (1.6 × 0.9 m), the shoe and the pile
- `Cargo.toml`: `default-run = "blackjack"`; the engine as a git dependency (`https://github.com/ShinlchiKudo/loadoutlab-engine`, branch `main`); `[profile.dev.package."*"] opt-level = 3`, so the dependencies are optimized in debug builds and the 53 images load in about a second
- `.cargo/config.toml` (only local, in `.gitignore`): `[patch]` points the engine to `../loadoutlab-engine`, so engine changes show up here without pushing

### Status log

- Screen is cleared when the cards are dealt; the bet menu prints below the result
- After a split all hands are listed, the current one marked with ">"; one result line per hand;
  without chips for insurance a short message; the insurance result is shown right away
- Dec 16, 2026: `README.md` (English: features, keys, save location, code structure, art, what's next, license); the code is licensed MIT OR Apache-2.0 (`LICENSE-MIT`, `LICENSE-APACHE`, `license` in `Cargo.toml`, as in the engine); the card images in `assets/cards/` stay all rights reserved
- Dec 16, 2026: `assets/textures/` (table-wood.jpg, table-textil.jpg, CC0) added and listed in `assets/CREDITS.md`
- Dec 16, 2026: the table choice shows "Table N isn't open yet." when a closed table's key is pressed (`text::table_not_open`, in `choose_table`); the README's key table explains the table choice
- The text game is complete; tested on Linux, Windows not tested yet
- Dec 19, 2026: two programs: the console moved unchanged to `src/bin/blackjack-console/` (program `blackjack-console`), the graphic version is `src/bin/blackjack/` (program `blackjack`); the README names both start commands; `.gitignore` also holds `.cargo/config.toml` and `.directory`
- Dec 19, 2026: feature 2, part 1 is written (whole rounds in the graphic version, see above); committed and pushed (`4db1ec7`, engine `d24f6d9`)
- Dec 19, 2026: feature 2, part 2 is written (only in this repo, the engine didn't change): the start (welcome back or name entry), the table choice (T) and the statistics (I). Decided: the statistics are three plates side by side; the table choice shows the tables in rows of five; a name has up to 16 characters and Esc goes back to the save. README and changelog are up to date; committed and pushed (`93bf1dd`)
- Dec 19, 2026: feature 3, movement, is written (decisions in the engine concept); README and changelog are up to date; committed and pushed (`92cc386`, engine `1be0104`). To look at: the total of a doubled hand stands a little over the sideways card's edge
- Dec 20, 2026: feature 4, part 1, the mouse, is written (decisions in the engine concept): buttons on every screen, the new table layout, the settings screen (Esc) and the quit question (Q, then M or D); README and changelog are up to date; committed and pushed (`cdb55c2`, engine `d811128`). `key-change-table` and `key-stats` are gone from en.ftl (T is at the top right, I in the settings and as a key)
- Dec 20, 2026: versions to download: `.github/workflows/release.yml` builds the game for Windows (`windows-latest`, with the runtime built in) and Linux (`ubuntu-24.04`) and creates a GitHub release with two zip files, each a folder `BlackjackSimulator <version>` with the program, `assets` and the licenses. It only runs by hand (Actions > Release > Run workflow, version like `v0.1.0-alpha`; a suffix marks a pre-release) and creates the tag itself. It builds the engine from its `main` branch on GitHub. New folders in `assets` are included automatically. The workflow excludes the source art in `cards/parts` and `chips/parts`. Release builds have no console window on Windows (`windows_subsystem`); a panic writes `error.txt` next to the program (`note_crashes()` in `main.rs`)
- For Steam or a wider release: the licenses of the crates must be listed too (for example with `cargo about`)
- Dec 21, 2026: 4.2.1. The graphic game ignores Left and Right until chip selection is ready, so neither key answers questions or leaves a screen. Local builds use the updated engine.
- 4.2.3a: `chips.rs` loads five textures and one shared mesh (40 mm diameter, 3.4 mm high). `layout::bet_chips` places them in an arc. `show` draws them during ordinary betting after playback. The buttons still place the bets.
- The first screenshot shows all five chips. The old buttons overlap white and red.
- 4.2.3b: `Chips::load_values` builds 32 distinct dark brown Fredoka textures for the 50 bets. `value_objects` places them on transparent rectangles that follow the chips. `show` uses the current table. The first screenshot shows jagged digit edges, especially on 100. The initial text heights were 8 mm for 100 and 6.51 mm for 1000. The checkpoint is Blackjack `1a39d83` and engine `082e794`.
- 4.2.3c: the engine blends text over solid objects. The maximum diagonal for four-digit bets is 18 mm, down from 19 mm. Shorter values keep their original sizing. `cargo run -- --preview-chips` starts a separate comparison scene with no saves. Left or Right toggles tables 10 and 1. Esc exits. An offscreen review of tables 1 and 10 showed clear values at 1280 × 720 and 2560 × 1368. At 768 × 432 four-digit values look soft and dealer ranks are hard to read.
- Dec 22, 2026: 4.2.4: the game loads `textures/table-fabric.png` once for 8 × 3 tiles of Floral Jacquard. The JPG original stays in the repo. Table messages now grow upward from the lower left. The oval has an SVG source and a transparent PNG with a gold gradient and shaded stitches. `furniture` adds the oval once outside the tile loops using `Engine::load_decal`. The developer reviewed screenshots of tables 1 and 10 and was happy with the layout.
- Still to check in regular play: long messages and split hands. The preview omits the game HUD.
- Dec 22, 2026: 4.2.5 implemented. During ordinary betting, chips replace the five bet buttons. The game tests the chip sides and faces with a 1 mm margin, lifts active chips by 2 mm and uses white or gold rims. Clicking bare cloth clears the selection. The original bet is remembered only after `BetPlaced`. Changing tables, starting a game or reloading clears the selection. Both projects passed cargo check and all 77 tests.
- Dec 23, 2026: 4.2.6 selection animation implemented. `chips/motion.rs` controls the tilt, timing and interruptible movement. `chips.rs` uses two outward-facing halves and tests the moving disc in its own coordinates. No change to the rules, engine API or save files.
- The first correction leveled the numbers but the outer chips still appeared tilted. All selected chips now share the same screen-parallel orientation. The arc, position of each slot and timing are unchanged.
- Dec 24, 2026: first run of the graphic game on Windows 11 (debug build, Rust 1.101.0). It closed cleanly, and both projects passed cargo check and all 84 tests there. The developer checked the chips in regular play and was happy with them. Long messages and split hands are still to be checked. The console version compiles on Windows but hasn't been started there.
- Dec 24, 2026: 4.2.7 implemented in shared mode: the developer wrote the new lines, the assistant changed the existing ones. `chips/motion.rs` has two new states, `Placed` (flat on the oval) and `Away` (below the lower edge of the picture); the state before the last change decides the way (`fly` or `arrive`). In `Selection`, `place()` (formerly `remember`) starts the round, `preselect()` ends it, `sit_out()` keeps all five away at last chance and `finish()` ends every movement at once. `Playback::play` waits `FLIGHT` (0.35 s) before `BetPlaced`. `chip_table` in `main.rs` keeps the values on the chips during a round. `show()` draws the chips on every screen except the start screens; they react only during ordinary betting. No change to the rules, the engine or the save files. Both projects passed cargo check and all 88 tests.
- Dec 25, 2026: the developer checked 4.2.7 in regular play on Windows and was very happy with it. The save used had only table 1 open, so the slide-in after a table change is still to be seen. The changes go out as `v0.3.0-alpha`.
- Next: review the lower-left display. The comparison preview still uses the arrows to switch tables. Later proposals include the main menu, the settings, the look, Windows (see Version 1 and later in the engine concept)
