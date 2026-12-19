//! The graphic version of Blackjack on the Loadout Lab Engine. The rules live in the
//! library (`src/lib.rs`); this program shows them on the table.

mod cards;
mod layout;

use blackjack::rules::{Action, Blackjack};
use blackjack::save;
use loadoutlab_engine::{Engine, Game, Key, Object};

use cards::Cards;

fn main() {
    loadoutlab_engine::run::<BlackjackGame>("Blackjack");
}

/// The graphic game: the rules and everything needed to show them.
struct BlackjackGame {
    /// The whole game: chips, tables, cards and what it waits for (the `blackjack` library).
    rules: Blackjack,
    /// The card images and the shape of a card.
    cards: Cards,
    /// The table top, the shoe and the discard pile; they never move.
    furniture: Vec<Object>,
}

impl Game for BlackjackGame {
    /// Sets the camera, loads the card images and continues the saved game.
    fn start(engine: &mut Engine) -> Self {
        engine.set_camera(layout::CAMERA_EYE, layout::CAMERA_TARGET);
        let cards = Cards::load(engine);
        let furniture = layout::furniture(engine, &cards);
        // The same save as the console version. For now it is only read, never written:
        // saving comes with whole rounds.
        let all_time = save::load_all_time();
        let rules = match save::load() {
            Some(data) => Blackjack::from_save(data, all_time),
            // The name entry comes with the screens; until then a new game is "Player".
            None => Blackjack::new("Player", all_time),
        };
        let game = BlackjackGame {
            rules,
            cards,
            furniture,
        };
        game.show(engine);
        game
    }

    /// Keys 1 to 5 place a bet; the other keys come later.
    fn key_pressed(&mut self, key: Key, engine: &mut Engine) {
        // A refused action changes nothing, for example a bet that costs too many chips.
        if let Key::Char(c) = key
            && let Some(bet @ 1..=5) = c.to_digit(10)
            && self.rules.apply(Action::Bet(bet as usize)).is_ok()
        {
            self.show(engine);
        }
    }
}

impl BlackjackGame {
    /// Puts on the table what the rules say lies there: the furniture, then every card.
    fn show(&self, engine: &mut Engine) {
        engine.objects.clear();
        engine.objects.extend_from_slice(&self.furniture);
        // The dealer's cards; while the hole card is hidden, the second one lies face down.
        for (index, card) in self.rules.dealer().cards().iter().enumerate() {
            let face_up = !(index == 1 && self.rules.dealer_hole_hidden());
            let place = layout::dealer_card(index);
            engine
                .objects
                .extend(self.cards.objects(*card, place, face_up));
        }
        // The player's cards, hand by hand (there are more hands after a split).
        for (hand, player_hand) in self.rules.hands().iter().enumerate() {
            for (index, card) in player_hand.hand.cards().iter().enumerate() {
                let place = layout::player_card(hand, index);
                engine
                    .objects
                    .extend(self.cards.objects(*card, place, true));
            }
        }
    }
}
