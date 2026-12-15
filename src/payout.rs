/// How a hand ended.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Outcome {
    Win,
    Blackjack,
    Push,
    Loss,
    Surrender,
}

/// Chips the player gets back. The bet was already taken when it was placed.
/// All divisions round down.
pub fn payout(outcome: Outcome, bet: u32) -> u32 {
    match outcome {
        Outcome::Win => bet * 2,
        Outcome::Blackjack => bet + bet * 3 / 2,
        Outcome::Push => bet,
        Outcome::Loss => 0,
        Outcome::Surrender => bet / 2,
    }
}

/// What insurance costs: half the bet, rounded down.
pub fn insurance_cost(bet: u32) -> u32 {
    bet / 2
}

/// Chips back for insurance when the dealer has Blackjack (it pays 2:1).
pub fn insurance_payout(insurance: u32) -> u32 {
    insurance * 3
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn insurance() {
        assert_eq!(insurance_cost(100), 50);
        assert_eq!(insurance_cost(15), 7);
        assert_eq!(insurance_payout(50), 150);
    }

    #[test]
    fn win_pays_double() {
        assert_eq!(payout(Outcome::Win, 100), 200);
    }

    #[test]
    fn blackjack_pays_3_to_2() {
        assert_eq!(payout(Outcome::Blackjack, 100), 250);
        assert_eq!(payout(Outcome::Blackjack, 20), 50);
    }

    #[test]
    fn blackjack_rounds_down() {
        // All-in with 15 chips: 15 * 3 / 2 = 22.5 → 22
        assert_eq!(payout(Outcome::Blackjack, 15), 37);
    }

    #[test]
    fn push_loss_surrender() {
        assert_eq!(payout(Outcome::Push, 100), 100);
        assert_eq!(payout(Outcome::Loss, 100), 0);
        assert_eq!(payout(Outcome::Surrender, 100), 50);
        assert_eq!(payout(Outcome::Surrender, 15), 7);
    }
}
