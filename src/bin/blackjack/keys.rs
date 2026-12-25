//! The keys at the table the player can change in the settings.

/// Something at the table that has a key of its own.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Command {
    Hit,
    Stand,
    Double,
    Surrender,
    Split,
    AllIn,
    Tables,
    Statistics,
    Quit,
}

impl Command {
    /// All of them, in the order of the page with the keys.
    pub const ALL: [Command; 9] = [
        Command::Hit,
        Command::Stand,
        Command::Double,
        Command::Surrender,
        Command::Split,
        Command::AllIn,
        Command::Tables,
        Command::Statistics,
        Command::Quit,
    ];

    /// Its name in the settings file. With `key-` in front it is also the name of its letter
    /// in the texts, and with `name-` the name of its text on the page with the keys.
    pub fn name(self) -> &'static str {
        match self {
            Command::Hit => "hit",
            Command::Stand => "stand",
            Command::Double => "double",
            Command::Surrender => "surrender",
            Command::Split => "split",
            Command::AllIn => "all-in",
            Command::Tables => "tables",
            Command::Statistics => "statistics",
            Command::Quit => "quit",
        }
    }
}

/// The letter that says yes to a question.
pub const YES: char = 'Y';

/// The letters for yes and no: they always answer a question, so no command can have them.
const ANSWERS: [char; 2] = [YES, 'N'];

/// The letter of every command. No letter is there twice.
#[derive(Debug, Clone, PartialEq)]
pub struct Keys {
    /// In the order of `Command::ALL`.
    letters: [char; Command::ALL.len()],
}

impl Default for Keys {
    fn default() -> Self {
        Self {
            letters: ['H', 'S', 'D', 'R', 'P', 'A', 'T', 'I', 'Q'],
        }
    }
}

impl Keys {
    /// The letter of this command.
    pub fn letter(&self, command: Command) -> char {
        self.letters[command as usize]
    }

    /// The command with this (upper-case) letter.
    pub fn command(&self, letter: char) -> Option<Command> {
        let index = self.letters.iter().position(|&own| own == letter)?;
        Some(Command::ALL[index])
    }

    /// Gives the command another letter. If a different command has it already, the two swap,
    /// so every command always has one. False when the letter can't be used.
    pub fn set(&mut self, command: Command, letter: char) -> bool {
        let letter = upper_case(letter);
        if !is_usable(letter) {
            return false;
        }
        if let Some(other) = self.command(letter) {
            self.letters[other as usize] = self.letter(command);
        }
        self.letters[command as usize] = letter;
        true
    }
}

/// True for the letters a command can have: those the font can show, without the answers.
fn is_usable(letter: char) -> bool {
    !ANSWERS.contains(&letter) && (letter.is_ascii_uppercase() || "ÄÖÜ".contains(letter))
}

/// A letter in upper case, so h and H are the same key. Everything else stays as it is.
pub fn upper_case(c: char) -> char {
    let mut upper = c.to_uppercase();
    match (upper.next(), upper.next()) {
        (Some(letter), None) => letter,
        // ß would become two letters.
        _ => c,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_taken_letter_swaps_so_every_command_keeps_one() {
        let mut keys = Keys::default();
        assert!(keys.set(Command::Hit, 's'));
        assert_eq!(keys.letter(Command::Hit), 'S');
        assert_eq!(keys.letter(Command::Stand), 'H');
        assert_eq!(keys.command('S'), Some(Command::Hit));
        // The same letter again changes nothing, and back again is the default.
        assert!(keys.set(Command::Hit, 'S'));
        assert!(keys.set(Command::Stand, 'S'));
        assert_eq!(keys, Keys::default());
    }

    #[test]
    fn a_free_letter_leaves_the_others_alone() {
        let mut keys = Keys::default();
        assert!(keys.set(Command::Double, 'ö'));
        assert_eq!(keys.letter(Command::Double), 'Ö');
        assert_eq!(keys.command('D'), None);
        for command in Command::ALL {
            assert_eq!(keys.command(keys.letter(command)), Some(command));
        }
    }

    #[test]
    fn digits_signs_and_the_answers_cannot_be_used() {
        let mut keys = Keys::default();
        for letter in ['y', 'Y', 'n', '1', ' ', '+', 'ß', 'Ж'] {
            assert!(!keys.set(Command::Hit, letter));
        }
        assert_eq!(keys, Keys::default());
        for (index, command) in Command::ALL.into_iter().enumerate() {
            assert_eq!(command as usize, index);
        }
    }
}
