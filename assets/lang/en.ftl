# All texts of the graphic version in English (Fluent, see https://projectfluent.org).
# The name on the left is what the code asks for; the game fills in the values in { }.

## Start

welcome = Welcome to the Casino
welcome-back = Welcome back { $name }! You have { $chips } chips.
key-continue = (Any Key) Continue
ask-name = What's your name?
key-ok = (Enter) OK
key-esc-back = (Esc) Back
greeting = Welcome { $name }!

## Always on the screen

table-and-chips = Table { $table } · { $chips } chips
bet = Bet { $bet }

## Top right at the table: the buttons and the stats box (this game)

key-settings = (Esc) Settings
key-tables = (T) Tables
key-leave = (Q) Quit
stats-box-rounds = { $rounds ->
        [one] { $rounds } round
       *[other] { $rounds } rounds
    } · { $rate } won
stats-box-biggest = Biggest win { $chips }
stats-box-streak = Win streak { $streak } (best { $best })

## Settings (Esc): only the statistics for now

settings-title = Settings
key-statistics = (I) Statistics

## Leaving the table (Q)

quit-question = Leave the table?
quit-loses-bet = The bet of this round is lost.
key-main-menu = (M) Main menu
key-desktop = (D) Desktop

## Betting

choose-bet = Choose your bet:
chip-preview = Preview · Table { $table } · Left / Right to switch · Esc to close
key-bet = ({ $key }) { $bet }
wrong-bet-key = !! Press 1 to 5, T or I !!
not-enough-chips = You don't have enough chips for this bet!
bet-placed = You bet { $bet } chips, { $left } left.
last-chance = Last chance! You go all-in with { $bet } chips.
reshuffled = Cut card reached, shuffling the shoe…

## Tables

choose-table = Choose a table:
key-table = ({ $key }) { $smallest }–{ $biggest }
key-back = (Any Key) Back
table-not-open = Table { $table } isn't open yet.
move-down = You can't pay the smallest bet here. Move to table { $table }?
moved-to-table = You move to table { $table }.
table-unlocked = New table unlocked: Table { $table }!
press-t = Press T to change tables.

## Insurance

insurance = Dealer shows an Ace. Insurance for { $cost } chips?
insurance-not-affordable = Dealer shows an Ace. Not enough chips for insurance.
insurance-taken = You take insurance for { $cost } chips, { $left } left.
insurance-won = Insurance pays { $chips } chips!
insurance-lost = No Blackjack. You lose your insurance ({ $cost } chips).

## Yes or no

key-yes = (Y) Yes
key-no = (Any Key) No

## The turn

key-hit = (H) Hit
key-stand = (S) Stand
key-double = (D) Double
key-surrender = (R) Surrender
key-split = (P) Split
wrong-turn-key = !! Press H, S, D, R or P !!
cant-double = You can't double now!
cant-surrender = You can't surrender now!
cant-split = You can't split now!
bust = Bust!
twenty-one = 21! Stand
doubled = Double! Your bet is now { $bet }.
split = Split! { $left } chips left.
split-aces = Split Aces get one card each and stand.
next-hand = Now playing hand { $hand }
dealer-bust = Dealer bust!

## Results

# The number that glides out of the bet: a win flies into the total, a loss sinks.
gain = +{ $chips }
loss = −{ $chips }
win = You win { $chips } chips.
lose = You lose { $chips } chips.
push = Push!
surrendered = You surrender and get { $chips } chips back.
blackjack-win = BlackJack! You win { $chips } chips!
blackjack-lose = Dealer has Blackjack! You lose { $chips } chips.
blackjack-push = Push! Both have Blackjack!
key-next-round = (Any Key) Next round

## Game over

game-over = You're out of chips. Game over!
# After "->" Fluent picks the line that fits the number: "1 round", but "42 rounds".
game-summary = This game: { $rounds ->
        [one] { $rounds } round
       *[other] { $rounds } rounds
    } · { $won }% won · biggest win { $biggest } · most chips { $most } · longest win streak { $streak }
key-new-game = (N) New game
key-quit = (Any Key) Quit

## Statistics (key I): three columns, one row per number

stats-title = Statistics
stats-this-game = This game
stats-all-time = All time
stats-rounds = Rounds played
stats-won-lost-push = Won / lost / push
stats-win-rate = Win rate
stats-biggest-win = Biggest win
stats-biggest-loss = Biggest loss
stats-most-chips = Most chips
stats-longest-streak = Longest win streak
stats-blackjacks = Blackjacks
stats-doubles = Doubles (won)
stats-splits = Splits
stats-surrenders = Surrenders
stats-insurances = Insurances
stats-highest-table = Highest table
stats-percent = { $percent }%
# The win rate before the first round.
stats-none = –

## Saving

save-failed = Could not save the game: { $error }
