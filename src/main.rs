mod card;
mod game;
mod hand;
mod input;
mod payout;
mod shoe;

use game::Game;

fn main() {
    Game::new().run();
}
