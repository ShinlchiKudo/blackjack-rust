//! The graphic version of Blackjack on the Loadout Lab Engine. The rules live in the
//! library (`src/lib.rs`); this program shows them on the table.

mod cards;
mod hud;
mod layout;
mod playback;

use blackjack::rules::{Action, ActionError, Blackjack, Phase};
use blackjack::save;
use loadoutlab_engine::glam::Mat4;
use loadoutlab_engine::{Engine, Game, Key, Object, Texts};

use cards::Cards;
use playback::Playback;

/// The font of all texts.
const FONT: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/assets/fonts/Fredoka-Medium.ttf"
);

/// All texts in English.
const LANGUAGE: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/assets/lang/en.ftl");

/// How long a result stays on the table before the next round starts by itself, in seconds.
const RESULT_TIME: f32 = 3.0;

fn main() {
    loadoutlab_engine::run::<BlackjackGame>("Blackjack");
}

/// The graphic game: the rules and everything needed to show them.
struct BlackjackGame {
    /// The whole game: chips, tables, cards and what it waits for (the `blackjack` library).
    rules: Blackjack,
    /// Everything the game says.
    texts: Texts,
    /// The card images and the shape of a card.
    cards: Cards,
    /// The table top, the shoe and the discard pile; they never move.
    furniture: Vec<Object>,
    /// What the player has seen so far, and the events still to come.
    playback: Playback,
    /// How long the result has been on the table, in seconds.
    result_time: f32,
    /// What went wrong when the game was last saved.
    save_error: Option<String>,
}

impl Game for BlackjackGame {
    /// Sets the camera, loads the font, the texts and the card images, and continues the
    /// saved game.
    fn start(engine: &mut Engine) -> Self {
        engine.set_camera(layout::CAMERA_EYE, layout::CAMERA_TARGET);
        engine
            .load_font(FONT)
            .unwrap_or_else(|error| panic!("could not load {FONT}: {error}"));
        let texts = Texts::load(LANGUAGE)
            .unwrap_or_else(|error| panic!("could not load {LANGUAGE}: {error}"));
        let cards = Cards::load(engine);
        let furniture = layout::furniture(engine, &cards);
        // The same save as the console version.
        let all_time = save::load_all_time();
        let rules = match save::load() {
            Some(data) => Blackjack::from_save(data, all_time),
            // The name entry comes with the screens; until then a new game is "Player".
            None => Blackjack::new("Player", all_time),
        };
        let playback = Playback::new(&rules);
        BlackjackGame {
            rules,
            texts,
            cards,
            furniture,
            playback,
            result_time: 0.0,
            save_error: None,
        }
    }

    /// Turns a key into an action; which one depends on what the rules are waiting for.
    fn key_pressed(&mut self, key: Key, engine: &mut Engine) {
        // While events are still playing, any key just shows the rest of them at once.
        if self.playback.is_running() {
            self.playback.finish(&self.rules, &self.texts);
            return;
        }
        // Upper case, so h and H are the same. Enter, Escape and Backspace have no letter;
        // they count as "any other key".
        let key = match key {
            Key::Char(c) => c.to_ascii_uppercase(),
            _ => ' ',
        };
        match self.rules.phase() {
            Phase::Betting => self.bet(key),
            Phase::MoveDownOffer { .. } => self.act(Action::MoveDown(key == 'Y')),
            Phase::Insurance { .. } => self.act(Action::Insurance(key == 'Y')),
            Phase::PlayerTurn { .. } => self.turn(key),
            Phase::RoundOver => self.act(Action::NextRound),
            Phase::GameOver if key == 'N' => self.act(Action::NewGame),
            Phase::GameOver => engine.close(),
        }
    }

    /// Plays the next events, goes on where the game needs no key, and shows the table.
    fn update(&mut self, seconds: f32, engine: &mut Engine) {
        self.playback.update(seconds, &self.rules, &self.texts);
        if !self.playback.is_running() {
            match self.rules.phase() {
                // The result stays for a moment, then the next round starts.
                Phase::RoundOver => {
                    self.result_time += seconds;
                    if self.result_time >= RESULT_TIME {
                        self.act(Action::NextRound);
                    }
                }
                // Not even enough chips for the smallest bet: all-in, there is no choice.
                Phase::Betting if self.rules.is_last_chance() => self.act(Action::LastChance),
                _ => {}
            }
        }
        self.show(engine);
    }
}

impl BlackjackGame {
    /// A key while the player bets: 1 to 5 picks a bet.
    fn bet(&mut self, key: char) {
        match key.to_digit(10) {
            Some(bet @ 1..=5) => self.act(Action::Bet(bet as usize)),
            _ => self.playback.say(self.texts.get("wrong-bet-key")),
        }
    }

    /// A key in the player's turn.
    fn turn(&mut self, key: char) {
        match key {
            'H' => self.act(Action::Hit),
            'S' => self.act(Action::Stand),
            'D' => self.act(Action::Double),
            'R' => self.act(Action::Surrender),
            'P' => self.act(Action::Split),
            _ => self.playback.say(self.texts.get("wrong-turn-key")),
        }
    }

    /// Sends an action to the rules, saves, and plays what happened. A refused action changes
    /// nothing; the player is told why.
    fn act(&mut self, action: Action) {
        match self.rules.apply(action) {
            Ok(events) => {
                // Saving comes first, so closing the window during the pauses loses nothing.
                self.save();
                self.result_time = 0.0;
                self.playback.play(events);
            }
            Err(error) => {
                let name = match error {
                    ActionError::NotEnoughChips => "not-enough-chips",
                    ActionError::CantDouble => "cant-double",
                    ActionError::CantSurrender => "cant-surrender",
                    ActionError::CantSplit => "cant-split",
                    // The keys only send actions that fit the phase, so these never come.
                    ActionError::WrongPhase | ActionError::Invalid => return,
                };
                self.playback.say(self.texts.get(name));
            }
        }
    }

    /// Writes the save file and the all-time statistics. If that fails the game goes on, but
    /// the player sees it.
    fn save(&mut self) {
        let result = save::store(&self.rules.save_data())
            .and_then(|()| save::store_all_time(self.rules.all_time_stats()));
        self.save_error = result.err().map(|error| {
            let values = [("error", error.to_string().into())];
            self.texts.with("save-failed", &values)
        });
        // Game over ends the saved game; the all-time statistics stay.
        if self.rules.phase() == Phase::GameOver {
            save::delete();
        }
    }

    /// Puts on the table what the player should see now: the furniture, every card and the texts.
    fn show(&self, engine: &mut Engine) {
        engine.objects.clear();
        engine.objects.extend_from_slice(&self.furniture);
        let shown = &self.playback.shown;
        // The dealer's cards; while the hole card is hidden, the second one lies face down.
        for (index, card) in shown.dealer.cards().iter().enumerate() {
            let face_up = !(index == 1 && shown.hole_hidden);
            let place = Mat4::from_translation(layout::dealer_card(index));
            engine
                .objects
                .extend(self.cards.objects(*card, place, face_up));
        }
        // The player's cards, hand by hand (there are more hands after a split).
        for (hand, shown_hand) in shown.hands.iter().enumerate() {
            for (index, card) in shown_hand.hand.cards().iter().enumerate() {
                let place = layout::player_card(shown.hands.len(), hand, index);
                let place = Mat4::from_translation(place);
                engine
                    .objects
                    .extend(self.cards.objects(*card, place, true));
            }
        }
        engine.labels = hud::labels(engine, &self.rules, &self.playback, &self.texts);
        engine
            .labels
            .extend(self.save_error.as_deref().map(hud::warning));
    }
}
