# All texts of the graphic version in German. The names are the same as in en.ftl, where the
# rules for these files are explained. Hit, Stand, Double, Surrender, Split and All-in keep
# their English names, as in a casino.
#
# Messages during a round stand left of the bet: about 35 letters per line fit there.

## Main menu: the buttons show no keys, Up, Down and Enter go through them

welcome-back = Willkommen zurück, { $name }! Du hast { $chips } €.
menu-continue = Weiterspielen
menu-new-game = Neues Spiel
menu-options = Optionen
menu-statistics = Statistik
menu-credits = Credits
menu-quit = Beenden

## Credits: they run over the screen, names stand in the program

credits-game-by = Ein Spiel von Loadout Lab
credits-design = Idee, Programm und Gestaltung
credits-pictures = Bilder und Ton
credits-made-with-ai = mit KI erstellt
credits-cloth = Tischtuch
credits-cloth-by = fotografiert von colormass, bearbeitet von Rico Cilliers
credits-fonts = Schriften
credits-fonts-by = von The Fredoka Project Authors und The Noto Project Authors
credits-technology = Technik
credits-libraries = und viele weitere freie Bibliotheken
credits-licenses = Ihre Lizenztexte liegen jedem Download im Ordner „licenses“ bei.
credits-smoothing = Kantenglättung
credits-goodbye = Danke fürs Spielen!

## Name entry

ask-name = Wie heißt du?
save-replaced = Dein gespeichertes Spiel wird ersetzt.
key-ok = OK
key-esc-back = Zurück
greeting = Willkommen, { $name }!

## Always on the screen

table = Tisch { $table }
balance = { $chips } €

# The small sign with the whole bet of the round.
bet = { $bet } €

## At the right edge of the table: the button for the tables and the stats box (this game)

tables = Tische
stats-box-rounds = { $rounds ->
        [one] { $rounds } Runde
       *[other] { $rounds } Runden
    } · { $rate } gewonnen
stats-box-biggest = Höchster Gewinn { $chips } €
stats-box-streak = Siegesserie { $streak } (beste { $best })

## The menu at the table (Esc): the buttons show no keys, Up, Down and Enter go through them

table-menu-resume = Weiterspielen
table-menu-settings = Einstellungen
table-menu-stats = Statistik
table-menu-quit = Verlassen

## Settings (from the menu at the table, or Options in the main menu)

settings-title = Einstellungen
settings-language = Sprache
settings-speed = Tempo
settings-volume = Lautstärke
settings-percent = { $percent } %
settings-window = Anzeige
settings-in-window = Fenster
settings-fullscreen = Vollbild
settings-resolution = Auflösung
settings-smoothing = Kantenglättung
settings-dlss-quality = DLSS-Qualität
settings-quality = Qualität
settings-balanced = Ausgewogen
settings-performance = Leistung
settings-vsync = VSync
settings-on = An
settings-off = Aus
settings-frame-rate = FPS
settings-unlimited = Unbegrenzt
settings-keys = Tasten
settings-apply = Übernehmen
settings-not-saved = Die Einstellungen konnten nicht gespeichert werden: { $error }

## The page with the keys

name-hit = Hit
name-stand = Stand
name-double = Double
name-surrender = Surrender
name-split = Split
name-all-in = All-in
name-tables = Tische
name-statistics = Statistik
name-quit = Verlassen
keys-press-letter = Drücke einen Buchstaben…
keys-not-usable = Diese Taste geht nicht
keys-defaults = Standardtasten

## Leaving the table (Quit)

quit-question = Den Tisch verlassen?
quit-loses-bet = Der Einsatz dieser Runde ist verloren.
key-main-menu = Hauptmenü
key-desktop = Desktop

## Betting

choose-bet = Wähle deinen Einsatz:
chip-preview = Vorschau · Tisch { $table } · Links / Rechts zum Wechseln · Esc zum Schließen
all-in-question =
    Möchtest du wirklich mit
    { $chips } € All-in gehen?
