use super::store;
use ksni::blocking::TrayMethods;
use ksni::menu::{CheckmarkItem, MenuItem, StandardItem, SubMenu};
use ksni::{Icon, ToolTip, Tray};
use pc_weather::icon::{self, Face};
use pc_weather::menu::{self, Abilities, Act, Item};
use pc_weather::shared::{Shared, Status};
use std::sync::Arc;
use std::time::Duration;

const SIZES: [i32; 3] = [22, 32, 64];
const REFRESH_EVERY: Duration = Duration::from_millis(500);

struct WeatherTray {
    shared: Arc<Shared>,
    shown: Status,
}

pub fn show(shared: Arc<Shared>) {
    std::thread::spawn(move || {
        let mut shown = shared.status();
        let tray = WeatherTray { shared: shared.clone(), shown: shown.clone() };
        let handle = match tray.assume_sni_available(true).spawn() {
            Ok(handle) => handle,
            Err(_) => {
                eprintln!("No tray found for the weather icon. You can still use commands: pc-weather help");
                return;
            }
        };
        while !handle.is_closed() {
            std::thread::sleep(REFRESH_EVERY);
            let now = shared.status();
            if now != shown {
                shown = now.clone();
                handle.update(|tray| tray.shown = now);
            }
        }
    });
}

impl WeatherTray {
    fn act(&self, act: &Act) {
        match act {
            Act::Give(order) => self.shared.give(order.clone()),
            Act::StartAtLogin(wanted) => store::set_starts_at_login(*wanted),
        }
    }

    fn headline(&self) -> String {
        if self.shown.is_paused {
            "Paused".into()
        } else {
            self.shown.headline.clone()
        }
    }
}

impl Tray for WeatherTray {
    const MENU_ON_ACTIVATE: bool = true;

    fn id(&self) -> String {
        "pc-weather".into()
    }

    fn title(&self) -> String {
        "PC Weather".into()
    }

    fn icon_pixmap(&self) -> Vec<Icon> {
        let face = Face::of(&self.shown);
        SIZES.map(|size| Icon { width: size, height: size, data: straight(&icon::picture(face, size).pixels) }).into()
    }

    fn tool_tip(&self) -> ToolTip {
        ToolTip { title: "PC Weather".into(), description: plain_markup(&self.headline()), ..Default::default() }
    }

    fn menu(&self) -> Vec<MenuItem<Self>> {
        let abilities = Abilities { can_hide_from_sharing: false, starts_at_login: store::starts_at_login() };
        translate(menu::build(&self.shown, &abilities))
    }
}

fn translate(items: Vec<Item>) -> Vec<MenuItem<WeatherTray>> {
    let one = |item| match item {
        Item::Title(text) => {
            StandardItem { label: text.replace('_', "__"), enabled: false, ..Default::default() }.into()
        }
        Item::Line => MenuItem::Separator,
        Item::Group { text, items } => {
            SubMenu { label: text.into(), submenu: translate(items), ..Default::default() }.into()
        }
        Item::Button { text, tick, act } => {
            let activate = Box::new(move |tray: &mut WeatherTray| tray.act(&act));
            match tick {
                Some(checked) => CheckmarkItem { label: text.into(), checked, activate, ..Default::default() }.into(),
                None => StandardItem { label: text.into(), activate, ..Default::default() }.into(),
            }
        }
    };
    items.into_iter().map(one).collect()
}

fn plain_markup(text: &str) -> String {
    text.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;")
}

fn straight(premultiplied: &[u32]) -> Vec<u8> {
    let undo = |pixel: &u32| {
        let [alpha, red, green, blue] = pixel.to_be_bytes();
        let full = |level: u8| (level as u32 * 255 / (alpha as u32).max(1)).min(255) as u8;
        [alpha, full(red), full(green), full(blue)]
    };
    premultiplied.iter().flat_map(undo).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn icon_colours_come_out_whole() {
        assert_eq!(straight(&[0x80402000, 0, 0xffffc83d]), [128, 127, 63, 0, 0, 0, 0, 0, 255, 255, 200, 61]);
    }
}
