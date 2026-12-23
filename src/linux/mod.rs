mod desktop;
mod display;
mod frames;
mod overlay;
mod phone;
mod processes;
mod sensors;
mod store;
mod tray;

use desktop::Desktop;
use display::Display;
use pc_weather::order::{asks_for_help, help, Order};
use pc_weather::runner;
use pc_weather::shared::Shared;
use std::io::Write;
use std::rc::Rc;
use std::sync::Arc;

pub fn run() {
    let word = std::env::args().nth(1);
    let order = word.as_deref().and_then(Order::from_word);
    if let Some(word) = word.as_deref().filter(|_| order.is_none()) {
        if asks_for_help(word) {
            writeln!(std::io::stdout(), "{}", help()).ok();
            return;
        }
        eprintln!("PC Weather does not know \"{word}\".\n\n{}", help());
        std::process::exit(2);
    }
    let Some(phone) = phone::pick_up() else {
        if !phone::pass_on(word.as_deref()) {
            eprintln!("PC Weather is already running, but it did not answer.");
            std::process::exit(1);
        }
        return;
    };
    if order == Some(Order::Quit) {
        return;
    }
    let display = match Display::open() {
        Ok(display) => Rc::new(display),
        Err(trouble) => {
            eprintln!("PC Weather needs an X11 desktop: {trouble}");
            std::process::exit(1);
        }
    };
    if std::env::var("XDG_SESSION_TYPE").is_ok_and(|kind| kind == "wayland") {
        eprintln!("This is a Wayland session. PC Weather is made for X11, so some weather may be missing.");
    }

    let shared = Arc::new(Shared::new(store::load(), order));
    phone::listen(phone, shared.clone());
    tray::show(shared.clone());
    runner::run(&mut Desktop::new(display), &shared);
}
