# All texts of the graphic version in English (Fluent, see https://projectfluent.org).
# The name on the left is what the code asks for; the game fills in the values in { }.
# Every other language is a file with the same names, for example de.ftl.
#
# The keys the player can change are values, too, and every text can use them: { $key-hit },
# { $key-stand }, { $key-double }, { $key-surrender }, { $key-split }, { $key-all-in },
# { $key-tables }, { $key-statistics } and { $key-quit }. The buttons show no keys.
#
# Money has the sign of the language: dollars here, euros in German. Nothing is converted.

## Main menu: the buttons show no keys, Up, Down and Enter go through them

welcome-back = Welcome back { $name }! You have ${ $chips }.
menu-continue = Continue
menu-new-game = New game
menu-options = Options
menu-statistics = Statistics
menu-credits = Credits
menu-quit = Quit

## Credits: they run over the screen, names stand in the program

credits-game-by = A game by Loadout Lab
credits-design = Idea, program and design
credits-pictures = Pictures and sound
credits-made-with-ai = made with AI
credits-cloth = Table cloth
credits-cloth-by = photographed by colormass, processed by Rico Cilliers
credits-fonts = Fonts
credits-fonts-by = by The Fredoka Project Authors and The Noto Project Authors
credits-technology = Technology
credits-libraries = and many more free libraries
credits-licenses = Their license texts come with every download, in the folder “licenses”.
credits-smoothing = Edge smoothing
credits-goodbye = Thanks for playing!

## Name entry

ask-name = What's your name?
save-replaced = Your saved game will be replaced.
key-ok = OK
key-esc-back = Back
greeting = Welcome { $name }!

## Always on the screen

table = Table { $table }
balance = ${ $chips }

# The small sign with the whole bet of the round.
bet = ${ $bet }

## At the right edge of the table: the button for the tables and the stats box (this game)

tables = Tables
stats-box-rounds = { $rounds ->
        [one] { $rounds } round
       *[other] { $rounds } rounds
    } · { $rate } won
stats-box-biggest = Biggest win ${ $chips }
stats-box-streak = Win streak { $streak } (best { $best })

## The menu at the table (Esc): the buttons show no keys, Up, Down and Enter go through them

table-menu-resume = Resume
table-menu-settings = Settings
table-menu-stats = Stats
table-menu-quit = Quit

## Settings (from the menu at the table, or Options in the main menu)

settings-title = Settings
settings-language = Language
settings-speed = Speed
settings-volume = Volume
settings-percent = { $percent }%
settings-window = Window
settings-in-window = Window
settings-fullscreen = Fullscreen
settings-resolution = Resolution
settings-smoothing = Edge smoothing
settings-dlss-quality = DLSS quality
settings-quality = Quality
settings-balanced = Balanced
settings-performance = Performance
settings-vsync = VSync
settings-on = On
settings-off = Off
settings-frame-rate = FPS
settings-unlimited = Unlimited
settings-keys = Keys
settings-apply = Apply
settings-not-saved = Could not save the settings: { $error }

## The page with the keys

name-hit = Hit
name-stand = Stand
name-double = Double
name-surrender = Surrender
name-split = Split
name-all-in = All-in
name-tables = Tables
name-statistics = Statistics
name-quit = Quit
keys-press-letter = Press a letter…
keys-not-usable = This key can't be used
keys-defaults = Default keys

## Leaving the table (Quit)

quit-question = Leave the table?
quit-loses-bet = The bet of this round is lost.
key-main-menu = Main menu
key-desktop = Desktop

## Betting

choose-bet = Choose your bet:
chip-preview = Preview · Table { $table } · Left / Right to switch · Esc to close
all-in-question =
    Do you really want to go all-in
    with ${ $chips }?
wrong-bet-key = Select a chip or press 1 to 5, { $key-all-in }, { $key-tables } or { $key-statistics }.
not-enough-chips = You don't have enough money for this bet!
last-chance = Last chance! Only an all-in is left.
reshuffled = Cut card reached, shuffling the shoe…

## Tables

choose-table = Choose a table:
# The number of the table and its bets.
key-table = { $table } · ${ $smallest }–${ $biggest }
key-back = Back
table-not-open = Table { $table } isn't open yet.
move-down =
    You can't pay the smallest bet here.
    Move to table { $table }?
moved-to-table = You move to table { $table }.
table-unlocked = New table unlocked: Table { $table }!
press-t = Press { $key-tables } to change tables.

## Insurance

# These stand between the special chips and the cards, so the lines must be short.
insurance =
    Dealer shows
    an Ace.
    Insurance
    for ${ $cost }?
insurance-not-affordable =
    Dealer shows
    an Ace. Not
    enough money
    for insurance.
insurance-taken =
    You take
    insurance
    for ${ $cost },
    ${ $left } left.
# The flying number shows what the insurance brings.
insurance-won =
    Insurance
    pays!
insurance-lost =
    No
    Blackjack.

## Yes or no: without their keys, but Y still says yes and any other key no

key-yes = Yes
key-no = No

## The turn

key-hit = Hit
key-stand = Stand
key-double = Double
key-surrender = Surrender
key-split = Split
wrong-turn-key = !! Press { $key-hit }, { $key-stand }, { $key-double }, { $key-surrender } or { $key-split } !!
cant-double = You can't double now!
cant-surrender = You can't surrender now!
cant-split = You can't split now!
twenty-one = 21! Stand

## Results

# The number that comes from a settled hand: a win flies into the total, a loss sinks.
gain = +${ $chips }
loss = −${ $chips }
# A push has no number. This text slides out of the oval, or after a split out of the bet of its hand.
push = Push!
# Slides out of the oval as well and goes to the player with the chips.
blackjack = BlackJack!
# Stands on the small sign beside the dealer's cards, also when both have one.
dealer-blackjack = Blackjack!

## Game over

game-over = You're out of money. Game over!
# After "->" Fluent picks the line that fits the number: "1 round", but "42 rounds".
game-summary =
    This game: { $rounds ->
        [one] { $rounds } round
       *[other] { $rounds } rounds
    } · { $won }% won
    Biggest win ${ $biggest } · most money ${ $most }
    Longest win streak { $streak }
# "key-main-menu" stands next to it.
key-new-game = New game

## Statistics: three columns, one row per number

stats-title = Statistics
stats-this-game = This game
stats-all-time = All time
stats-rounds = Rounds played
stats-won-lost-push = Won / lost / push
stats-win-rate = Win rate
stats-biggest-win = Biggest win
stats-biggest-loss = Biggest loss
stats-most-chips = Most money
stats-longest-streak = Longest win streak
stats-blackjacks = Blackjacks
stats-doubles = Doubles (won)
stats-splits = Splits
stats-surrenders = Surrenders
stats-insurances = Insurances
stats-highest-table = Highest table
stats-percent = { $percent }%
# An amount of money.
money = ${ $amount }
# The win rate before the first round.
stats-none = –

## Saving

save-failed = Could not save the game: { $error }
