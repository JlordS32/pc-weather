mod overlay;
mod pacer;
mod sensors;
mod shared;
mod tray;
mod watcher;

use pc_weather::forecast::Weather;
use shared::Shared;
use std::sync::Arc;
use windows_sys::Win32::Foundation::{GetLastError, ERROR_ALREADY_EXISTS};
use windows_sys::Win32::System::Threading::CreateMutexW;
use windows_sys::Win32::UI::HiDpi::{SetProcessDpiAwarenessContext, DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2};

pub fn wide(text: &str) -> Vec<u16> {
    text.encode_utf16().chain([0]).collect()
}

pub fn run() {
    let name = wide("pc-weather-is-running");
    unsafe {
        SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
        CreateMutexW(std::ptr::null(), 0, name.as_ptr());
        if GetLastError() == ERROR_ALREADY_EXISTS {
            return;
        }
    }
    let shared = Arc::new(Shared::default());
    let mut words = std::env::args().skip_while(|word| word != "--weather");
    let asked_for = words.nth(1).and_then(|name| Weather::from_name(&name));
    shared.change(|state| state.chosen = asked_for);
    let watched = shared.clone();
    let watcher = std::thread::spawn(move || watcher::watch(&watched));
    tray::run(&shared);
    shared.change(|state| state.quitting = true);
    watcher.join().ok();
}
