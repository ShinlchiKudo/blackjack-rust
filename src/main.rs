mod card;
mod shoe;

use shoe::Shoe;

fn main() {
    let mut shoe = Shoe::new();
    println!("Cards in the shoe: {}", shoe.cards_left());

    for _ in 0..5 {
        let card = shoe.draw();
        println!("{} ({})", card, card.rank.value());
    }

    println!("Cards left: {}", shoe.cards_left());
}
