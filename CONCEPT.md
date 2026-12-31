# Blackjack – Game Concept

Florian Schörgenhuber · Dec 29, 2026

A Blackjack game for one player against the dealer, with real casino rules: 6 decks, the dealer stands on 17, Blackjack pays 3:2. It starts as a text game in the console; the finished game has graphics.

Status (Dec 29, 2026): the Blackjack rules, the console version, saving and statistics are finished. The graphic version runs on the Loadout Lab Engine (its own repo `loadoutlab-engine`, with its own concept): feature 1 (the cards on the table), feature 2 (whole rounds, start, table choice, statistics), feature 3 (movement) and feature 4, part 1 (the mouse: every key is also a button, the new table layout, the settings and the quit question) are done. Feature 4, part 2 is done, too. Its steps: The engine reports Left and Right (4.2.1). The engine builds rounded discs (4.2.2). The five chips show the current bets with smoother lettering (4.2.3c). The stitched gold oval is in place on black Jacquard cloth (4.2.4). Chip selection (4.2.5) now includes interruptible selection animations (4.2.6). The developer checked the chips in regular play on Windows and was happy with them. The chosen chip now flies to the betting spot and all five return for the next round (4.2.7). The developer checked that in regular play as well and was very happy with it. The messages at the table are shorter and stand at the left edge above the hands (4.2.8). The developer was happy with them in a short check in regular play. The dealer now pays with a chip beside the bet, and all chips leave to the player or the dealer (4.2.9). Doubles and splits have chips of their own, and the whole bet stands next to the oval (4.2.10). The developer checked wins, losses, a surrender, a Blackjack and doubles in regular play and was happy with them, and splits with up to four hands in a test version with prepared cards. “Push!” now stands in the place of the bet for 2 seconds, and the news about a new table disappears after 5 seconds; the developer checked both and was happy with them. The player can now go all-in before any round with a gold chip, and insurance has a purple chip (4.2.11). The developer checked both in a test version with prepared cards and was happy with them. The game now starts with the main menu, and the picture glides from there to the seat and back (feature 5, done). The developer checked it in a test version and was happy with it. The settings are built (feature 6): language with German texts, speed, window or fullscreen, resolution, and nine keys that can be changed. After a first look the developer asked for a menu at the table (Esc: Resume, Settings, Stats, Quit) and for the resolution in fullscreen; the developer checked both in a second test version and was happy with them (feature 6, done). All of this is published as `v0.4.0-alpha`. The changes from the developer's notes after playing it are built, too (Dec 26, 2026, see Notes from playing); the developer played them on the laptop and was happy with them, and they are published as `v0.4.1-alpha`. The look (feature 7) has begun: the half-round table and the new view from the seat are built (Dec 26, 2026). The developer looked at them in the window and is happy so far. The displays around the table are built as well (Dec 27, 2026, see Notes after the first look at the new table); the developer looked at them in the window and finds that everything works quite well for now. The casino lamp and its soft shadows are built (Dec 28, 2026), and the results and the insurance are told in new places (see Notes after the look at the shadows); the developer played it in the window and is happy with it. The edge smoothing with MSAA and its row in the settings are built as well (Dec 28, 2026). The developer played the whole new look on Windows the same day and was happy with it; it is published as `v0.5.0-alpha` (Dec 29, 2026). TAA is the newest kind of edge smoothing (Dec 29, 2026); the developer looked at it in the window on the PC and is happy with it. DLAA and DLSS for NVIDIA's RTX cards are built (Dec 29, 2026), only with the feature `dlss`; the developer looked at them in the window, everything works, and DLAA is the favorite. The start of the game is built, too (Dec 29, 2026; see Start of the game): a loading screen with a bar, the Loadout Lab intro with its sound, and a setting for the volume; the developer looked at it in the window on the PC and is happy with it. The menus have their new look, and the credits are built (Dec 29, 2026). All of this is published as `v0.6.0-alpha` (Dec 29, 2026), without DLAA and DLSS. Details are in Current state of the code.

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
- **Decided (Dec 25, 2026), built in 4.2.11:** The player can go all-in before any round, with any number of chips, also above the highest bet of the table. Below 20 chips it no longer starts by itself: the all-in is then the only bet, and one click starts it
- At 0 chips the game is over: N starts a new game with 1000 chips, any other key quits
- **Decided (Dec 25, 2026):** In the graphic version game over offers New game and Main menu; quitting is in the main menu. The console version stays as it is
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
- On the next start the game continues with exactly this state: "Welcome back Flo! You have 2340 chips." / "(Any Key) Continue (N) New game" in the console version; the graphic version shows the greeting in its main menu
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
| Main menu (graphic version) | Welcome to the Casino / Welcome back Flo! You have 2340 chips. / Continue, New game, Options, Statistics, Quit |
| New name with a save (graphic version) | What's your name? / Your saved game will be replaced. |
| Bet menu | Table 1 · You have 1000 chips. Choose your bet: |
| Bet keys | (1) 20 (2) 40 (3) 100 (4) 200 (5) 300 (A) All-in (T) Change table (I) Stats |
| Bet too expensive | You don't have enough chips for this bet! |
| All-in (key A) | Do you really want to go all-in with 1000 chips? (Y) Yes (Any Key) No / You go all-in with 1000 chips. / No all-in. Choose your bet: |
| Last chance (key A, no question) | Last chance! You go all-in with 10 chips. |
| Wrong key at the bet | !! Press 1 to 5, A, T or I !! |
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
- Keyboard: every action also has a key (1 to 5 still place a bet at once; Left and Right select a chip, Space or Enter places it); the keys can be changed in the settings of the graphic version (built Dec 25, 2026: the nine keys for Hit, Stand, Double, Surrender, Split, All-in, Tables, Statistics and Quit; a key that is already taken swaps)
- Screens (decided Dec 19, 2026): a main menu (Continue, New game, Options, Statistics, Quit) instead of the welcome back screen; at the table Esc opens a menu with Resume, Settings, Stats and Quit (since Dec 25, 2026; before, it opened the settings); Quit asks "Main menu?" or "Desktop?". Details and the planned layout are in the engine concept (Wishes for the finished look)
- Languages: English and German (all texts of the graphic version come from language files, so more can be added; the console version stays English). In German, Hit, Stand, Double, Surrender, Split and All-in keep their English names (decided Dec 25, 2026)
- Extras (decided Dec 15, 2026): statistics (done, see Statistics) and a speed setting (built Dec 25, 2026: 50 % to 300 % for the cards, the chips, the dealer's pauses and the pause after the result)
- The console (text) version stays as a quick test and debug version of the rules
- Chips are never sold for real money (that would make it real gambling)

### Visual polish for later

The current cards and chips are accepted for feature 4.2. Use the preview of tables 1 and 10 to compare future changes at 768 × 432, 1280 × 720 and 2560 × 1368.

- [ ] Make dealer ranks and suit symbols easier to read in small windows. Check overlapping hands, especially the exposed corners.
- [ ] Add contact shadows under cards and chips. Use subtle lighting to bring out the gold stitching while keeping the oval unlit during selection.
- [ ] Keep four-digit values sharp on the 40 mm chips and check the gold rim details.
- [ ] Check card and chip edges at rest and in motion. Keep the artwork crisp as lighting and shadows are added.

### Notes from playing (decided Dec 26, 2026)

The developer played `v0.4.0-alpha` and took notes. They were discussed one by one, with painted test pictures, before anything changed. All of it is built (Dec 26, 2026). After a first look on the laptop the developer found it very good and asked for three changes: the turn of the raised gold chip, the place of “Choose your bet:” and buttons without keys (see below).

- **Decided:** The button “(Any Key) Next round” goes away: the rounds are short, and a player in a hurry clicks anyway. Any click and any key goes on at once, also while “Push!” is shown.
- **Decided:** The button “Tables” stands at the bottom right, at the height of the action buttons. During a round it stays dimmed as before.
- **Replaced (Dec 26, 2026, feature 7: at the top right beside the shoe, because under it the box would cover the print):** The stats box stands under the shoe with a little space between them. Its letters are a bit smaller (24 instead of 28), so it doesn't touch the bet of the fourth hand.
- **Decided:** Amounts of money show dollars in English (`$1000`) and euros in German (`1000 €`), without converting them: the balance, the bet label, the flying numbers, the questions, the table choice and the statistics. The word “chip” stays for the thing itself. The numbers on the chips stay plain. The balance at the top left moves up a little.
- **Decided:** The gold and the purple chip lie on the player's side: at the left edge between the discard pile and the action buttons, one above the other, purple above gold. “All-in” and “Insurance” (one line, in both languages) stand on them. As a bet on the table they show only the number, as before. They stay there during the round.
- **Decided:** The gold chip behaves like the five bet chips: it lifts under the mouse, the first click raises it, and the second one asks “Do you really want to go all-in?”. So nobody bets everything by accident. The oval, Space and Enter ask as well while it is raised. A raises it and asks at once. Left and Right include it as the sixth chip, between black and white. After a no it lies down again.
- **Decided:** The raised gold chip turns more towards the player. Parallel to the screen like the five, it showed its side at the edge of the picture and seemed to look past the player. It now turns 60 % of the way to the player's eyes, and its word stays level. The purple chip turns the same way, because it stands at the same edge (added while building it, not confirmed yet).
- **Decided:** The button “All-in” at the lower left goes away.
- **Decided:** The purple chip only reacts while insurance is offered. It rises by itself then, and one click on it means yes. The buttons Yes and No stay.
- **Decided:** At the last chance the gold chip rises by itself and one click bets without a question, as before.
- **Decided:** A lost special chip goes to the dealer like every lost chip, and a new one slides in for the next round. So does one after a win. Since feature 7 it comes over the rim from the player, like the five, and no longer from the left.
- **Decided:** The messages always stand under the discard pile, because the two chips lie at their old place. (Since Dec 28, 2026 the insurance has a place of its own, see Notes after the look at the shadows.)
- **Decided:** VSync (on or off) and the frame rate (30, 60, 120, 240 or unlimited) are settings; see Platforms and Steam in the engine concept.
- **Decided (Dec 29, 2026):** At the first start the frame rate is 60. There is no other limit, not for the menus or the intro either. Whoever has chosen “unlimited” keeps it.
- **Decided:** “Choose your bet:” stands in the middle between the oval and the five chips, not at the left edge. All other messages and questions stay at the left. (After the first look.)
- **Decided:** No button of the graphic version shows its key anymore. The keys still work; the page “Keys” in the settings and the README list them. In the table choice the number of the table stands in front of its bets: “1 · $20–$300”. Messages such as “Press H, S, D, R or P” still name the keys, because they answer a wrong key. (After the first look.)
- **Note:** The console version stays as it is, with “chips” as its currency. In the main menu the two chips lie at their new place, too.

### Notes after the first look at the new table (Dec 26, 2026)

The developer looked at the table of feature 7 in the window. Happy so far with the main menu and the way to the seat, the table, the print, and the size of cards and chips; without “Double!” and “Split!” it is still clear what happens. The way of the chips over the rim gets a closer look at the next test. The wishes below were painted as test pictures, chosen by the developer and built on Dec 27, 2026. The developer looked at them in the window the same day: it works quite well for now, and the work can go on.

- **Decided:** The word “Bet” (“Einsatz”) goes away; only the amount stays.
- **Decided:** The amount stands on a small sign made of the burl wood with a golden rim. It always stands in the same place, left of the dealer's cards above the oval, where no chip of a split or doubled hand lies.
- **Replaced:** The other idea was the amount in gold on the cloth.
- **Note:** The sign stands about 2.5 cm farther back than in the test picture. There a lost chip of a doubled hand would have flown through it on its way to the dealer.
- **Decided:** The table and the money stand one below the other at the top left: “Table 1” in white, below it the amount in green letters like on a dollar bill. They move further to the left.
- **Decided:** The letters of the money are the plain ones, Noto Serif Display Black (SIL Open Font License 1.1, has $ and €).
- **Replaced:** Digits with an outline and fine lines like on a bank note.
- **Decided:** Only these two texts lose their black plate; everywhere else the plates stay. (Since Dec 28, 2026 “Push!” has none either.)
- **Decided:** The stats box moves further to the right and gets an empty line between its lines.
- **Decided:** Everything at the edges of the table screen keeps 16 units to the real edge of the window. Before, it was 40 units to the edge of a 16:9 picture in the middle of the window, so the gap was even bigger in a wider window.
- **Decided:** The button “Tables” becomes a small casino table: a picture of the game's own table with the word on the cloth, a bit smaller than in the test picture (196 units wide instead of 230). During a round it is dark.
- **Decided:** Hit, Stand, Double and Split become green buttons that look 3D, with a golden rim; Surrender is red.
- **Open:** Yes and No have the same look, Yes green and No red. This is built as proposed; the developer saw it in the window and named nothing to change, but didn't confirm it on its own. The same goes for New game and Main menu at game over (both green).
- **Note:** A raised button goes down while the mouse button is held and works when the mouse lets go. Whoever moves away from it first changes nothing. All other buttons still work at the click.

### Notes after the look at the shadows (Dec 28, 2026)

- **Decided:** “Push!” is called “Push!” in German, too, no longer “Unentschieden!”.
- **Decided:** It slides out of the oval to the left, without a black plate, in the letters of the money but orange, and fades away after 1.5 seconds. Fading takes another half second, and then the next round starts. After a split it slides out of the bet of its hand.
- **Decided:** The question for the insurance stands on the plain cloth between the two special chips and the cards, in four short lines on its black plate. The place comes from a picture by the developer.
- **Decided:** What becomes of the insurance stands in the same place: taken, lost, or not enough money. Since the same day “Insurance pays!” stands there, too.
- **Decided:** What concerns the player comes out of the oval, and what the dealer has stands on the small sign beside the dealer's cards. (Chosen from test pictures.)
- **Decided:** “BlackJack!” slides out of the oval in gold, like “Push!”, and goes to the player together with the chips. For that the chips of a Blackjack lie there for a second (`BLACKJACK_REST`), at every speed; other wins go on after 0.15 seconds. A click skips it.
- **Decided:** When the dealer has Blackjack, the sign turns over and says “Blackjack!” for 2 seconds. It is free then, because the bet is settled. When both have one, the sign says so and “Push!” comes out of the oval.
- **Replaced:** All results on the sign. After a split there are several results but only one sign, and for the player's own Blackjack it is too small.
- **Decided:** “Dealer bust!” and “Bust!” go away. A total over 21 is red instead, for the player and the dealer.
- **Decided:** “21! Stand” stays at the left edge: it tells why the player isn't asked anymore, and the sign still shows the bet then. The left edge keeps the news about the tables, the hints about keys and actions that aren't possible, and all other questions, too.

### Start of the game (Dec 29, 2026)

Decided with the developer and built by the assistant the same day (Dec 29, 2026). The developer looked at all of it in the window on the PC and is happy with it, and had no remarks about the sound. NVIDIA's license asks for its logo at the start, and the developer wanted an intro of their own with it.

- **Decided:** First a small window with a picture and a bar shows that the game is loading, as in many big games. Then the big window opens with the next part. Before, an empty white window could be seen for 1 to 4 seconds.
- **Decided:** The bar is golden and lies on the leather at the lower edge of the picture. There is no text, so it fits both languages.
- **Decided:** The order after that is NVIDIA, the Loadout Lab intro, the main menu. The intro ends with the title “BlackJack”, so it leads straight into the menu.
- **Decided:** NVIDIA's part takes about 2 seconds: the dark background fades in, then the logo with a small line that the game uses DLSS. It is only there in builds with the feature `dlss`.
- **Decided:** The intro is a video with sound (6 seconds, 2560 × 1440, 60 frames per second) that the engine plays. It begins and ends in black, and the main menu fades in from there.
- **Decided:** Every key and a mouse click jump to the next part. The main menu comes out of the black in 0.6 seconds (`MENU_FADE`).
- **Decided:** The settings get a slider for the overall volume. Music and game sounds get their own when there are any.
- **Decided:** At the first start the volume is 50 %, because the intro is loud. It goes from 0 to 100 % in steps of 5. Half the volume is a quarter of the strength, so the steps sound even.
- **Decided:** Without speakers the intro runs silently. In a window of another shape the whole video stays visible, with black at the edges.
- **Decided:** When the video is missing or broken, the game goes straight to the main menu.
- The developer made the picture for the loading screen: `assets/intro/loading.png` (1920 × 1080).
- The developer made the intro and the background with ChatGPT, also the sound and the lettering: `assets/intro/loadout-lab.webm` and `assets/intro/nvidia-background.png`. The other versions of the video (MP4 and 1920 × 1080) stay outside the repo.
- **Open:** NVIDIA's logo. It must not be redrawn, and there is no official download, so it is asked for together with the approval. Both parts are built before that: until the logo is there, NVIDIA's part shows only the dark background, without the small line.

### Look of the menus (Dec 29, 2026)

Decided with the developer from test pictures after a look at the finished start of the game. Built on Dec 29, 2026: the developer wrote the new file `hud/menu_view.rs` with a guide, the assistant did the rest.

- **Decided:** The title of the main menu stands at the top in the middle without a plate, in the golden lettering of the loading screen. The entry of the name has it, too.
- **Decided:** The title is a picture, one per language: `assets/textures/title-en.png` and `title-de.png`, made by the developer with ChatGPT. A new language needs a picture of its own. The game draws the shadow.
- **Decided:** “Welcome back” stands right above the first button, without a plate.
- **Decided:** The buttons of all menus look raised like Hit and Stand. In the main menu, the entry of the name and the menu at the table they are bigger and all have the same size.
- **Decided:** The colors mean the same everywhere. Green goes on or confirms, wood brown opens something or leads back, red leaves. In the table choice the table of the player is green.
- **Decided:** The chosen button is lighter and has a brighter golden rim.
- **Decided:** The rows of the settings and the numbers of the statistics keep their dark plates, because they are there to be read.

### Credits (Dec 29, 2026)

Decided with the developer and built by the assistant on Dec 29, 2026.

- **Decided:** The main menu gets a sixth button “Credits” in wood brown, between “Statistics” and “Quit”.
- **Decided:** They run like the ones of a film: the names move from the bottom to the top, with the darkened table behind them. At the end the game goes back to the main menu, with Esc or “Back” also earlier.
- **Decided:** They name Loadout Lab as the maker of the game and ShinlchiKudo for the idea, the program and the design.
- **Decided:** They name the AI tools for pictures and sound, as the README does: ChatGPT, Nano Banana 3 and Imagegen.
- **Decided:** The license texts of the libraries come in a folder `licenses` next to the game. `.github/scripts/licenses.py` writes it while the release is built, because the list differs between Windows (147 libraries) and Linux (179). `THIRD-PARTY.txt` names every library with its license and the address of its source code, and holds all texts; where a license offers a choice with MIT, only that text is in. Six libraries bring no text of their own (`dasp_sample`, `fluent-langneg`, `intl_pluralrules`, `kira`, `profiling`, `spirv`); all of them allow the Apache License, so they get that one. A library without any usable text stops the release. `rust-standard-library.html` is the notice the Rust project writes itself.
- **Decided:** Builds with the feature `dlss` name NVIDIA with the notice from its guide (section 9.5.1).
- **Open:** NVIDIA's logo in the credits, once it is there. The first download with DLSS also needs NVIDIA's license and the texts for the software inside `nvngx_dlss.dll` (section 9.6 of the guide) in the folder `licenses`; the script doesn't know them yet.
- **Open:** Names of people to thank, like testers. The developer can add them at any time.

### Bet chip design (feature 4, part 2)

- **Decided:** For a double, a matching chip joins the first one (since Dec 25, 2026: one behind the other, see below). On a split, move the original chip with its hand and fly a matching chip to the new hand. Keep each bet aligned with its hand on further splits.
- **Decided:** Keep the original betting oval on the felt when splitting. Place chips on the dealer side of their hands without adding spots.
- **Decided:** Insurance uses a purple chip showing the insurance cost. Last Chance uses a gold chip showing the remaining balance. Florian created both designs with Nano Banana 3.
- **Replaced:** Silver was too hard to distinguish from the white betting chip.
- **Replaced:** Insurance was to get its own printed spot if space allows. With four hands it would lie exactly under the chip of the third hand.
- **Decided:** Chip sounds come with the rest of the audio after version 1.
- The new originals in `assets/chips/parts/originals/` are `Chip_All_In.webp` (gold and black) and `Chip_Insurence.webp` (purple and gold). The game uses transparent 872 × 872 PNGs made from them: `gold.png` and `purple.png` in `assets/chips/` (4.2.11).
- **Decided:** Settle each hand separately. Chips slide to the player on a win or push and to the dealer on a loss or surrender. Keep the animated result numbers. On surrender, show the refund (half the bet rounded down).
- **Decided (Dec 25, 2026):** Payouts, doubles, splits and the special chips come in three steps, and the game stays playable after each: 4.2.9 payouts (win, loss, push, surrender, Blackjack), 4.2.10 doubles and splits, 4.2.11 insurance and last chance. The bet label at the oval belongs to 4.2.10, the all-in for everyone to 4.2.11 (both added the same day).
- **Decided (Dec 25, 2026):** On a win the dealer adds a chip next to the bet, then both slide to the player and out at the lower edge, since feature 7 over the padded rim. The number still flies to the total.
- **Decided (Dec 25, 2026):** The dealer always pays with one chip in the color of the bet that shows the exact amount, for example “150” for a Blackjack or “50” back on a surrender.
- **Decided (Dec 25, 2026):** A lost chip flies in an arc over the dealer's cards and out at the upper edge.
- **Decided (Dec 25, 2026):** The two chips of a doubled bet lie one behind the other, in the oval and in front of split hands alike.
- **Decided (Dec 25, 2026):** Several hands are settled shortly after each other from left to right, each about 0.3 s after the one before.
- **Replaced (Dec 26, 2026: the amount stands on a small sign, see Notes after the first look at the new table):** The “Bet 100” label moves from the cards to the oval: directly to its left, in the middle of its length. After a split it moves up beside the upper half of the oval, because the chip of the second hand can lie at the first place. It shows the whole stake of the round, so a double or a split turns “Bet 100” into “Bet 200”.
- **Replaced (Dec 28, 2026):** With one hand “Push!” took the place of the bet, later the place of the sign, and after a split it stood at its hand. Now it slides out of the oval (see Notes after the look at the shadows).
- **Decided (Dec 25, 2026):** “Push!” stays 2 seconds (before: about 0.9); since Dec 28, 2026 the last half second is the fading. A key or a click still goes on at once.
- **Replaced:** “Push!” stays at its hand with one hand, too.
- **Decided (built Dec 27, 2026):** The bet looks like a part of the table instead of a text on the screen: the small sign. Before, this was a wish.
- **Replaced:** The “Bet 100” label was to go away once the chips show every bet.
- **Decided (Dec 25, 2026):** As a bet the purple chip lies on the cloth to the right of the oval, without a printed spot, and the gold one on the oval.
- **Replaced (Dec 26, 2026):** Both chips lay ready on the dealer's side, left of the dealer's cards, with an empty center. The number appeared when insurance was offered or the player went all-in (see Notes from playing).
- **Decided (Dec 25, 2026):** While the insurance question is open, a click on the purple chip means yes. The buttons and keys stay.
- **Decided (Dec 25, 2026):** The game asks before an all-in whether the player really wants that, with yes and no. Below 20 chips there is no question, because there is no other bet.
- **Replaced (Dec 26, 2026):** One click on the gold chip asked at once, and there was a button “All-in” at the lower left.
- **Replaced:** The gold chip needed no click, because the last chance started by itself.
- **Decided (Dec 25, 2026):** Details of the all-in for 4.2.11: the key is A; the question is “Do you really want to go all-in with 1000 chips?”, always with the real amount; the player stays at the table after a win; the console version gets the all-in as well, because both share the rules.
- **Decided (Dec 25, 2026):** From 10 000 chips on, the gold chip shows only the full thousands: “10k”, “11k”, “12k”. So 12 700 chips are “12k”. Only the gold chip does this; the question and the label “Bet” show the exact number.
- **Decided (Dec 25, 2026):** Insurance in 4.2.11: when the dealer has Blackjack, the hidden card is turned over first, then the insurance is paid. A number flies from the purple chip as it does from the bet (green for a win, red for a loss), so the texts get shorter: “Insurance pays!” and “No Blackjack.” The console version keeps its texts.
- **Decided (Dec 25, 2026):** Small details of 4.2.11: while the all-in question is open, the five chips don't react; an all-in with 20 chips or more needs no extra message; below 20 chips at a higher table the player still moves to table 1; the “Bet” label doesn't count the insurance, because the purple chip shows it.
- **Decided (Dec 25, 2026):** Details that came up while building 4.2.11: while the all-in question is open, a click on the gold chip doesn't count as yes, so a quick double click can't bet everything; below 20 chips the gold chip is raised, next to the new text “Last chance! Only an all-in is left.”, because the old text announced an all-in that started by itself.
- **Decided (Dec 25, 2026):** The dealer's gold chip with the winnings shows thousands as well (“12k”).
- **Decided (Dec 25, 2026):** The Yes and No buttons of the graphic version no longer show their keys, only “Yes” and “No”: for the all-in, the insurance and the move to a smaller table. Y still says yes and any other key no. The console version keeps the keys in its questions, because it has no buttons.
- **Note:** After an all-in no chips are left for a double, a split or insurance. A lost all-in ends the game.
- **Decided (Dec 25, 2026):** On a win with a special chip the dealer adds a chip of the same color with the winnings, both slide to the player, and a new one lies ready for the next round.
- **Replaced (Dec 26, 2026):** A lost special chip slid back to its place at the dealer.
- **Decided (Dec 25, 2026):** Details for 4.2.9: a win on a doubled hand is one chip with the whole amount (“200”); on a push the chip slides back to the player while “Push!” is shown, which also gives more time to read it; after a round all five chips slide in together, so no chip flies back to its slot anymore; any key or click still finishes everything at once.
- **Decided (Dec 25, 2026):** Details for 4.2.10: the second chip of a double or split comes from the player's side and lands before the card is dealt. The message “Split Aces get one card each and stand.” goes away.
- **Decided (Dec 25, 2026):** The bet label appears as soon as the chip has landed on the oval, not only with the cards: at its new place it covers no chip that slides away. Seen in regular play.
- **Note:** Measured with the font: the messages have to move up only with three or four hands. With two hands they end before the left chip.
- **Replaced:** Until 4.2.11 the last chance showed no chips.
- **Replaced:** The pale white hover outline and gold selection outline from 4.2.5.
- **Decided:** Hover lifts a chip by 2 mm. On an explicit click or arrow selection, the chip rises above its own slot, spins once around its upright axis and stays up with its face parallel to the screen. Both sides show the same readable value. Start with the center 35 mm above the cloth and 10 mm toward the dealer. Allow 0.20 s to rise, 0.45 s to spin and 0.05 s to settle.
- **Decided:** Selection remains responsive throughout. Both the moving chip and its original slot accept clicks. On a switch or cancellation the old chip returns from its current pose in 0.20 s. Automatic preselection slides in already upright (since 4.2.7; before that it appeared in place at once).
- **Decided:** Click a chip to select it. Click it again or click the betting spot to place the bet, with no time limit. The spot stays unlit even when a chip is selected. Allow 1 mm beyond the chip radius. Clicking another chip switches selection. Clicking bare cloth clears it.
- **Decided:** Use a 60 × 110 mm oval betting spot between the player's cards and the dealer, toward the middle of the table. Use glossy gold print on the black patterned cloth (`assets/textures/table-fabric.jpg`). Put the four suit symbols between a thicker outer oval and a thinner inner oval. Give the dark gold stitching a raised appearance with highlights and shadows. All face the player (spades at the top, hearts on the right, diamonds at the bottom, clubs on the left).
- **Decided:** Keep the cards in place if possible. Move the player's cards toward the player only if more room is needed on the dealer side.
- **Decided:** Center the oval at x = 0, z = −0.037 m. The messages stood at the lower left above the action rows until 4.2.8 moved them (below). Keep hand totals and payouts with the hands.
- **Decided (Dec 25, 2026):** Step 4.2.8 tidies up the messages. Messages and questions move to the left edge above the hands, where no card ever lies. The buttons stay at the lower left. By calculation, the old place covers the cards of the left hand with 3 or 4 hands.
- **Decided (Dec 25, 2026):** “Choose your bet:” appears only while no chip is selected.
- **Decided (Dec 25, 2026):** “You bet …” and “Now playing hand …” go away.
- **Decided (Dec 26, 2026):** “Double!” and “Split!” go away as well: the cards and the second chip show it. Before, they stayed without numbers.
- **Decided (Dec 25, 2026):** The flying number alone shows a win or a loss, also after a split. A push has no number, so “Push!” stands there instead (its place: see Notes after the look at the shadows). Blackjack keeps a text, since Dec 28, 2026 out of the oval or on the sign.
- **Decided (Dec 25, 2026):** The news about the tables (a new table, a move to another table) disappears after about 5 seconds, or earlier with the next bet. The next round starts as usual.
- **Replaced:** The message about a new table stays until the next bet, however long that takes.
- **Decided (Dec 25, 2026):** The Blackjack texts lose their numbers (“BlackJack!”, “Dealer has Blackjack!”). Insurance, last chance and refused actions keep their texts (the result of the insurance gets shorter in 4.2.11, see above). Long questions and the summary at game over are split into short lines, so they end before the oval.
- **Decided:** All chips keep their colors and can be selected. Check affordability only when placing a bet. The existing rules handle insufficient chips and offers to move down.
- **Decided:** At the same table, preselect the last bet or the highest affordable smaller bet. Start without a selection after changing tables, starting a new game or loading a save. The selection is never saved.
- **Decided:** Left and Right cycle through the chips, wrapping at both ends (since Dec 26, 2026 with the gold one between black and white). With no selection, Right selects white and Left the gold one. Space and Enter place the selected bet and do nothing without a selection. Keys 1 to 5 still place bets immediately.
- **Decided:** Start with five 40 mm chips in a shallow arc. Keep this size after the first review of tables 1 and 10. All five slide up together, ease just past their places and settle back gently.
- **Decided:** Once a bet is accepted, the chosen chip flies to the betting spot in a short arc with a slight turn while the other four slide out of view together, since feature 7 over the padded rim to the player.
- **Decided (Dec 24, 2026):** 4.2.7 covers the flight, the other four chips sliding away and the return of all five for the next round. Payouts, doubles, splits and the special chips follow as their own steps.
- **Decided (Dec 24, 2026):** The chip takes off at once from the pose it has at that moment, also in the middle of its spin or flat on the cloth with keys 1 to 5. On the way it tips flat and swings about 30 degrees to the side and back. It lands flat with a readable value. The first card leaves the shoe after the landing.
- **Decided (Dec 24, 2026):** When the chips return, the preselected one slides in already upright. After a table change all five chips slide in again with the new values.
- **Decided (Dec 24, 2026):** The chips stay visible but don't react while a menu or the question about a smaller table is open. The selection is kept. They used to vanish at once.
- **Decided (Dec 24, 2026):** The “Bet 100” label appears only once the player's cards lie on the table, so it doesn't cover the chips sliding away. See 4.2.10 above: since the label moved to the oval, it appears with the chip.
- **Decided (Dec 24, 2026):** A refused bet starts no flight. Any key or click finishes the flight together with the cards. The chips at the top left drop when the chip lands. On the first look at the table the chips slide in.
- **Decided (Dec 24, 2026):** At last chance the five chips stay away.
- **Replaced:** Until payouts were built (4.2.9), the placed chip flew back to its slot, and at game over it stayed until the new game.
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

- **Decided:** Version Blackjack independently of the engine. Use version tags such as `v0.2.0-alpha` for game releases. Increment the minor number for new features and the patch number for fixes during alpha development. Polishing what is already there, also with small new settings, counts as a patch (decided Dec 26, 2026 for `v0.4.1-alpha`). The new look is a big change, so it gets a new minor number: `v0.5.0-alpha` (Dec 28, 2026).
- **Decided:** Keep all earlier releases, tags and ZIP files available, including alpha builds after the first stable release. Link the full release archive from the README and every new release.
- For each release, update the package version in Cargo.toml and Cargo.lock, then add a matching `### v0.2.0-alpha` heading under `## Changelog` in README.md with the new version's changes. Push the engine first if needed, then the game. Run Actions → Release on the game commit with the matching tag. The workflow checks the version, reads the notes, rejects existing tags and publishes both ZIPs together.

### Windows installer and signing

Discussed on Dec 27, 2026. Nothing of it is built yet.

- **Decided (Dec 27, 2026):** Windows players get an installer instead of a ZIP file to unpack: accept the license, choose the folder, install, with a shortcut on the desktop.
- **Decided (Dec 27, 2026):** The game is signed, and it can be offered for download anywhere. It doesn't go through the Microsoft Store.
- **Open:** the tools. Proposal: Inno Setup for the installer (free for non-commercial use) and the Open Source Code Signing certificate from Certum (€49, valid for at most 459 days). It is issued to a person, so the real name is visible in the signature, and it is only for software that isn't sold.
- **Open:** Certum has to be asked before buying whether the protected logo and later NVIDIA's DLSS library fit the open source certificate. If not, the standard certificate is the other choice (€169 to €209).
- **Open:** whether the Windows ZIP stays next to the installer. Linux keeps its ZIP for now, and all earlier releases stay available (see GitHub downloads).
- **Open:** where the game is installed. `note_crashes()` writes `error.txt` next to the program, and a normal user can't write in `C:\Program Files`. Proposal: install for the current user only, or write the note next to the save file.
- **Note:** a signature shows the publisher's name but doesn't remove the SmartScreen message at once. That takes downloads and time, and always signing with the same identity helps.
- **Note:** always sign with a timestamp, so the signature stays valid after the certificate has expired. The program, the installer and the uninstaller all need a signature.
- **Note:** SignPath Foundation (free signing for open source) doesn't fit, because every part has to be open source: the logo and DLSS are not. Azure Artifact Signing takes individuals only from the USA and Canada.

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
| Betting | Bet (1 to 5), AllIn (with any number of chips), ChangeTable |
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
- Windows installer and signing: the tools, the folder and the questions to Certum (see Windows installer and signing)
- The start of the game: NVIDIA's logo and approval, and how loud the game is at first (see Start of the game)

## Current state of the code

- Rust, edition 2024; one package `blackjack` with a library (rules) and two programs (graphic version and console version)
- Crates: `rand` 0.10 (shuffling, seedable `StdRng`), `crossterm` 0.29 (single key presses),
  `serde` + `serde_json` (save file as JSON), `dirs` 7 (Documents folder on Windows and Linux)

Library (`src/lib.rs`, no screen or keyboard code):
- `card.rs`: `Suit`, `Rank` (with `ALL` and `value()`, Ace = 11), `Card` with `Display` ("Ace of Spades")
- `shoe.rs`: `Shoe` with 6 decks, own random generator (`new()`, `seeded(seed)` to replay a game),
  cut card 52 to 104 before the end (`cut()`), discard pile, `needs_reshuffle()`, `discard()`, `reshuffle()`;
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
  RoundOver, GameOver), `Action` (Bet, AllIn, ChangeTable, MoveDown, Insurance, Hit, Stand,
  Double, Surrender, Split, NextRound, NewGame), `Event` (what happened, with copies of the hands),
  `ActionError`; queries `can_double()`, `can_split()`, `can_surrender()`, `is_last_chance()`,
  `dealer_hole_hidden()`, `save_data()`, `game_stats()`, `all_time_stats()`; cards stay on the
  table until `NextRound`; `new(name, all_time)` and `from_save(data, all_time)`
