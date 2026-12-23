#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Amount {
    Light,
    Normal,
    Heavy,
}

impl Amount {
    pub const ALL: [Amount; 3] = [Amount::Light, Amount::Normal, Amount::Heavy];

    pub fn name(self) -> &'static str {
        match self {
            Amount::Light => "Light",
            Amount::Normal => "Normal",
            Amount::Heavy => "Heavy",
        }
    }

    pub fn factor(self) -> f32 {
        match self {
            Amount::Light => 0.5,
            Amount::Normal => 1.0,
            Amount::Heavy => 1.8,
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Settings {
    pub amount: Amount,
    pub never_rests: bool,
    pub says_why: bool,
    pub hides_from_sharing: bool,
    pub has_seen_tour: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            amount: Amount::Normal,
            never_rests: false,
            says_why: true,
            hides_from_sharing: false,
            has_seen_tour: false,
        }
    }
}

impl Settings {
    pub fn from_text(text: &str) -> Self {
        let mut settings = Self::default();
        for (key, value) in text.lines().filter_map(|line| line.split_once('=')) {
            let (key, value) = (key.trim(), value.trim());
            let switch = match key {
                "never_rests" => &mut settings.never_rests,
                "says_why" => &mut settings.says_why,
                "hides_from_sharing" => &mut settings.hides_from_sharing,
                "has_seen_tour" => &mut settings.has_seen_tour,
                "amount" => {
                    let named = Amount::ALL.into_iter().find(|amount| amount.name().eq_ignore_ascii_case(value));
                    settings.amount = named.unwrap_or(settings.amount);
                    continue;
                }
                _ => continue,
            };
            *switch = match value {
                "yes" => true,
                "no" => false,
                _ => *switch,
            };
        }
        settings
    }

    pub fn to_text(&self) -> String {
        let word = |yes: bool| if yes { "yes" } else { "no" };
        format!(
            "amount = {}\nnever_rests = {}\nsays_why = {}\nhides_from_sharing = {}\nhas_seen_tour = {}\n",
            self.amount.name().to_lowercase(),
            word(self.never_rests),
            word(self.says_why),
            word(self.hides_from_sharing),
            word(self.has_seen_tour),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn settings_survive_a_round_trip() {
        let settings = Settings {
            amount: Amount::Heavy,
            never_rests: true,
            says_why: false,
            hides_from_sharing: true,
            has_seen_tour: true,
        };
        assert_eq!(Settings::from_text(&settings.to_text()), settings);
    }

    #[test]
    fn broken_settings_fall_back_to_the_defaults() {
        let text = "amount = enormous\nsays_why = perhaps\nnonsense\n= =\nfuture_thing = yes\n";
        assert_eq!(Settings::from_text(text), Settings::default());
    }
}
