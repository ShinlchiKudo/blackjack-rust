//! A fixed comparison scene. No game is created and no save files are opened.

use blackjack::card::{Card, Rank, Suit};
use blackjack::table;
use loadoutlab_engine::glam::{Mat4, Vec2};
use loadoutlab_engine::{Anchor, Engine, FontId, Game, Key, Label};

use crate::chip_tray::{ChipTray, Rows};
use crate::dealing_shoe::{DealingShoe, Stock};
use crate::furniture;
use crate::keys::Keys;
use crate::light;
use crate::settings::Language;
use crate::texts::Texts;
use crate::{Cards, Chips, FONT, assets, layout};

pub(super) struct Preview {
    chips: Chips,
    texts: Texts,
    table: u32,
    fixed_objects: usize,
}

impl Preview {
    fn show(&mut self, engine: &mut Engine, table: u32) {
        self.table = table;
        engine.objects.truncate(self.fixed_objects);
        self.chips.draw(engine, table::bets(table));
        engine.labels = vec![Label {
            text: self.texts.with("chip-preview", &[("table", table.into())]),
            position: Vec2::new(960.0, 58.0),
            anchor: Anchor::Center,
            size: 32.0,
            font: FontId::default(),
            color: [1.0; 4],
            plate: [0.0, 0.0, 0.0, 0.7],
        }];
    }
}

impl Game for Preview {
    fn start(engine: &mut Engine) -> Self {
        engine.set_camera(layout::CAMERA_EYE, layout::CAMERA_TARGET);
        engine.set_light(light::CASINO_LAMP);
        engine.load_font(assets::path(FONT)).expect("preview font");
        let texts = Texts::load(Language::English, &Keys::default());
        let cards = Cards::load(engine);
        let wood = furniture::wood(engine);
        engine.objects = layout::furniture(engine, wood);
        let stock = Stock {
            left: 200,
            cut: 78,
            used: 112,
        };
        let shoe = DealingShoe::load(engine, wood).objects(&cards, stock, None);
        engine.objects.extend(shoe);
        let chips = Chips::load(engine);
        let tray = ChipTray::load(engine, wood, &chips).objects(&chips, &Rows::new());
        engine.objects.extend(tray);
        for (rank, suit, position) in [
            (Rank::Ten, Suit::Hearts, layout::dealer_card(0)),
            (Rank::King, Suit::Spades, layout::dealer_card(1)),
            (Rank::Ace, Suit::Clubs, layout::player_card(1, 0, 0)),
            (Rank::Queen, Suit::Diamonds, layout::player_card(1, 0, 1)),
        ] {
            let place = Mat4::from_translation(position);
            engine
                .objects
                .extend(cards.objects(Card { rank, suit }, place, None));
        }
        let mut preview = Self {
            chips,
            texts,
            table: table::COUNT,
            fixed_objects: engine.objects.len(),
        };
        preview.show(engine, table::COUNT);
        preview
    }

    fn update(&mut self, _seconds: f32, _engine: &mut Engine) {}

    fn key_pressed(&mut self, key: Key, engine: &mut Engine) {
        match key {
            Key::ArrowLeft | Key::ArrowRight => {
                let next = if self.table == 1 { table::COUNT } else { 1 };
                self.show(engine, next);
            }
            Key::Escape => engine.close(),
            _ => {}
        }
    }
}