wrong-bet-key = Wähle einen Chip oder drücke 1 bis 5, { $key-all-in }, { $key-tables } oder { $key-statistics }.
not-enough-chips = Für diesen Einsatz hast du nicht genug Geld!
last-chance = Letzte Chance! Es geht nur noch All-in.
reshuffled = Die Karten werden neu gemischt…

## Tables

choose-table = Wähle einen Tisch:
# The number of the table and its bets.
key-table = { $table } · { $smallest }–{ $biggest } €
key-back = Zurück
table-not-open = Tisch { $table } ist noch nicht offen.
move-down =
    Der kleinste Einsatz hier ist zu hoch für dich.
    An Tisch { $table } wechseln?
moved-to-table = Du wechselst an Tisch { $table }.
table-unlocked = Neuer Tisch offen: Tisch { $table }!
press-t = Drücke { $key-tables }, um den Tisch zu wechseln.

## Insurance

# These stand between the special chips and the cards, so the lines must be short.
insurance =
    Der Dealer
    zeigt ein Ass.
    Versicherung
    für { $cost } €?
insurance-not-affordable =
    Der Dealer
    zeigt ein Ass.
    Zu wenig Geld
    zum Versichern.
insurance-taken =
    Versicherung
    für { $cost } €,
    dir bleiben
    { $left } €.
# The flying number shows what the insurance brings.
insurance-won =
    Die
    Versicherung
    zahlt!
insurance-lost =
    Kein
    Blackjack.

## Yes or no: without their keys, but Y still says yes and any other key no

key-yes = Ja
key-no = Nein

## The turn

key-hit = Hit
key-stand = Stand
key-double = Double
key-surrender = Surrender
key-split = Split
wrong-turn-key = !! Drücke { $key-hit }, { $key-stand }, { $key-double }, { $key-surrender } oder { $key-split } !!
cant-double = Double geht jetzt nicht!
cant-surrender = Surrender geht jetzt nicht!
cant-split = Split geht jetzt nicht!
twenty-one = 21! Stand

## Results

# The number that comes from a settled hand: a win flies into the total, a loss sinks.
gain = +{ $chips } €
loss = −{ $chips } €
# A push has no number. This text slides out of the oval, or after a split out of the bet of its hand.
push = Push!
# Slides out of the oval as well and goes to the player with the chips.
blackjack = BlackJack!
# Stands on the small sign beside the dealer's cards, also when both have one.
dealer-blackjack = Blackjack!

## Game over

game-over = Du hast kein Geld mehr. Game over!
# After "->" Fluent picks the line that fits the number: "1 Runde", but "42 Runden".
game-summary =
    Dieses Spiel: { $rounds ->
        [one] { $rounds } Runde
       *[other] { $rounds } Runden
    } · { $won } % gewonnen
    Höchster Gewinn { $biggest } € · meistes Geld { $most } €
    Längste Siegesserie { $streak }
# "key-main-menu" stands next to it.
key-new-game = Neues Spiel

## Statistics: three columns, one row per number

stats-title = Statistik
stats-this-game = Dieses Spiel
stats-all-time = Insgesamt
stats-rounds = Gespielte Runden
stats-won-lost-push = Gewonnen / verloren / unentschieden
stats-win-rate = Gewinnquote
stats-biggest-win = Höchster Gewinn
stats-biggest-loss = Höchster Verlust
stats-most-chips = Meistes Geld
stats-longest-streak = Längste Siegesserie
stats-blackjacks = Blackjacks
stats-doubles = Doubles (gewonnen)
stats-splits = Splits
stats-surrenders = Surrenders
stats-insurances = Versicherungen
stats-highest-table = Höchster Tisch
stats-percent = { $percent } %
# An amount of money.
money = { $amount } €
# The win rate before the first round.
stats-none = –

## Saving

save-failed = Das Spiel konnte nicht gespeichert werden: { $error }
