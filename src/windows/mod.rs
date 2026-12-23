mod desktop;
mod frames;
mod meters;
mod overlay;
mod pacer;
mod processes;
mod sensors;
mod store;
mod tray;

use pc_weather::order::{asks_for_help, help, Order};
use pc_weather::runner;
use pc_weather::shared::Shared;
use std::ptr::{null, null_mut};
use std::sync::Arc;
use windows_sys::Win32::Foundation::{GetLastError, ERROR_ALREADY_EXISTS};
use windows_sys::Win32::System::Threading::CreateMutexW;
use windows_sys::Win32::UI::HiDpi::{SetProcessDpiAwarenessContext, DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2};
use windows_sys::Win32::UI::WindowsAndMessaging::{MessageBoxW, MB_ICONINFORMATION, MB_OK};

pub fn wide(text: &str) -> Vec<u16> {
    text.encode_utf16().chain([0]).collect()
}

pub fn run() {
    unsafe { SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2) };
    let word = std::env::args().nth(1);
    let order = word.as_deref().and_then(Order::from_word);
    if let Some(word) = word.as_deref().filter(|_| order.is_none()) {
        unsafe {
            MessageBoxW(null_mut(), wide(&help()).as_ptr(), wide("PC Weather").as_ptr(), MB_OK | MB_ICONINFORMATION)
        };
        std::process::exit(if asks_for_help(word) { 0 } else { 2 });
    }

    let name = wide("pc-weather-is-running");
    let is_running = unsafe {
        CreateMutexW(null(), 0, name.as_ptr());
        GetLastError() == ERROR_ALREADY_EXISTS
    };
    if is_running {
        tray::pass_on(word.as_deref());
        return;
    }
    if order == Some(Order::Quit) {
        return;
    }

    let shared = Arc::new(Shared::new(store::load(), order));
    let watched = shared.clone();
    let weather = std::thread::spawn(move || runner::run(&mut desktop::Desktop::new(), &watched));
    tray::run(&shared);
    shared.give(Order::Quit);
    weather.join().ok();
}
