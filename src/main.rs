mod card;
mod shoe;

use shoe::Shoe;

fn main() {
    let mut shoe = Shoe::new();
    println!("Cards in the shoe: {}", shoe.cards_left());

    // Play fake "rounds" of 5 cards until the cut card is reached.
    let mut rounds = 0;
    while !shoe.needs_reshuffle() {
        let round: Vec<_> = (0..5).map(|_| shoe.draw()).collect();
        shoe.discard(round);
        rounds += 1;
    }

    println!(
        "After {} rounds: {} cards left, {} on the discard pile",
        rounds,
        shoe.cards_left(),
        shoe.discarded()
    );

    println!("Cut card reached, shuffling the shoe…");
    shoe.reshuffle();
    println!(
        "Cards in the shoe: {}, on the discard pile: {}",
        shoe.cards_left(),
        shoe.discarded()
    );
}
