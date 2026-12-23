use crate::forecast::Weather;
use crate::order::Order;
use crate::settings::{Amount, Settings};
use crate::shared::Status;

#[derive(Clone, Debug, PartialEq)]
pub enum Act {
    Give(Order),
    StartAtLogin(bool),
}

#[derive(Clone, Debug, PartialEq)]
pub enum Item {
    Title(String),
    Line,
    Button { text: &'static str, is_ticked: bool, act: Act },
    Group { text: &'static str, items: Vec<Item> },
}

pub struct Abilities {
    pub can_hide_from_sharing: bool,
    pub starts_at_login: bool,
}

fn button(text: &'static str, is_ticked: bool, order: Order) -> Item {
    Item::Button { text, is_ticked, act: Act::Give(order) }
}

pub fn build(status: &Status, abilities: &Abilities) -> Vec<Item> {
    let settings = &status.settings;
    let change = |text, is_ticked, edit: fn(&mut Settings)| {
        let mut changed = settings.clone();
        edit(&mut changed);
        button(text, is_ticked, Order::Change(changed))
    };
    let weathers = Weather::ALL.map(|weather| {
        let is_ticked = status.chosen == Some(weather);
        button(weather.name(), is_ticked, Order::Choose(weather))
    });
    let amounts = Amount::ALL.map(|amount| {
        let changed = Settings { amount, ..settings.clone() };
        button(amount.name(), settings.amount == amount, Order::Change(changed))
    });

    let mut items = vec![
        Item::Title(if status.is_paused { "Paused".into() } else { status.headline.clone() }),
        Item::Line,
        button("Follow my PC", status.chosen.is_none(), Order::Follow),
        Item::Group { text: "Pick a weather", items: weathers.into() },
        button("Show me around", false, Order::Tour),
        Item::Line,
        Item::Group { text: "How much", items: amounts.into() },
        change("Take breaks", !settings.never_rests, |settings| settings.never_rests = !settings.never_rests),
        change("Say why", settings.says_why, |settings| settings.says_why = !settings.says_why),
    ];
    if abilities.can_hide_from_sharing {
        items.push(change("Hide from screen sharing", settings.hides_from_sharing, |settings| {
            settings.hides_from_sharing = !settings.hides_from_sharing
        }));
    }
    let toggle_start = Act::StartAtLogin(!abilities.starts_at_login);
    items.extend([
        Item::Button { text: "Start when I sign in", is_ticked: abilities.starts_at_login, act: toggle_start },
        Item::Line,
        button("Pause", status.is_paused, if status.is_paused { Order::Resume } else { Order::Pause }),
        button("Quit", false, Order::Quit),
    ]);
    items
}

#[cfg(test)]
mod tests {
    use super::*;

    fn act_of(items: &[Item], wanted: &str) -> Option<(bool, Act)> {
        items.iter().find_map(|item| match item {
            Item::Button { text, is_ticked, act } if *text == wanted => Some((*is_ticked, act.clone())),
            Item::Group { items, .. } => act_of(items, wanted),
            _ => None,
        })
    }

    #[test]
    fn buttons_show_and_flip_what_is_set() {
        let mut status = Status::new(Settings::default());
        status.is_paused = true;
        let items = build(&status, &Abilities { can_hide_from_sharing: false, starts_at_login: true });
        assert_eq!(items[0], Item::Title("Paused".into()));
        assert_eq!(act_of(&items, "Pause"), Some((true, Act::Give(Order::Resume))));
        assert_eq!(act_of(&items, "Start when I sign in"), Some((true, Act::StartAtLogin(false))));
        assert_eq!(act_of(&items, "Hide from screen sharing"), None);
        let heavy = Settings { amount: Amount::Heavy, ..Default::default() };
        assert_eq!(act_of(&items, "Heavy"), Some((false, Act::Give(Order::Change(heavy)))));
        let quiet = Settings { says_why: false, ..Default::default() };
        assert_eq!(act_of(&items, "Say why"), Some((true, Act::Give(Order::Change(quiet)))));
    }
}
