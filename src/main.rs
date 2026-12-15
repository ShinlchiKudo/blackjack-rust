mod card;
mod hand;
mod shoe;

use hand::Hand;
use shoe::Shoe;

fn main() {
    let mut shoe = Shoe::new();
    let mut player = Hand::new();
    let mut dealer = Hand::new();

    // Deal order: player, dealer, player, dealer.
    for _ in 0..2 {
        player.add(shoe.draw());
        dealer.add(shoe.draw());
    }

    println!("Your hand: {}", player);
    println!("Dealer hand: {}", dealer.first_card_text());

    if player.is_blackjack() {
        println!("BlackJack!");
    }

    println!("(Full dealer hand: {})", dealer);

    shoe.discard(player.take_cards());
    shoe.discard(dealer.take_cards());
    println!(
        "Cards left: {}, on the discard pile: {}",
        shoe.cards_left(),
        shoe.discarded()
    );
}
