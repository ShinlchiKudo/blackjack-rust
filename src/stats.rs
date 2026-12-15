//! Statistics: what the player did and how it went. The rules keep two sets,
//! "this game" (reset at game over or a new game) and "all time" (never reset).

use std::cmp::Ordering;

use serde::{Deserialize, Serialize};

/// All counters. A round counts by its net result: all hands and insurance together.
/// `#[serde(default)]`: counters added in a later version start at 0 in older files.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Stats {
    pub rounds: u32,
    /// Rounds with more chips back than bet.
    pub wins: u32,
    /// Rounds with fewer chips back than bet.
    pub losses: u32,
    /// Rounds with exactly the bet back.
    pub pushes: u32,
    /// Most chips won in one round (net).
    pub biggest_win: u32,
    /// Most chips lost in one round (net).
    pub biggest_loss: u32,
    pub most_chips: u32,
    /// Won rounds in a row right now; a push doesn't end it, a loss does.
    pub current_streak: u32,
    pub longest_streak: u32,
    pub blackjacks: u32,
    pub doubles: u32,
    pub doubles_won: u32,
    pub splits: u32,
    pub surrenders: u32,
    pub insurances: u32,
    pub highest_table: u32,
}

impl Stats {
    /// Counters for a fresh game that starts with `chips` at `highest_table`.
    pub fn starting(chips: u32, highest_table: u32) -> Stats {
        Stats {
            most_chips: chips,
            highest_table,
            ..Stats::default()
        }
    }

    /// One finished round; `net` = chips after the round minus chips before the bet.
    pub fn record_round(&mut self, net: i64) {
        self.rounds += 1;
        match net.cmp(&0) {
            Ordering::Greater => {
                self.wins += 1;
                self.current_streak += 1;
                self.longest_streak = self.longest_streak.max(self.current_streak);
                self.biggest_win = self.biggest_win.max(net as u32);
            }
            Ordering::Less => {
                self.losses += 1;
                self.current_streak = 0;
                self.biggest_loss = self.biggest_loss.max((-net) as u32);
            }
            // A push doesn't end a win streak.
            Ordering::Equal => self.pushes += 1,
        }
    }

    pub fn note_chips(&mut self, chips: u32) {
        self.most_chips = self.most_chips.max(chips);
    }

    pub fn note_table(&mut self, table: u32) {
        self.highest_table = self.highest_table.max(table);
    }

    /// Won rounds in percent of all rounds, rounded down; None before the first round.
    pub fn win_rate(&self) -> Option<u32> {
        (self.rounds > 0).then(|| self.wins * 100 / self.rounds)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wins_losses_and_pushes() {
        let mut s = Stats::default();
        s.record_round(100);
        s.record_round(-40);
        s.record_round(0);
        assert_eq!((s.rounds, s.wins, s.losses, s.pushes), (3, 1, 1, 1));
        assert_eq!((s.biggest_win, s.biggest_loss), (100, 40));
    }

    #[test]
    fn a_push_pauses_the_streak_and_a_loss_ends_it() {
        let mut s = Stats::default();
        s.record_round(20);
        s.record_round(20);
        s.record_round(0); // push: streak stays at 2
        s.record_round(20);
        assert_eq!((s.current_streak, s.longest_streak), (3, 3));
        s.record_round(-20);
        assert_eq!((s.current_streak, s.longest_streak), (0, 3));
    }

    #[test]
    fn win_rate_rounds_down() {
        let mut s = Stats::default();
        assert_eq!(s.win_rate(), None);
        s.record_round(10);
        s.record_round(-10);
        s.record_round(-10);
        assert_eq!(s.win_rate(), Some(33));
    }

    #[test]
    fn most_chips_and_highest_table_only_go_up() {
        let mut s = Stats::starting(1000, 1);
        s.note_chips(2500);
        s.note_chips(300);
        s.note_table(3);
        s.note_table(2);
        assert_eq!((s.most_chips, s.highest_table), (2500, 3));
    }
}
