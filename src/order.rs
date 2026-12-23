use crate::forecast::Weather;
use crate::settings::Settings;

#[derive(Clone, Debug, PartialEq)]
pub enum Order {
    Follow,
    Choose(Weather),
    Tour,
    Pause,
    Resume,
    Change(Settings),
    Quit,
}

const WORDS: [(&str, Order); 5] = [
    ("auto", Order::Follow),
    ("tour", Order::Tour),
    ("pause", Order::Pause),
    ("resume", Order::Resume),
    ("quit", Order::Quit),
];

const HELP: &str = "PC Weather gives your desktop weather based on how your PC is doing.

pc-weather            start, following your PC
pc-weather tour       show every kind of weather
pc-weather storm      pick one: sun, wind, fog, rain, storm or snow
pc-weather auto       follow the PC again
pc-weather pause      hide the weather
pc-weather resume     bring it back
pc-weather quit       close it

If PC Weather is already running, the running copy does it.";

pub fn help() -> String {
    format!("PC Weather {}\n\n{HELP}", env!("CARGO_PKG_VERSION"))
}

pub fn asks_for_help(word: &str) -> bool {
    ["help", "version"].contains(&word.trim_start_matches('-')) || ["-h", "-V"].contains(&word)
}

impl Order {
    pub fn from_word(word: &str) -> Option<Order> {
        let named = WORDS.into_iter().find(|(name, _)| name.eq_ignore_ascii_case(word));
        named.map(|(_, order)| order).or_else(|| Weather::from_name(word).map(Order::Choose))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_word_in_the_help_works() {
        for line in HELP.lines().filter_map(|line| line.strip_prefix("pc-weather ")) {
            let word = line.split_whitespace().next().unwrap();
            assert!(word == "start," || Order::from_word(word).is_some(), "{word}");
        }
        assert_eq!(Order::from_word("SNOW"), Some(Order::Choose(Weather::Snow)));
        assert_eq!(Order::from_word("hail"), None);
    }
}
