mod overlay;
mod sensors;
mod tray;

use overlay::Overlay;
use pc_weather::forecast::Forecaster;
use pc_weather::sky::Sky;
use sensors::Sensors;
use std::time::{Duration, Instant};
use tray::{Choice, Tray};
use windows_sys::Win32::Foundation::{GetLastError, ERROR_ALREADY_EXISTS};
use windows_sys::Win32::System::Threading::CreateMutexW;
use windows_sys::Win32::UI::HiDpi::{SetProcessDpiAwarenessContext, DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    DispatchMessageW, MsgWaitForMultipleObjects, PeekMessageW, TranslateMessage, MSG, PM_REMOVE, QS_ALLINPUT, WM_QUIT,
};

const READ_EVERY: Duration = Duration::from_secs(1);
const FRAME: Duration = Duration::from_millis(33);
const LONGEST_STEP: f32 = 0.1;

pub fn wide(text: &str) -> Vec<u16> {
    text.encode_utf16().chain([0]).collect()
}

pub fn run() {
    unsafe {
        SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
        CreateMutexW(std::ptr::null(), 0, wide("pc-weather-is-running").as_ptr());
        if GetLastError() == ERROR_ALREADY_EXISTS {
            return;
        }
    }

    let mut sensors = Sensors::new();
    let mut forecaster = Forecaster::default();
    let mut tray = Tray::new();
    let mut overlay = Overlay::new(sensors::screen());
    let mut sky = new_sky(&overlay);
    let mut paused = false;
    let mut covered = false;
    let mut last_read = Instant::now();
    let mut last_frame = Instant::now();

    loop {
        if !pump_messages() {
            return;
        }
        match tray::take_choice() {
            Some(Choice::Weather(chosen)) => {
                forecaster.chosen = chosen;
                paused = false;
            }
            Some(Choice::Pause) => paused = !paused,
            Some(Choice::Quit) => return,
            None => {}
        }

        if last_read.elapsed() >= READ_EVERY {
            forecaster.read(sensors.read(), last_read.elapsed().as_secs_f32());
            last_read = Instant::now();
            covered = sensors::fullscreen_app_is_open();
            let screen = sensors::screen();
            if screen != overlay.screen {
                overlay = Overlay::new(screen);
                sky = new_sky(&overlay);
            }
            overlay.stay_on_top();
        }
        tray.show(&forecaster, paused);

        let dt = last_frame.elapsed().as_secs_f32().min(LONGEST_STEP);
        last_frame = Instant::now();
        let hidden = paused || covered;
        if !hidden {
            let keep_sun = forecaster.chosen.is_some();
            let cursor_y = sensors::cursor_y(&overlay.screen);
            sky.step(dt, forecaster.weather(), forecaster.strength(), keep_sun, cursor_y);
        }
        let resting = hidden || sky.is_clear();
        if resting {
            overlay.hide();
        } else {
            overlay.paint(|canvas| sky.draw(canvas));
        }
        let pause = if resting { READ_EVERY } else { FRAME.saturating_sub(last_frame.elapsed()) };
        unsafe {
            MsgWaitForMultipleObjects(0, std::ptr::null(), 0, pause.as_millis() as u32, QS_ALLINPUT);
        }
    }
}

fn new_sky(overlay: &Overlay) -> Sky {
    let screen = &overlay.screen;
    let seed = std::time::UNIX_EPOCH.elapsed().map_or(1, |time| time.subsec_nanos());
    Sky::new(screen.width, screen.height, screen.floor, screen.scale, seed)
}

fn pump_messages() -> bool {
    unsafe {
        let mut message: MSG = std::mem::zeroed();
        while PeekMessageW(&mut message, std::ptr::null_mut(), 0, 0, PM_REMOVE) != 0 {
            if message.message == WM_QUIT {
                return false;
            }
            TranslateMessage(&message);
            DispatchMessageW(&message);
        }
    }
    true
}
