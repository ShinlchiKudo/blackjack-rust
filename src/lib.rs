//! Blackjack as a library: the rules and everything they need, without any
//! screen or keyboard code. The console version (`src/bin/blackjack-console`)
//! and the graphic version (`src/bin/blackjack`) both use it.

pub mod card;
pub mod hand;
pub mod payout;
pub mod rules;
pub mod save;
pub mod shoe;
pub mod stats;
pub mod table;
