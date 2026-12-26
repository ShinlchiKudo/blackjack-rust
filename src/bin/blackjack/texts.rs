//! Everything the game says: in the player's language, and with the player's keys.

use loadoutlab_engine::TextValue;

use crate::assets;
use crate::keys::{Command, Keys};
use crate::settings::Language;

/// The texts of one language. Every text can name the keys of the player, for example
/// `{ $key-hit }`; so "Press H, S or D" is always right, whatever the keys are.
pub struct Texts {
    /// The language file.
    file: loadoutlab_engine::Texts,
    /// The name of every key in the texts, and its letter.
    keys: [(String, String); Command::ALL.len()],
}

impl Texts {
    /// Loads the texts from the `assets` folder.
    pub fn load(language: Language, keys: &Keys) -> Texts {
        let name = format!("lang/{}.ftl", language.code());
        let file = loadoutlab_engine::Texts::load(assets::path(&name))
            .unwrap_or_else(|error| panic!("could not load {name}: {error}"));
        let keys = Command::ALL.map(|command| {
            let name = format!("key-{}", command.name());
            (name, keys.letter(command).to_string())
        });
        Texts { file, keys }
    }

    /// The text with this name.
    pub fn get(&self, name: &str) -> String {
        self.with(name, &[])
    }

    /// The text with this name and its values.
    pub fn with(&self, name: &str, values: &[(&str, TextValue)]) -> String {
        let mut all = values.to_vec();
        for (name, letter) in &self.keys {
            all.push((name, letter.as_str().into()));
        }
        self.file.with(name, &all)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The names of all messages in a language file, and the values each of them uses.
    fn messages(language: Language) -> Vec<(String, Vec<String>)> {
        let path = assets::path(&format!("lang/{}.ftl", language.code()));
        let mut messages: Vec<(String, Vec<String>)> = Vec::new();
        for line in std::fs::read_to_string(path).unwrap().lines() {
            if line.starts_with('#') {
                continue;
            }
            if line.starts_with(|c: char| c.is_ascii_lowercase()) {
                let name = line.split_once(" =").unwrap().0;
                messages.push((name.to_string(), Vec::new()));
            }
            // Without the bracket a `$` is the sign for dollars.
            for value in line.split("{ $").skip(1) {
                let end = value.find([' ', '}']).unwrap();
                let values = &mut messages.last_mut().unwrap().1;
                if !values.contains(&value[..end].to_string()) {
                    values.push(value[..end].to_string());
                }
            }
        }
        for (_, values) in &mut messages {
            values.sort();
        }
        messages
    }

    #[test]
    fn both_languages_have_the_same_texts_with_the_same_values() {
        let (english, german) = (messages(Language::English), messages(Language::German));
        assert!(english.len() > 80);
        assert_eq!(english, german);
    }

    #[test]
    fn no_button_shows_its_key() {
        for language in [Language::English, Language::German] {
            let texts = Texts::load(language, &Keys::default());
            let names = messages(language).into_iter().map(|(name, _)| name);
            let buttons: Vec<String> = names.filter(|name| name.starts_with("key-")).collect();
            assert!(buttons.len() > 10);
            for name in buttons {
                assert!(!texts.get(&name).contains('('), "{name}");
            }
        }
    }

    #[test]
    fn a_text_names_the_key_of_the_player() {
        let mut keys = Keys::default();
        keys.set(Command::Hit, 'x');
        for language in [Language::English, Language::German] {
            let texts = Texts::load(language, &keys);
            let wrong_key = texts.get("wrong-turn-key");
            assert!(wrong_key.contains("X, S, D, R") && !wrong_key.contains('$'));
        }
    }
}