- Tests: 66 unit tests, among them whole rounds with fixed cards (`Shoe::stacked`): soft 17, split Aces,
  resplit to 4 hands, double after split, insurance, all-in, Last chance, tables, move down, game over,
  statistics

Console version (`src/bin/blackjack-console/`: `main.rs` and `console/`):
- `console/mod.rs`: the loop (phase → key → action → print events), dealer pause 0.7 s,
  3 s pause after the result, saves `save.json` and `stats.json` after every successful action
  (before printing); key I shows the statistics, game over shows a summary
- `console/input.rs`: `read_key()` (raw mode only while waiting, upper case, Ctrl+C quits),
  `read_line()`, `clear_screen()`, `pause()`
- `console/text.rs`: all English texts of the console version in one place

Graphic version (`src/bin/blackjack/`, on the Loadout Lab Engine; features 1 to 6 of the engine's version 1):
- `main.rs`: `Screen` says what the player looks at and what the keys do: `Intro` (every key and every click leads on; the table waits until it is over), `MainMenu` (Up and Down choose, Enter presses the chosen button, Esc and all other keys do nothing), `NameEntry { name }` (letters type, at most `NAME_LENGTH` 16, no control characters; Backspace deletes; Enter confirms the trimmed name, an empty one does nothing; Esc goes back to the `MainMenu`), `Table` (the rules' `phase()` decides), `TableChoice` (`table::from_key`, then `ChangeTable`; any other key keeps the table; always back to the table), `Statistics` (any key goes back). `BlackjackGame` (rules, screen, `has_save`, texts, cards, furniture, playback, `result_time`, `save_error`) implements the engine's `Game`; `start` loads the font, the texts and the card images, builds the table top, the shoe and the discard pile, loads the save (`game_from()`: with a save `Blackjack::from_save`, without one an empty `Blackjack::new("", …)` that is neither shown nor saved) and starts the `Intro`, which leads to the `MainMenu`; `new_game(name)` builds the real game with the all-time statistics, saves (only now the old save is replaced) and says "Welcome Flo!"; `key_pressed` goes by the screen; at the table, while events are playing any key only shows the rest of them, otherwise `phase()` decides what the key means (T and I in the bet menu open the table choice and the statistics); `letter(key)` makes a key an upper-case letter (other keys are ' '); `update`: plays the next events; only on the `Table` screen it starts the next round after `RESULT_TIME` (0.5 s) (so nothing happens behind a menu), after a push or a Blackjack of the dealer only once `words_are_read()`; then `show()`; `act()` applies an action, saves first and then hands the events to the playback, every action except `NextRound` first clears the news about the tables (`notices`); a refused action shows a message (a closed table: "Table 7 isn't open yet."); `save()` writes `save.json` and `stats.json` like the console version and deletes the save at game over; `show()` builds `engine.objects` (the furniture and `playback.table_cards.objects()`) and `engine.labels` (through `hud::View`) again for every frame. Feature 4, part 1 (the mouse): `show()` also keeps `hud.buttons` in `buttons` and gives the button under `engine.mouse()` the `HOVER_PLATE`, only when it is possible and nothing is playing; `clicked()`: while the table plays events (`is_playing()`) any click finishes them, otherwise a click on a button (`button_at()`, through `engine.label_at`) calls `key_pressed` with its key. During ordinary betting, uncovered table targets go to `chips::target_at` and `Selection`. New screens: `TableMenu` and `Settings` (see feature 6), `Statistics { from }` (any key back to its `Origin`: the table, the menu at the table or the main menu), `QuitQuestion { from }` (M → `leave_for_main_menu()`, D saves and closes, any other key back to its `Origin`). At the table Esc opens the `TableMenu` and Q the `QuitQuestion` before the phase decides (Q not at game over, where only N and M do something: a new game or the main menu). `leave_for_main_menu()` saves and starts again from `save_data()` like a new start; with 0 chips there is no save to continue; a bet in the middle of a round is lost. 4.2.11 and Notes from playing: `asks_all_in` is true while the all-in question is open (`ask_all_in()` opens it with the gold chip raised, Y says yes, any other key no; below 20 chips A bets at once); `target_at()` finds the gold chip as the sixth one to choose, and `bet_chip()` bets the chosen chip or asks; `offered_chip_at()` turns a click on the gold chip into A at the last chance and one on the purple chip into Y while insurance is offered; `lay_special_chips()` tells both chips in every frame how to lie ready (flat, under the mouse, or raised). While the result of a round lies on the table (`waits_after_round()`), any key and any click starts the next round. Feature 5: `is_outside()` is true for the main menu and the screens it leads to; `menu_choice` is the chosen button, shared by the mouse and the keys (a mouse that rests chooses nothing, `last_mouse`); `choose()` presses a button of the menu; `sit_down()` starts the way to the table; `camera` gives the view of every frame, and while it moves there are no labels and any key or click ends the way (`skip()`); `light_up_button()` lights up the button under the mouse, in the main menu the chosen one. Feature 6: `settings` is the `SettingsMenu` with the settings that count (`current`) and the changed ones (`draft`); `key(command)` and `command(key)` translate between the player's keys and what they do; `table_menu()` takes the keys in the menu at the table and `choose_at_table()` presses one of its buttons (`table_menu_choice` is the chosen one); `open_settings()` from there or from the main menu; `in_settings()` and `choose_keys()` take the keys on the two pages, `press_row()` a pressed row; `apply_settings()` loads the texts again, changes the window and writes the file, each only when needed (messages still on the table disappear then, because they have the old language or an old key); `drag_slider()` lets the slider of the speed or the volume follow the mouse while its button is held; `update` hands the speed to `playback` and `chips.selection` and counts `RESULT_TIME` with it, and the settings hand the volume, VSync, the frame rate and the edge smoothing to the engine (`start`, `apply_settings()`); `button_at()` also finds buttons that are plates, and `choose_by_mouse()` lets the mouse choose the same rows as the arrow keys. Feature 7: `sign` is the sign with the bet, `look` holds the second font and the picture for the HUD; `held` is the raised button the mouse holds down: `clicked()` only notes it, `let_go()` presses its key once the mouse button is up and the mouse is still over it, and any key forgets it
- `menu.rs` (feature 5): `MenuItem`, the six buttons of the main menu: their texts, which of them work (`is_possible()`: Continue only with a save), the first one chosen, and `next()` for Up and Down, which skips dimmed buttons and goes around at the ends; `TableItem` (feature 6), the four buttons of the menu at the table, with `next()` as well
- `settings.rs` (feature 6): `Settings` (language, speed and volume in percent, fullscreen, the size of the window, the resolution in fullscreen, the edge smoothing, the quality of DLSS, VSync, the frame rate, keys) and `Language` (`en`, `de`); `load()` and `store()` with the engine's `SettingsFile` in `settings.toml` next to the save; every value that is missing or makes no sense is the default for itself; `window()`, `pace()` (1.0 is normal), `loudness()` (the volume from 0 to 1, `volume` in the group `sound`), `Scale` with the values of a slider (`SPEEDS` in steps of 10 %, `VOLUMES` in steps of 5 %): `next()`, `at()` (the value for a place on the slider) and `part()` (the place for a value); and the steps `with_next_resolution()` and `next_frame_rate()` (through `FRAME_RATES`, then without a limit, which is "unlimited" in the file; the default is 60), and `next_smoothing()` (through the kinds this graphics card can do; `SMOOTHINGS` holds their names in the file, `smoothing` in the group `window`; the default is MSAA 4×), and `next_dlss_quality()` (`DLSS_QUALITIES` holds the names in the file, `dlss_quality` in the group `window`; the default is “Quality”); `resolution()` is the one that counts now, `resolutions()` lists the possible ones from the seven in `RESOLUTIONS` (a window has to be smaller than the screen, fullscreen goes up to the screen's own one); in the file "screen" stands for the resolution of the screen
- `intro.rs` (feature 7): `Intro`, what comes before the main menu: `Nvidia` (only with the feature `dlss`; the background fades in and out in `NVIDIA_TIME`), `Video` (the engine plays `intro/loadout-lab.webm`) and `Over`; `skip()` leads on to the next part, and `fade_in()` lets the main menu come out of the black
- `loading.rs` (feature 7): the loading screen: its picture, how the bar looks and where it lies (`BAR`), and how many textures the game makes at the start (`TEXTURES`). A new image or text on a chip changes that number; the picture tool prints the right one
- `keys.rs` (feature 6): `Command`, the nine actions with a key of their own, and `Keys`, their letters; `set()` swaps when the letter is taken, and refuses digits, signs, Y and N (`ANSWERS`); `upper_case()` also works for ä, ö and ü
- `settings_menu.rs` (feature 6): `SettingsMenu`, what the player does on the two pages, without any drawing: `Row` and `KeyRow`, the chosen row, `step()`, `can_step()`, `is_shown()` (the quality of DLSS is only there while DLSS is chosen), `is_possible()` (Apply is dimmed without a change), `apply()`, `slider()` and `slide()` for the rows with a slider (`drags` is the one the player holds), the kinds of edge smoothing the graphics card can do (`smoothings`, handed over by `open()`), and a row that waits for its letter
- `texts.rs` (feature 6): `Texts` wraps the engine's texts: it loads the file of a language and gives every text the player's keys as values (`{ $key-hit }`); a test compares the names and values of both languages
- `camera.rs` (feature 5): `Camera` glides between the view of the main menu and the seat in `GLIDE` 1.0 s with `ease_in_out`; `sit_down()`, `stand_up()`, `finish()`; `view()` gives the eye and the point it looks at, at the end exactly the values of `layout.rs`
- `playback.rs`: the rules are always at the end of a step, the player sees it event by event. `Shown` is the table as the player sees it (table, chips, dealer, `hole_hidden`, hands with bet and `word` (a `Word`, `Push` or `Blackjack`, and how long it has been there), the active hand, `dealer_blackjack` (how long the sign has said it), `messages`, `insurance` (what became of it), and `notices`: the news about tables, which stays when the next round starts, but only for `NEWS_TIME` 5 s); `Playback`: `play(events)`, `update(seconds, …)`, `finish(…)` (shows the rest at once), `say(message)`, `is_running()`; `pause_after(event)` says what gets the pause of 0.7 s (`PAUSE`); every event comes in two steps: `move_cards(event)` starts its cards in `table_cards` (Dealt: player, dealer, player, the hole card face down; Hit; Doubled sideways; Split: `split()`, then a card for each of the two hands; a double and a split also take the new bet from the chips here, because its chip comes before the card; DealerReveals and BlackjackSettled flip the hole card; DealerDraws), and once they lie still `show(event)` changes `Shown`, so totals and messages appear when the card has landed; pauses: `CARD_PAUSE` 0.2 s after Dealt, DealerReveals and DealerDraws, `PAUSE` 0.7 s after the messages to read; `speed` (from the settings, 1.0 is normal) multiplies all seconds. Result numbers: `Glide` (text, win, from, payout, progress; `from` is a `Source`: a hand or the insurance) from HandSettled, BlackjackSettled and the insurance, "+win" or "−loss" (`gain`, `loss` in en.ftl), none for a push, which gives its hand the `Word` instead ("Push!" fades from `PUSH_FADES` 1.5 s to `WORD_TIME` 2 s, and `words_are_read()` is false until then, also for the dealer's Blackjack; "BlackJack!" goes with the chips, which lie there for `BLACKJACK_REST` 1 s, and `leaving_bet()` says where they are; the times to read don't depend on `speed`), `GLIDE` 0.8 s, after a split `NEXT_HAND` 0.3 s apart (below 0 the progress means waiting). The bets on the table: `stakes` (`chips/stakes.rs`), from the landing on the oval until their hand is settled; `play()` waits `FLIGHT` for the chip of a bet and `ADD` for the chip of a double; `shown.stake()` is the whole bet of the round, `bet_on_the_table()` the same while at least one of its chips still lies there (for the sign). Chips of the settled hands: `settled`, filled by `glide()`, which takes the bets of the hand out of `stakes`; they move and finish with the cards and are cleared when the cards are collected; `shown_chips()` is `shown.chips` minus the payouts still on their way, so the total jumps when a number arrives. `gold` and `purple` are the two special chips (`chips/special.rs`): in an all-in the gold one takes the place of `stakes`; a won insurance is paid with BlackjackSettled, after the hole card is turned over. `is_running()` is true while events wait, cards or chips move or numbers fly; `finish()` ends all of it at once. When nothing is running anymore, `catch_up()` takes over exactly what the rules say; when the rules hold no cards anymore (after NextRound or NewGame) but cards lie on the table, it calls `collect()`, or `back_into_the_shoe()` at a new game; `Reshuffled` first collects the cards of the round and clears their totals, then it starts the shuffling together with its message; after the last `TableUnlocked` in a row "Press T to change tables." follows. Feature 5: `for_menu()` is the table with the decoration, which the first `update()` at the table collects like the cards of a round; `leave()` clears the table for the main menu: the dealer takes the bets of an unfinished round (`settling::take_away()`), collects the cards and deals the decoration; `move_in_menu()` and `finish_in_menu()` only move things there, nothing is decided or said
- `hud.rs` (feature 4, part 1: `hud()` returns `Hud { plates, pictures, labels, buttons }`; a `Button` is its `Place` (a label, a plate, or the area of a raised button), its `Click` (a `Key`, a `MenuItem` of the main menu, a `TableItem` of the menu at the table, or something in the settings) and `possible`; `RaisedButton` (text, click, possible, kind) and `button()` build the raised ones and `Hud::add_raised()` draws them, no button shows its key; "Back" and "No" press the space bar; `key_rows()` centers the rows of the menus, `raised_rows()` puts the buttons of the table at the bottom left, both with `raised_row()`; `Edges` tells where things at the edges start, `MARGIN` 16 units inside the real window; the table's buttons: Yes/No, the actions in two rows (Hit, Stand, Double / Surrender, Split), New game/Main menu, and none while betting or after a round; `tables_button()`: "Tables" (without its key, a button only in the bet menu) at the bottom right, a picture of the table (`TABLES_PICTURE`) with the word on it; `stats_box()`: the stats box in the top right corner, with an empty line between its lines (`BOX_SIZE` 24: rounds and win rate, biggest win, win streak with the best one; it reads `playback.shown.stats`, a copy of the game statistics that `catch_up()` takes over only when everything is shown, so the box doesn't count a round before its result is on the table); dimmed “Tables” is no button, since T means something else then; `HOVER_PLATE` (0.3, 0.3, 0.3, 0.85); `money()`: the table and below it `playback.shown_chips()` in the second font, without a plate and with a shadow (`add_with_shadow()`); `glide_label()`: a win flies with `ease_in_out` from its hand (`result_position()`) to the middle of the money in `GREEN`, a loss sinks `SINK` 120 units in `RED` and fades, letters and plate): which labels are on each screen and where, in the engine's 1920 × 1080 units; `View` bundles what it reads (screen, `outside`, `has_save`, rules, playback, texts, settings, `chip_selected`, `asks_all_in`, `held`, `look`). Table: table and money, totals, "Push!" and "BlackJack!" (`words()`: in the font of the money, `ORANGE` and `GOLD`, without a plate; in `WORD_SLIDE` 0.45 s they slide from the bet of their hand to the left), the insurance (`insurance()`: question and answers at `layout::INSURANCE_TEXT`, letters `INSURANCE_SIZE` 30, so every line in the language files must be short), messages, news about tables and all other questions at the left edge, growing upward from `MESSAGES_BOTTOM` 440 (above the words from the oval), right under the discard pile, the action buttons (dimmed when unavailable). `bet_prompt()` puts "Choose your bet:" at `BET_PROMPT` (960, 640), between the oval and the five chips, only while no chip is selected. Press T to choose a table or I to see statistics. Statistics are also in the menu at the table; questions and keys wait until the playback is done. Table choice: "Choose a table:", the opened tables as buttons "1 · $20–$300", `TABLES_PER_ROW` 5 per row, the current one green, "Back" alone in the bottom row. Statistics: three labels side by side (names, this game, all time; without "this game" when they are opened from the main menu without a save; `STATS_ROWS` and `stats_values` give the 13 rows of the console), each on its own plate. `key_rows` stacks rows of keys upwards from the bottom (`ROW_STEP` 70), `side_by_side` centers labels in a row; colors and sizes are constants at the top. Measured with the font: the statistics span 1054 × 632 units
- `hud/menu_view.rs` (feature 7, by the developer): how the main menu, the entry of the name and the menu at the table look; the typed name ends with a cursor `|` that doesn't blink (labels center every line, so a blinking cursor would shift the name); `title()` draws the golden title and the same picture in black as its shadow, `column()` puts raised buttons of one size (`BUTTON` 430 × 86, `STEP` 100) one below the other, `line()` is a text without a plate at the edge of the buttons
- `credits.rs` (feature 7): `Credits` with the time they have been running; `LINES` is what they say (`Style` and `Words` of every `Line`, names stand there, everything else in the language files), `NVIDIA` is only there with the feature `dlss`; `update()` ends them, `lines()` tells how far every line is from the middle, `darkness()` how dark the table behind them is
- `hud/credits_view.rs` (feature 7): how they look: the dark plate over the whole window, the letters of every `Style`, and the lines that fade at the edges of the window
- `hud/raised.rs` (feature 7): the buttons that look 3D: `draw()` stacks plates for shadow, dark edge, golden rim and face (`Plate::shades`), `Kind` is green, red or wood, `State` is ready, lit (with a brighter rim), down or off; a higher button is the same, only bigger; `linear()` turns the colors of a paint program into the ones of the engine
- `hud/settings_view.rs` (feature 6): how the two pages of the settings look: a plate per row (960 units wide, at the left edge of the main menu or in the middle at the table), the name, the value between two arrows, the sliders from three plates each and an invisible one that is easy to hit (`slider_at()` tells the place under the mouse); ten rows fit, the buttons of the list stand a row lower than on the page with the keys; the chosen row is lit in `CHOSEN_ROW`
- `table_cards.rs`: every card on the table as a thing of its own: `TableCard` (card, `Place`: `Dealer(index)`, `Player { hand, index }`, `Discard` or `Shoe`, `sideways`, a `Mover` from the engine); `TableCards` (the cards, the number of hands, the waiting steps, `stock`: what the shoe and the holder show, a card counts where it has arrived): `deal(card, place, face_up, sideways)` (starts in the shoe face down at `dealing_shoe::first_card()`, slides `SLIDE` 0.45 s through the gap along `dealing_shoe::way_out()`, then flips `FLIP` 0.15 s with `FLIP_LIFT`, half the card's width, so it never cuts into the table; sideways is a quarter turn around y), `flip(place)`, `split(hand, hands)` (renumbers the places, all player cards slide `REARRANGE` 0.3 s to their new places), `collect()` (all cards slide `COLLECT` 0.45 s into the holder from its open front, in an arc of `COLLECT_LIFT` and turning face down on the way, then disappear), `back_into_the_shoe(shoe)` (the same to the gap of the shoe and through it in `SLIDE_IN` 0.25 s; for a new game and the decoration of the main menu; the used cards glide from the holder into the shoe at the same time), `shuffle(shoe)` (starts the shuffling; `shuffling` holds it until all cards are in the shoe, and new cards wait for it), `count(shoe)` (takes over the numbers of the rules, without the cards still on their way), `deal_decoration()` (the Ace of spades and the King of hearts for the main menu), `lie_on_table()`, `is_moving()`, `update()`, `finish()`, `objects(&Cards)`. New cards and flips are steps that wait until every card lies still, so cards come one after the other; split and collect move all cards together. Face down is half a turn around z, as in `cards.rs`
- `assets/lang/en.ftl` and `de.ftl`: all texts of the graphic version (Fluent), read when the game starts and when the language or a key changes; the code asks for the names. The sign for money stands in the texts, `$1000` or `1000 €`. Messages during a round have room for about 35 letters per line, left of the text with the bet
- `cards.rs`: `Cards` loads the 52 faces (file names from the code: `format!("{rank:?}_{suit:?}")` in lower case) and the back from `assets/cards` (through `assets::path`); `objects(card, transform)` gives the two sides of a card in a pose (without a turn the face faces up and the back, turned over, faces down; a card face down is the whole card turned over, half a turn around z); `back(place)` for the top of the discard pile; `WIDTH` 63 mm, `LENGTH` 88 mm
- `assets.rs`: `path(name)` gives a file in the `assets` folder: the one next to the program (the downloaded game), otherwise the one in this repo (`CARGO_MANIFEST_DIR`, with `cargo run`). every asset file is loaded through it
- `layout.rs`: where everything lies, in meters: the camera's eye (0, 0.62, 0.52) looking at (0, 0, 0.02), so the whole table is in the picture; the main menu looks from (0.35, 0.45, 0.6) to (-0.44, 0, 0.02) (`MENU_EYE`, `MENU_TARGET`), so the cards and chips are on the right of the picture; the dealer's cards from (-0.011, 0.0005, -0.16), the player's from (-0.011, 0.0005, 0.1), so there is room in front of them for the bet and the keys; `CARD_STEP` (0.022, 0.0005, -0.012), so the cards overlap and each corner with the value stays visible; all hands lie centered, `HAND_STEP` 22 cm apart, closer together with 3 or 4 hands (`ALL_HANDS`, 60 cm for all of them); `SHUFFLING` (0, 0.0005, -0.10) is the middle of the pile while the cards are shuffled; `dealer_card()` and `player_card()` give points (`Vec3`), `beside()` and `in_front()` say where a hand's total and result stand; `bet_place()` gives the middle of a hand's bet, `BET_SIGN` (-0.092, 0, -0.112) is the place of the sign with the whole bet and `INSURANCE_TEXT` (-0.178, 0, 0.016) the middle of the question for the insurance; `GOLD_CHIP` (-0.30, 0.0005, 0.073) and `PURPLE_CHIP` (-0.30, 0.0005, 0.020) are the places at the left edge where the special chips lie ready, `INSURANCE` is the place of the insurance right of the oval; the shoe at (0.328, 0, -0.22), turned by 30 degrees (`SHOE_TURN`), the discard pile in its holder at (-0.34, 0, -0.22); the size of the cloth (`CLOTH_RADIUS` 0.61, `CLOTH_MIDDLE` z -0.32, `CLOTH_BACK` z -0.36), which `on_cloth()` uses for the mouse, too; `OVER_RIM` and `PLAYER_SIDE`: how high and how far chips slide to the player; `furniture()` puts the table and the oval together
- `sign.rs` (feature 7): `BetSign`, the small wooden sign with the whole bet (76 × 31 mm, leaning back 34° from upright, so it faces the player). The picture is `textures/bet-sign.png`, the amount is printed on it with `Engine::text_texture`, gold over a dark shadow, and every amount is built only once. It comes up in 0.15 s while `playback.bet_on_the_table()` has a bet and goes away with it. When the dealer has Blackjack it turns over in 0.4 s and shows that word; only halfway its edge is seen, so the letters never stand on their head. When the player leaves the table it is gone at once, so no card slides through it. Tests check that no flying chip touches it and that it stands beside the dealer's cards
- `dealing_shoe.rs` (feature 7): the dealing shoe and the holder for the used cards. Every part is a drawing from the side that `part()` pulls apart to its width. `Looks` has the wood, the golden line and the two kinds of glass. Stacks are made of blocks with 1, 2, 4 … 256 cards (`BLOCKS`), so nine shapes are enough for every number. `DealingShoe::objects(cards, stock, shuffling)` puts everything together with the numbers in `Stock` (`left`, `cut`, `used`) and the cards of a shuffling, the highest ones first: they hide the others, which then cost almost no time. Sixteen single cards (`SINGLES`) differ a little, so a pile of them shows no pattern; `first_card()` says where new cards start and `on_top_of(used)` where used ones lie. The ways: `in_the_gap(front)` tilts a card as steep as it fits below the front wall, `curve()` is a soft curve from three points, and from them come `way_out()`, `way_back()` and `way_into_the_holder()`. For the shuffling `in_the_holder()` and `in_the_shoe(count)` say where the piles are, and `above_the_shoe()` how far a pile goes up to get over the walls
- `shuffling.rs` (feature 7): `Shuffling`, all cards on their way back into the shoe, every one on its own. `new(stock, cut)` is the whole shuffling: both piles come to the middle (`GATHER` 0.8 s), two halves go up (`LIFT` 0.35 s), fall into each other card by card, one from the left, one from the right (`DROP` 1.3 s), and are pushed together (`PUSH` 0.3 s), all of it twice (`ROUNDS`), the cut card goes in from the side (`CUT` 0.45 s), and the pile goes into the shoe from above (`HOME` 0.95 s). `back(stock, left, cut)` is only the last part, for the used cards in the holder. The rules have shuffled long before. Where a card is depends on nothing but the time, so skipping and slow frames can't break it. `begins()` is true for the first second (`BEGINS`): until then a key or a click can't skip the shuffling (`Playback::shuffling_begins()`). A `Pile` is the place of its lowest card and the step from card to card, because the cards in the shoe are slanted; a `Way` is a soft curve from pile to pile. `parts()` and `cut_card()` give what is drawn, with a back only for cards that can be seen from above, `weight()` where the weight in the shoe stands. Tests check that no card dips into the table or cuts through the glass, that every card has a place of its own after each round, and that nothing jumps between two frames
- `furniture.rs` (feature 7): the table as shapes from corners and triangles: `cloth()` (a half circle), `band()` pulls a profile along the round side, for `rim()` (leather, 6 cm wide, 2.1 cm high) and `frame()` (wood), `board()` at the straight side, `strip()` lays an image along the round side for the print: two golden lines and `RULES` (three texts, English in every language). The images repeat (`Engine::load_tiles`). `LEATHER_TINT` and `WOOD_TINT` make the dark images brighter
- `light.rs` (feature 7): the mood at the table: `CASINO_LAMP` with its soft shadows for `Engine::set_light`, and `GOLD_SHINE`, `WOOD_SHINE` and `CHIP_SHINE` for `Engine::set_shine`. Cloth, leather, cards and letters stay matte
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
- Dec 25, 2026: the developer checked 4.2.7 in regular play on Windows and was very happy with it. The save used had only table 1 open, so the slide-in after a table change is still to be seen. Published the same day as `v0.3.0-alpha` for Windows and Linux (commit `45069e1`).
- Dec 25, 2026: 4.2.8 implemented in shared mode: the developer wrote the new lines, the assistant changed the existing ones. The messages moved to the left edge above the hands and lost most of their numbers; the flying number alone shows a win or a loss. The first three tests of the graphic version's messages were added (one in `hud.rs`, two in `playback.rs`). No change to the rules, the engine or the save files. Both projects compile without warnings and pass all 91 tests.
- Dec 25, 2026: the developer checked 4.2.8 in regular play on Windows (5 rounds: a win, losses and a surrender) and was happy with it. Still to be seen: whether “Push!” (about half a second) can be read in time, “Double!” and “Split!”, split hands, the news about a new table, long messages and the summary at game over.
- Dec 25, 2026: the behavior of payouts, doubles, splits and the special chips was discussed and decided (see Bet chip design). No code yet.
- Dec 25, 2026: 4.2.9 implemented in shared mode: the developer wrote the new file and lines, the assistant changed the existing ones. `chips/settling.rs` turns bet and payout of a hand into `SettledChip`s, each with a `Mover` from the engine like the cards: on a win the dealer's chip flies in (`PAY` 0.45 s), rests beside the bet (`REST` 0.15 s), and both slide to the player (`COLLECT` 0.40 s); a push slides back at once; a lost bet flies to the dealer (`LOSE` 0.45 s), and on a surrender a chip with half of it comes back. In `Selection`, `hand_over()` moves the five chips out of sight while the settled ones take over; `Chips::draw_settled` draws them in the color of the bet. `amounts()` lists all 64 values that can stand on a chip. `layout::bet_place` knows the place of every hand for 4.2.10. No change to the rules, the engine or the save files. Both projects compile without warnings and pass all 97 tests; a simulation of 60 random games found no jumping or forgotten chip.
- Dec 25, 2026: first check of 4.2.9 in regular play on Windows; the developer was happy with it. The statistics show four settled rounds, all of them surrenders, so the way of the bet to the dealer and the way of the dealer's chip to the player were on screen. Still to be seen: a win (both chips side by side), a normal loss, a push (and whether "Push!" can be read long enough), a Blackjack, a won double, split hands one after the other, and finishing the payout with a click.
- Dec 25, 2026: fixed a bug that `v0.3.0-alpha` still has: a bet key pressed in the single frame after the end of a round started the new round before the old cards were collected, so 9 cards lay on the table instead of 4. `act` now calls `playback.update(0.0, …)`.
- Dec 25, 2026: 4.2.10 implemented by the assistant (the developer handed the step over). New file `chips/stakes.rs`: `Stakes` holds one chip per hand and a second one after a double, each with a `Mover`; `place()`, `double(hand)`, `split(hand, hands)`, and `take(hand)`, which gives the places to `settle()`. A new chip comes from the player's side in `ADD` 0.3 s, as long as the hands of a split need to move apart (`REARRANGE`), so it lands before the next card. The two chips of a double lie 21 mm before and behind the middle. `settle()` now moves the chips that really lie there, so every hand has its own. `Selection::hand_over()` lets the round's chips take over as soon as the chosen one has landed, and `Chips::draw_round` draws them. After a split each hand shows the total of its one card until the second one lands. The text for split Aces is gone from `en.ftl` (the console version keeps its own). No change to the rules, the engine or the save files. Both projects compile without warnings and pass all 103 tests (63 + 32 in Blackjack, 8 in the engine). A simulation of 60 random games (2590 rounds, 768 doubles) and of every order of splits and doubles with four hands found no jumping, touching or forgotten chip.
- Dec 25, 2026: 4.2.9 and 4.2.10 checked in regular play on Windows; the developer was happy with both. The statistics show nine rounds: four wins (one Blackjack, one won double) and five losses (one lost double, one surrender). Still to be seen: splits, a push (and whether "Push!" can be read long enough), and the news about a new table.
- Dec 25, 2026: the open cases checked in a test version with prepared cards: a pair with both hands doubled, a push, four hands, split Aces, and the news about table 2. The developer was happy with the splits. Two changes came out of it and are built: the place and time of "Push!", and the 5 seconds for the news about the tables. All 103 tests pass (two of them now cover these times). Played through with the prepared rounds, "Push!" is there for 2.0 seconds and the news for 5.0 seconds; the round with four hands takes as long as before. Still open: whether "Double!" and "Split!" can go away.
- Dec 25, 2026: the developer checked both changes in the test version (a pair with both hands doubled, the news about table 2, and a push) and was happy with them. 4.2.10 is finished. Rare cases still to be seen in regular play: the five chips sliding in after a table change, the news about moving to another table, long messages, a click during a payout, and the summary at game over.
- Dec 25, 2026: 4.2.11 implemented by the assistant (the developer handed the step over). Rules: `Action::LastChance` became `Action::AllIn`, which works with any number of chips before a round, and `Event::BetPlaced` says `all_in`; the save files stay the same. The console version has the key A with a question. Graphic version: the new file `chips/special.rs` holds `SpecialChip`, used for the gold and the purple chip; each one lies ready, is offered, lies on the table, or is lost or won, and brings its own payout chips. `settling.rs` got `pay()`, which settles any bet at any place. `Chips` builds the numbers of an all-in when they are needed; from 10 000 on the gold chip shows “10k”. The engine needed no change. Both projects compile without warnings and pass all 117 tests (66 + 43 in Blackjack, 8 in the engine). A simulation of 200 random games (5851 rounds, 611 all-ins, 77 of them with 10 000 chips or more, 157 last chances, 73 won and 166 lost insurances) found no jumping, touching or forgotten chip. The console version was played with scripted keys (all-in with yes and no, last chance). How it looks was checked afterwards (next entry).
- Dec 25, 2026: 4.2.11 checked in a test version with nine prepared rounds; the developer was happy with it. One change came out of it and is built: the Yes and No buttons no longer show their keys. All 117 tests pass. The statistics of the test game show insurance won, lost and refused, a push, a surrender, big lost all-ins, game over, a won last chance and an all-in with Blackjack. The player never had more than 6150 chips, so two cases are still to be seen: the gold chip with 10 000 chips or more (“12k”), and the news about several tables that open at once after a big all-in. Measured with the font, that news covers no chip even with six tables; from four tables on it lies over a part of the discard pile for up to 5 seconds.
- Dec 25, 2026: the developer checked the two remaining cases and the shorter Yes and No buttons in a second test version (6350 chips, two all-ins won in a row, four tables opened at once, insurance refused) and was happy with them, also with the long news over the discard pile. 4.2.11 is finished.
- 4.2.8 to 4.2.11 are finished; they go into `v0.4.0-alpha` together with features 5 and 6.
- Dec 25, 2026: the behavior of feature 5, the main menu, was discussed and decided (see the engine concept: Blackjack on the engine, Look and camera, Version 1).
- Dec 25, 2026: feature 5, the main menu, implemented by the assistant (the developer handed the step over), steps 5.1 to 5.3. The engine reports Up and Down. Two new files: `menu.rs` (the buttons and the way through them) and `camera.rs` (the two views and the glide). The welcome back screen is gone; the game always starts with the menu. The view from outside was chosen from rendered pictures. No change to the rules, the console version or the save files. Details that came up while building: nothing but Up, Down and Enter does something in the menu; the texts wait until the picture has arrived; a chip that was raised before leaving lies flat again; the lost bet of an unfinished round flies up out of both views; at the last chance all five chips lie in the menu and slide away once the picture is at the seat. All 128 tests pass. Four random players pressed keys and buttons for 40 seconds each in a copy without a window (about 45,000 steps): no crash, and the table was always complete in the menu.
- Dec 25, 2026: feature 5 checked by the developer in a test version with its own save folder; the developer was happy with it, and nothing had to change. Feature 5 is finished. The test game was short: its statistics show one round, a lost all-in that ended the game. Leaving in the middle of a round, the note about the old save and the last chance were played through in the copy without a window; whether the developer saw them isn't recorded, so they are worth a look in regular play.
- Dec 25, 2026: the main points of feature 6, the settings, were discussed and decided (see the engine concept: Blackjack on the engine, Platforms and Steam, Version 1).
- Dec 25, 2026: feature 6, the settings, implemented by the assistant (the developer agreed to the details and handed the step over), steps 6.1 to 6.4. New files: `settings.rs`, `settings_menu.rs`, `keys.rs`, `texts.rs`, `hud/settings_view.rs` and `assets/lang/de.ftl`. The engine has two new libraries, `toml` and `sys-locale`. No change to the rules, the console version or the save files; `settings.toml` is a new file next to them. `key-statistics` is gone from en.ftl: Statistics is a row of the list now, and I still works while betting. Details that came up while building: Y and N can't be chosen as keys; messages on the table disappear when the language or a key changes; only the ways of the chips over the table follow the speed, not lifting and choosing them. All 151 tests pass. Nine random players pressed keys and buttons and dragged the mouse for 40 seconds each in a copy without a window, in both languages and at 50 % to 300 % (about 38,000 steps): no crash, no missing text, and always the same number of things on the table. Fullscreen and two window sizes were measured on Windows with a small test program. The developer still has to check the settings.
- Dec 25, 2026: the developer looked at the settings in a test version: fullscreen works. Two changes came out of it. Esc at the table was meant to open a menu (Resume, Settings, Stats, Quit) and not the settings, with only "Tables" left at the top right; and fullscreen needs a choice of the resolution, up to the highest one of the screen, on screens up to 4K.
- Dec 25, 2026: both changes implemented by the assistant. `TableMenu` is a new screen; the row Statistics is gone from the settings; `Size` is now `Resolution` and works in fullscreen, too, where the engine calculates the 3D picture with fewer pixels and keeps the texts sharp. `settings.toml` has a new value `resolution` in the group `window`; older files still work. New texts: `tables`, the four `table-menu-…` and `settings-resolution`; `key-settings`, `key-tables`, `key-leave`, `settings-size` and `settings-statistics` are gone. No change to the rules, the console version or the save files. All 156 tests pass. Nine random players pressed keys and buttons for 40 seconds each in a copy without a window (about 41,800 steps): no crash and no missing text. Pictures were checked in 16:9, 4:3 and 21:9, and switching between sizes and resolutions in a real window on Windows (screen 2560 × 1440). Not tested: Linux, and a real 4K screen.
- Dec 25, 2026: feature 6 checked by the developer in a second test version; the developer was happy with it, and nothing had to change. Feature 6 is finished. The test game was short: its statistics show one round, a lost all-in that ended the game, and its settings file didn't change. So another resolution was applied only in the assistant's own checks; it is worth a look in regular play.
- Dec 25, 2026: `v0.4.0-alpha` prepared: version, changelog in the README, and all checks. All 156 tests pass. The release build for Windows was made from a clean copy with only the files that go to GitHub, and packed like the workflow does. The packed files were played in a build without a window, from another folder and with a copy of a save from before this version: it loaded with its chips and statistics. The packed program itself wasn't started. GitHub builds the Linux version; it wasn't built here.
- Dec 25, 2026: `v0.4.0-alpha` published for Windows and Linux (commit `3d782a0`, built with the engine at `7ea7dbc`). GitHub built both versions; the finished downloads weren't started yet.
- Dec 26, 2026: the developer played the finished Linux download of `v0.4.0-alpha` on the laptop. The settings file shows German and fullscreen in the resolution of the screen. No crash note was left, and the save shows 14 rounds without a split or an insurance. A start of the finished Windows download isn't recorded yet.
- Dec 26, 2026: the outdated parts of both concepts were checked against the code and corrected, and AGENTS.md was updated. The 66 library tests pass on the laptop (Rust 1.100.1). The other 90 weren't run there: the libraries that came with feature 6 (`toml`, `sys-locale`) weren't downloaded on the laptop yet.
- Dec 26, 2026: the notes from playing were discussed and the plan agreed; the developer handed the steps over. The seven missing libraries are downloaded on the laptop, and all 156 tests passed there before the change.
- Dec 26, 2026: the notes implemented by the assistant. Settings: rows VSync and FPS; the engine got `set_vsync` and `set_frame_rate` for them. Table: no more buttons “Next round” and “All-in”, “Tables” at the bottom right, the stats box under the shoe, messages under the discard pile, money with $ or €. Chips: gold and purple lie on the player's side with a word on them; `chips/special.rs` now moves them with the same `Motion` as the five, and `Selection` knows the gold one as the sixth. All 167 tests pass on the laptop (66 library, 83 graphic version, 18 engine). The widths of the texts were calculated with the font; the game itself wasn't started. Not checked yet: everything in a real window, above all how well “Insurance” can be read on the chip, and VSync and the frame rate on Linux and Windows.
- Dec 26, 2026: the developer had a first look at the changes on the laptop: it looks very good. One wish came out of it and is built: the raised special chips turn towards the player (`toward_player()` in `chips/motion.rs`, the constant `TOWARD_PLAYER` says how far). All 168 tests pass on the laptop (66 library, 84 graphic version, 18 engine). Not seen in the window yet.
- Dec 26, 2026: the developer looked at the turned chip in the window and likes it. Two more wishes are built: “Choose your bet:” in the middle above the five chips, and buttons without keys. All 170 tests pass on the laptop (66 library, 86 graphic version, 18 engine).
- Dec 26, 2026: the developer looked at both in the window and was happy with everything for now. The changes are published as `v0.4.1-alpha` and not as 0.5.0, because they only polish what `v0.4.0-alpha` brought; the next minor number is for a big change. The new version is prepared with the engine at `c6edd71`: version, changelog in the README, and all checks. The developer didn't mention the raised purple chip, so how well “Insurance” can be read on it is still open.
- Dec 26, 2026: `v0.4.1-alpha` published for Windows and Linux (commit `9f1603b`, built with the engine at `c6edd71`). Both ZIP files hold the program and exactly the 73 other files they should; this was compared through their tables of contents. The finished downloads weren't started yet.
- Dec 26, 2026: feature 7, part table and camera, built by the assistant after the developer's yes to the whole plan. New: `furniture.rs`; the engine got `mesh` and `load_tiles` for it. The view from the seat is higher and farther back (see Look and camera in the engine concept). The mouse finds the round cloth. The stats box stands at the top right beside the shoe, “Choose your bet:” between the oval and the chips at the new place. With the whole table in the picture there is no table edge at the bottom to slide behind, so all chips on their way to or from the player slide over the padded rim (7 cm up at the end, a bit slower than before: 0.35 s instead of 0.25 s to leave, 0.50 s instead of 0.40 s to collect). “Double!” and “Split!” are gone, and after both the game goes on after 0.2 s instead of 0.7 s. Tests check that cards and chips lie on the round cloth, that no chip touches the rim on its way and that chips start and end outside the picture. All 183 tests pass on the laptop (66 library, 96 graphic version, 21 engine). The real shapes were painted into test pictures without the game (seat, four hands, main menu, the way between them). Not checked yet: everything in the window, and Windows.
- Dec 26, 2026: the developer looked at the new table in the window and is happy with it so far. New wishes for the bet amount, the displays at the edges and the buttons came out of it (see Notes after the first look at the new table). They are painted as test pictures, no code changed. Still to be looked at: the way of the chips over the rim.
- Dec 27, 2026: the developer chose from the test pictures, and the displays are built by the assistant: the sign with the bet (`sign.rs`), “Table 1” and the money without a plate at the top left, everything at the edges fixed to the real window, the raised buttons (`hud/raised.rs`) and the small table as the button “Tables”. The engine got pictures, plates with shades, several fonts and `window_corners` for it. All 193 tests pass (66 library, 104 graphic version, 23 engine). The shaders were checked with `naga`, and the real drawing code was looked at in pictures from a scratch copy that draws without a window: rounds with one and four hands, doubles, “Push!”, the all-in question, a held button, English and German, 16:9, 21:9, 4:3 and 1280 × 720. In 4:3 the stats box covers a corner of the shoe.
- Dec 27, 2026: the developer looked at the displays in the window and finds that everything works quite well for now, without a wish for a change. The next part of the look can begin.
- Dec 27, 2026: the licenses of the artwork are settled: everything the developer made (cards, chips, textures) is now MIT OR Apache-2.0 like the code. Only the Loadout Lab logo stays all rights reserved: `cards/back.png` and the `logo_3d` files in `cards/parts`. This replaces the note from Dec 16, 2026 that all card images stay all rights reserved. The table cloth is the only texture from Poly Haven (CC0). `README.md` and `assets/CREDITS.md` are up to date; no code changed
- Dec 27, 2026: the way to a signed Windows installer was discussed (see Windows installer and signing). Nothing is built yet
- Dec 27, 2026: light, step 1: the casino lamp. The developer wrote the new code of both projects from the guide; the assistant corrected a few slips and changed the existing lines. All 197 tests pass (66 library, 104 graphic version, 27 engine). The developer looked at it in the window and is happy with it.
- Dec 28, 2026: shadows, step 2: cards, chips, sign and shoe throw soft shadows. The developer wrote the new code of both projects from the guide; the assistant corrected a few slips and changed the existing lines. All 199 tests pass (66 library, 104 graphic version, 29 engine). The developer played with them in the window; two wishes about messages came out of it, none about the shadows.
- Dec 28, 2026: both wishes built by the assistant (see Notes after the look at the shadows): “Push!” slides out of the oval, and the insurance is asked between the special chips and the cards. The engine didn't change. All 200 tests pass (66 library, 105 graphic version, 29 engine). Looked at in pictures from a scratch copy: one to four hands, an all-in, two Blackjacks, the insurance taken, lost, won and not affordable, English and German, 16:9 and 5:4. With four hands the “Push!” of the third one lies over the empty oval. The developer played this version in the window.
- Dec 28, 2026: “BlackJack!” out of the oval, the dealer's Blackjack on the sign, and red totals over 21, chosen by the developer from test pictures and built by the assistant. The engine didn't change. All 203 tests pass (66 library, 108 graphic version, 29 engine). Looked at in pictures from a scratch copy: a Blackjack with a chip and with an all-in, a Blackjack of the dealer and of both, the insurance paid, totals over 21 for the dealer, the player and one hand of a split, English and German, 16:9 and 5:4. The messages at the left edge stand 20 units higher, so the news about a table doesn't touch “BlackJack!”. The developer played this version in the window and is happy with it.
- Dec 28, 2026: the guide for step 3 of light and shadows, the edge smoothing with MSAA, is written (in `CODEX Output`). It was tested in a scratch copy: with the code of the guide and the changes of the assistant all 206 tests pass (66 library, 109 graphic version, 31 engine), and pictures show every step, the settings in both languages, 16:9 and 5:4. In the projects nothing is built yet. Planned here: the row “Edge smoothing” (“Kantenglättung”) below the resolution, with “Off” and the MSAA steps of the graphics card; `smoothing` in the group `window` of `settings.toml`; and slightly narrower rows, so eight of them fit on the page. 4× as the default is a proposal.
- Dec 28, 2026: edge smoothing, step 3: MSAA with 2×, 4× and 8×, and the row “Edge smoothing” (“Kantenglättung”) in the settings. The developer wrote the new file and the shader function of the engine from the guide and handed over the rest; the assistant corrected a few slips, wrote the settings of Blackjack and connected everything. All 206 tests pass (66 library, 109 graphic version, 31 engine). Looked at in pictures from a scratch copy: all four kinds match the planned pictures exactly; changing the kind through the menu, the next start, an unknown value in the file (it becomes 4×) and a card that can only do 4× work. The developer agreed to the result and to 4× as the default after the report.
- Dec 28, 2026: the developer played the new look on the Windows PC in a release build (NVIDIA RTX 3080) and was happy with everything. The settings file shows fullscreen in the resolution of the screen, MSAA 8×, VSync off and no frame rate limit, and there was no crash note. The statistics of the game show 15 rounds without a split or an insurance, so both are still to be seen there with the new look. Three wrong or outdated comments were corrected (`lib.rs`, `rules.rs`, and `light.rs` of the engine).
- Dec 28, 2026: `v0.5.0-alpha` prepared with the engine at `6d6ad9e`: version, changelog in the README, and all checks. All 206 tests pass on the Windows PC. The engine has to be pushed first, because the new look needs its new functions.
- Dec 29, 2026: `v0.5.0-alpha` published for Windows and Linux (commit `2fce696`, built with the engine at `6d6ad9e`). Both ZIP files hold the program and exactly the 79 other files they should; this was compared through their tables of contents, with the checksums. The finished downloads weren't started yet.
- Dec 29, 2026: TAA, step 4 of light and shadows, built by the assistant. Every moving thing has a name for the engine now (`Object::thing`): cards their number since the start of the game (`TableCard::number`), chips their place in their list, and the sign. The settings offer “TAA” after MSAA 8×; in the file it is `taa`. MSAA 4× stays the default. All 216 tests pass on the Windows PC (66 library, 111 graphic version, 39 engine). Looked at in pictures from a scratch copy: a card on its way, the glide from the menu to the seat, half the resolution, a high window, the settings, Vulkan and DirectX 12. The developer looked at it in the window on the PC and is happy with it. It needs the engine at `f6553af`.
- Dec 29, 2026: DLAA and DLSS, the technique of step 5 of light and shadows. The row “Edge smoothing” offers both after TAA, and with DLSS a second row for its quality appears (“DLSS quality”, “DLSS-Qualität”: Quality, Balanced, Performance; in the file `dlss_quality`). They are only built with the feature `dlss` and only offered on an NVIDIA RTX card with Vulkan. DLAA is built, with `dlss.rs` in the engine and the number of the game (`Game::id`) written by the developer, and it was started in the window once. For DLSS the developer wrote the last functions in `dlss.rs`, the switch for the quality in the engine, and the setting in the file; the assistant added the row, its texts and three tests. The rows of the settings are as close together as on the page with the keys now, so that nine of them fit. All 219 tests pass on the Windows PC with and without the feature (66 library, 114 graphic version, 39 engine). Looked at in pictures from a scratch copy: choosing DLSS and a quality through the menu, the next start, and a card without DLSS, where a saved DLSS is TAA. The developer then played with all kinds in the window on the PC: everything works and looks good in its own way, DLAA is the favorite, and TAA looks very good, too.
- Dec 29, 2026: the start of the game is decided (see Start of the game), and the files for it are in `assets/intro/`: the Loadout Lab intro as a video with sound, and the background for NVIDIA's logo. They are listed in `assets/CREDITS.md`. The game doesn't use them yet. Playing the video was tried out in a scratch copy only; the numbers are in the engine concept (Video for the intro).
- Dec 29, 2026: the start of the game and the volume, built completely by the assistant (the developer handed it over and agreed to the four new libraries of the engine). New file: `intro.rs`. The row “Volume” (“Lautstärke”) stands below the speed. All 235 tests pass on the Windows PC with and without the feature `dlss` (66 library, 118 graphic version, 51 engine). Looked at in pictures from a scratch copy: the video in four shapes of the window, both parts, skipping with a key and with the mouse, the menu coming out of the black, the settings in both languages with nine and ten rows, dragging the volume, and a missing, a cut and a damaged video. The numbers for the video are in the engine concept. The developer looked at it in the window on the PC and is happy with it. Nothing of it ran on Linux yet. Building on Linux needs a package for the sound now (`libasound2-dev` on Ubuntu, `alsa-lib-devel` on Fedora, `alsa-lib` on Arch); the workflow for the downloads installs it, but hasn't run with it yet.
- Dec 29, 2026: the loading screen, asked for by the developer after seeing the empty white window at the start, and built by the assistant with the developer's picture. New file: `loading.rs`. The engine has one new library, `softbuffer`; the developer agreed to it. All 242 tests pass on the Windows PC with and without the feature `dlss` (66 library, 119 graphic version, 57 engine). The picture tool shows the loading screen, and the real windows were tried on an invisible desktop of the PC (details in the engine concept, Loading screen). The developer looked at it in the window on the PC and is happy with it.
- Dec 29, 2026: the new look of the menus, first part, built by the assistant. New: the wood-brown buttons (`Kind::Wood`), raised buttons that grow with their height and have a brighter rim when they are lit, and `Hud::add_raised`. Raised buttons can press everything a click can mean now, not only keys, and `View` knows the mouse and the chosen button. The settings, the page with the keys, the statistics, the table choice and the quit question have the new buttons. Checked in pictures from a scratch copy, also with the mouse.
- Dec 29, 2026: the new look of the menus, second part. The developer wrote `hud/menu_view.rs`: the golden title, the main menu, the entry of the name and the menu at the table. The assistant connected it, removed the old code from `hud.rs` and the text `welcome`, and wrote its tests: one of them compares the shape of both titles with their place. All tests pass on the Windows PC with and without the feature `dlss` (66 library, 121 graphic version), without warnings. Checked in pictures from a scratch copy, in German and English and with the mouse. The loading bar counts 138 textures, with `dlss` 139, both measured. The developer looked at the menus in the window on Windows and likes them at first sight.
- Dec 29, 2026: the developer heard a humming in the main menu that the volume didn't change. It was the graphics card and not the sound: with VSync off and no limit it drew the menu about 440 times per second (99 % load, about 350 W on the RTX 3080; about 235 W with 240 frames and 100 W with 120), and the sound library hands out pure silence after a sound has ended. With 240 frames the humming was gone. So the limit is 60 at the first start now, and “unlimited” is read from the file as a choice of its own. All tests pass on the Windows PC with and without the feature `dlss` (66 library, 121 graphic version), and a test copy without a settings file ran with 60 frames.
- Dec 29, 2026: the credits, built by the assistant: `credits.rs` with what they say and where every line is, `hud/credits_view.rs` with how they look, the sixth button of the main menu, and the script for the license texts. They run for about half a minute, the last line rests in the middle, and only Esc, “Back” and the end lead to the main menu. All tests pass on the Windows PC with and without the feature `dlss` (66 library, 124 graphic version). Checked in pictures from a scratch copy, in both languages, with the mouse and with NVIDIA's part. The script ran on the PC for Windows and for Linux; its step in the release on GitHub ran for the first time with `v0.6.0-alpha`. The downloads before it (up to `v0.5.0-alpha`) don't contain the license texts. The developer looked at the credits in the window on the PC and approved them.
- Dec 29, 2026: `v0.6.0-alpha` prepared with the engine at `8ccbc02`: version, changelog in the README, and all checks. It is built without the feature `dlss`, so nothing from NVIDIA is in the downloads; the workflow also leaves out `intro/nvidia-background.png`, which only a build with `dlss` shows. The developer agreed that our own code for DLAA and DLSS goes to GitHub.
- Dec 29, 2026: `v0.6.0-alpha` published for Windows and Linux (commit `cece284`, built with the engine at `8ccbc02`). Both ZIP files hold the program and exactly the 85 other files they should, and nothing from NVIDIA; this was compared through their tables of contents, with the checksums. The finished downloads weren't started yet.
- Dec 29, 2026: new card images. The developer made new pictures for the king, the queen and the jack with Nano Banana 3, and new symbols with an engraved pattern. The developer chose how the figures stand on the card: no dark background, a gold frame with the head looking out at the top, and the suit only in the corners of the card. The assistant changed `build_cards.py` for that and built all 52 faces with it; the back is unchanged. All tests pass, and the cards were looked at in pictures from a scratch copy, in the main menu and in a round with a split. The developer looked at them in the window on the PC and approved them. Not in a download yet.
- Dec 30, 2026: the transparent shoe and the discard holder are planned (see Look and camera in the engine concept) and in progress. Prepared by the assistant for step 1: `Shape` and `WOOD_TINT` in `furniture.rs` can be used from outside, `furniture::wood()` loads the wood once for the table and the shoe, `GLASS_SHINE` in `light.rs`, `SHOE_TURN` in `layout.rs`, and the image `textures/card-edges.png`.
- Dec 30, 2026: the transparent shoe, step 1 of 3. The developer wrote `dealing_shoe.rs` from the guide; the assistant corrected five slips, connected it, let new cards start in the opening of the shoe and wrote three tests. The shoe is turned and stands 12 mm further left (x 0.328), so it stays clear of the stats box; in a window with 4:3 the box covers a corner of it, as before. The numbers of the cards are still fixed (`CARDS` in `layout.rs`: 312 in the shoe, 78 of them behind the cut card, 40 used). The loading bar counts 143 textures, with `dlss` 144, both measured. All tests pass on the Windows PC with and without the feature `dlss` (66 library, 127 graphic version). Checked in pictures from a scratch copy: menu, a round with a split, clicks on the shoe and beside it, no edge smoothing, MSAA 4×, TAA, DLAA and DLSS, DirectX 12. The developer looked at it in the window on the PC and likes it. Still wrong: dealt cards fly through the front pane instead of the gap below it.
- Dec 30, 2026: the transparent shoe, step 2 of 3. Prepared by the assistant: `Blackjack::shoe()` and `Shoe::cut()` in the rules library (only to look at, the rules are the same), `Stock` in `dealing_shoe.rs` with the three numbers for the display, and in `table_cards.rs` the place `Place::Shoe`, the field `stock`, `SLIDE_IN` and `COLLECT_LIFT`. The developer wrote the four blocks from the guide without a mistake in the code; the assistant connected them: the real numbers instead of `CARDS`, the empty holder at the start, the way through the gap, and the cards of a round go to the holder before a shuffled shoe is shown. Corrected on the way: used cards flew through the side wall of the holder, and the sideways card of a double would have dipped into the table while it turned over. All tests pass on the Windows PC with and without the feature `dlss` (66 library, 132 graphic version); one of them plays rounds until the shoe is shuffled and compares the display with the rules after each. Checked in pictures from a scratch copy: dealing with MSAA 4×, TAA, DLAA and DLSS, a double and the collecting, 60 rounds with a shuffle, leaving for the main menu; DirectX 12 runs. The loading bar still counts 144 textures with `dlss`, and a frame takes as long as before on both graphics units. The developer played with it in the window on Dec 31, 2026.
- Dec 30, 2026: the transparent shoe, step 3 of 3, the shuffling, built completely by the assistant; the developer handed it over. New file: `shuffling.rs`. The engine and the rules didn't change. The totals of the last round go away when its cards are collected; before, they would have stood on the table during the shuffling. The assistant also corrected the typos in the comments of the new code. All tests pass on the Windows PC with and without the feature `dlss` (66 library, 138 graphic version), without warnings. Checked in pictures without a window: the whole shuffling with MSAA 4×, TAA, DLAA and DLSS, skipping it in the middle, a new game after a game over, leaving for the main menu; DirectX 12 runs. The loading bar still counts 144 textures with `dlss`. A frame of the shuffling takes 1.6 ms with MSAA 4× and 2.1 ms with TAA on the RTX 3080 (1.0 ms without it) and 40 ms on the small AMD unit (38 ms).
- Dec 31, 2026: the developer tried the shuffling in the window, in a test version that shuffles after the first round, and couldn't see a real shuffling. It will be made differently. Found in pictures without a window: half a second after the result the next round starts by itself and the shuffling begins, so a click that should only lead on to the next round skips all of it. The falling itself was also only half a second long per round, in packets of 4 cards.
- Dec 31, 2026: the workspace was copied from the laptop to the PC. All tests of both projects pass there.
- Dec 31, 2026: the shuffling made anew, built by the assistant. The developer chose “riffle” out of three sketches (washing the cards on the table, riffle, both): as before, but much slower and card by card. All of it takes about six seconds instead of four. The first second can't be skipped, nor the collecting of the cards before it; after that any key or click shows the end at once, as before. All tests pass on the Windows PC with and without the feature `dlss` (66 library, 138 graphic version), without warnings. Checked in pictures without a window: the whole shuffling with MSAA 4×, TAA, DLAA and DLSS, a key during the collecting, at the start and in the middle, and leaving for the main menu. A frame takes 1.6 ms with MSAA 4× and with TAA on the RTX 3080 (1.0 ms without the shuffling) and about 44 ms on the small AMD unit, once up to 54 ms (39 ms without it). The developer looked at it in the window in a test version, and it stays like this.
- Next: the request to NVIDIA for the logo and the approval. That ends step 5 (details in the engine concept). TAA still has to be measured on the laptop. The developer chose the mood “casino lamp” from test pictures and wants to choose the edge smoothing in the settings, with “Off” and only the kinds the graphics card can do: MSAA, TAA, DLAA and DLSS (Dec 27, 2026). The developer writes the new code of this part, in five big steps listed in the engine concept, and the assistant edits the existing lines. Step 1, the lamp, step 2, the shadows, step 3, MSAA, and step 4, TAA, are built. Proposed order after that: the dealer's chip tray, the room and the dealer. Still to be tested on Windows: the finished download and the frame rate limit. The comparison preview still uses the arrows to switch tables. Later proposals include the look and Windows (see Version 1 and later in the engine concept)
