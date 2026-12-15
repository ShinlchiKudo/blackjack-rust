//! The 10 tables: fixed bets per table, and a new table opens with every 1000 chips.

/// Number of tables.
pub const COUNT: u32 = 10;
/// Table 1's bets; table N has N times these.
const BASE_BETS: [u32; 5] = [20, 40, 100, 200, 300];
/// Table N opens at N times this many chips.
const OPEN_STEP: u32 = 1000;

/// The 5 bets of a table, picked with the keys 1 to 5.
pub fn bets(table: u32) -> [u32; 5] {
    BASE_BETS.map(|bet| bet * table)
}

pub fn smallest_bet(table: u32) -> u32 {
    BASE_BETS[0] * table
}

/// The highest table these chips open. Table 1 is always open, table 10 is the highest.
pub fn opened_by(chips: u32) -> u32 {
    (chips / OPEN_STEP).clamp(1, COUNT)
}

/// The highest opened table whose smallest bet the player can pay (None below 20 chips).
pub fn best_payable(highest_open: u32, chips: u32) -> Option<u32> {
    (1..=highest_open).rev().find(|&table| smallest_bet(table) <= chips)
}

/// The key for a table in the table choice: 1 to 9, and 0 for table 10.
pub fn key(table: u32) -> char {
    if table == 10 {
        '0'
    } else {
        char::from_digit(table, 10).expect("Tables 1 to 9 have one digit")
    }
}

/// The table a key stands for (0 = table 10), or None for any other key.
pub fn from_key(key: char) -> Option<u32> {
    match key.to_digit(10)? {
        0 => Some(10),
        n => Some(n),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bets_per_table() {
        assert_eq!(bets(1), [20, 40, 100, 200, 300]);
        assert_eq!(bets(3), [60, 120, 300, 600, 900]);
        assert_eq!(bets(10), [200, 400, 1000, 2000, 3000]);
        assert_eq!(smallest_bet(7), 140);
    }

    #[test]
    fn tables_open_with_every_1000_chips() {
        assert_eq!(opened_by(0), 1);
        assert_eq!(opened_by(1999), 1);
        assert_eq!(opened_by(2000), 2);
        assert_eq!(opened_by(9999), 9);
        assert_eq!(opened_by(10_000), 10);
        assert_eq!(opened_by(50_000), 10);
    }

    #[test]
    fn best_payable_table() {
        assert_eq!(best_payable(5, 250), Some(5));
        assert_eq!(best_payable(5, 99), Some(4));
        assert_eq!(best_payable(5, 50), Some(2));
        assert_eq!(best_payable(5, 20), Some(1));
        assert_eq!(best_payable(5, 19), None);
    }

    #[test]
    fn keys() {
        assert_eq!(key(1), '1');
        assert_eq!(key(10), '0');
        assert_eq!(from_key('0'), Some(10));
        assert_eq!(from_key('T'), None);
        for table in 1..=10 {
            assert_eq!(from_key(key(table)), Some(table));
        }
    }
}
