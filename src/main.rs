mod card;
mod game;
mod hand;
mod input;
mod payout;
mod shoe;
mod table;

use game::Game;

fn main() {
    Game::new().run();
}
