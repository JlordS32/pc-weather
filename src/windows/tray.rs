use super::wide;
use pc_weather::forecast::{Forecaster, Weather};
use pc_weather::icon;
use std::cell::{Cell, RefCell};
use std::mem::{size_of, zeroed};
use std::ptr::{null, null_mut};
use windows_sys::Win32::Foundation::{HWND, LPARAM, LRESULT, POINT, WPARAM};
use windows_sys::Win32::Graphics::Gdi::{CreateBitmap, DeleteObject};
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::UI::Shell::{
    Shell_NotifyIconW, NIF_ICON, NIF_MESSAGE, NIF_TIP, NIM_ADD, NIM_DELETE, NIM_MODIFY, NOTIFYICONDATAW,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    AppendMenuW, CreateIconIndirect, CreatePopupMenu, CreateWindowExW, DefWindowProcW, DestroyIcon, DestroyMenu,
    GetCursorPos, PostQuitMessage, RegisterClassW, RegisterWindowMessageW, SetForegroundWindow, TrackPopupMenu, HICON,
    ICONINFO, MF_CHECKED, MF_GRAYED, MF_SEPARATOR, MF_STRING, TPM_NONOTIFY, TPM_RETURNCMD, WM_APP, WM_DESTROY,
    WM_LBUTTONUP, WM_RBUTTONUP, WNDCLASSW, WS_POPUP,
};

const ICON_CLICKED: u32 = WM_APP + 1;
const AUTOMATIC: usize = 1;
const FIRST_WEATHER: usize = 10;
const PAUSE: usize = 20;
const QUIT: usize = 21;

pub enum Choice {
    Weather(Option<Weather>),
    Pause,
    Quit,
}

#[derive(Clone, PartialEq, Default)]
struct Shown {
    headline: String,
    weather: Option<Weather>,
    chosen: Option<Weather>,
    paused: bool,
}

thread_local! {
    static CHOICE: Cell<Option<Choice>> = const { Cell::new(None) };
    static SHOWN: RefCell<Shown> = RefCell::default();
    static TASKBAR_RESTARTED: Cell<u32> = const { Cell::new(0) };
    static ICON_IS_LOST: Cell<bool> = const { Cell::new(true) };
}

pub fn take_choice() -> Option<Choice> {
    CHOICE.take()
}

pub struct Tray {
    window: HWND,
    icons: Vec<(Weather, HICON)>,
}

impl Tray {
    pub fn new() -> Self {
        unsafe {
            TASKBAR_RESTARTED.set(RegisterWindowMessageW(wide("TaskbarCreated").as_ptr()));
            let instance = GetModuleHandleW(null());
            let class = wide("PcWeatherTray");
            let mut kind: WNDCLASSW = zeroed();
            kind.lpfnWndProc = Some(on_message);
            kind.hInstance = instance;
            kind.lpszClassName = class.as_ptr();
            RegisterClassW(&kind);
            let window = CreateWindowExW(
                0,
                class.as_ptr(),
                class.as_ptr(),
                WS_POPUP,
                0,
                0,
                0,
                0,
                null_mut(),
                null_mut(),
                instance,
                null(),
            );
            let icons = Weather::ALL.map(|weather| (weather, make_icon(weather))).to_vec();
            Self { window, icons }
        }
    }

    pub fn show(&mut self, forecaster: &Forecaster, paused: bool) {
        let weather = forecaster.weather();
        let headline = if paused { "Paused".into() } else { forecaster.headline() };
        let now = Shown { headline, weather: Some(weather), chosen: forecaster.chosen, paused };
        let lost = ICON_IS_LOST.get();
        if !lost && SHOWN.with_borrow(|shown| *shown == now) {
            return;
        }
        let mut data = self.data();
        data.uFlags = NIF_ICON | NIF_MESSAGE | NIF_TIP;
        data.uCallbackMessage = ICON_CLICKED;
        data.hIcon = self.icons.iter().find(|(kind, _)| *kind == weather).map_or(null_mut(), |(_, icon)| *icon);
        for (slot, letter) in data.szTip.iter_mut().zip(wide(&now.headline)) {
            *slot = letter;
        }
        let placed = unsafe { Shell_NotifyIconW(if lost { NIM_ADD } else { NIM_MODIFY }, &data) } != 0;
        ICON_IS_LOST.set(!placed);
        SHOWN.set(now);
    }

    fn data(&self) -> NOTIFYICONDATAW {
        let mut data: NOTIFYICONDATAW = unsafe { zeroed() };
        data.cbSize = size_of::<NOTIFYICONDATAW>() as u32;
        data.hWnd = self.window;
        data.uID = 1;
        data
    }
}

impl Drop for Tray {
    fn drop(&mut self) {
        unsafe {
            Shell_NotifyIconW(NIM_DELETE, &self.data());
            for (_, icon) in &self.icons {
                DestroyIcon(*icon);
            }
        }
    }
}

fn make_icon(weather: Weather) -> HICON {
    let pixels = icon::draw(weather);
    let mask = vec![0u8; (icon::SIZE * icon::SIZE / 8) as usize];
    unsafe {
        let info = ICONINFO {
            fIcon: 1,
            xHotspot: 0,
            yHotspot: 0,
            hbmMask: CreateBitmap(icon::SIZE, icon::SIZE, 1, 1, mask.as_ptr() as _),
            hbmColor: CreateBitmap(icon::SIZE, icon::SIZE, 1, 32, pixels.as_ptr() as _),
        };
        let made = CreateIconIndirect(&info);
        DeleteObject(info.hbmMask as _);
        DeleteObject(info.hbmColor as _);
        made
    }
}

unsafe extern "system" fn on_message(window: HWND, message: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    match message {
        ICON_CLICKED if matches!(lparam as u32, WM_LBUTTONUP | WM_RBUTTONUP) => open_menu(window),
        WM_DESTROY => PostQuitMessage(0),
        _ if message == TASKBAR_RESTARTED.get() => ICON_IS_LOST.set(true),
        _ => return DefWindowProcW(window, message, wparam, lparam),
    }
    0
}

unsafe fn open_menu(window: HWND) {
    let shown = SHOWN.with_borrow(Clone::clone);
    let menu = CreatePopupMenu();
    let add = |flags, id, text: &str| {
        AppendMenuW(menu, flags, id, wide(text).as_ptr());
    };
    let tick = |yes: bool| if yes { MF_STRING | MF_CHECKED } else { MF_STRING };
    add(MF_STRING | MF_GRAYED, 0, &shown.headline);
    add(MF_SEPARATOR, 0, "");
    add(tick(shown.chosen.is_none()), AUTOMATIC, "Follow my PC");
    for (index, weather) in Weather::ALL.into_iter().enumerate() {
        add(tick(shown.chosen == Some(weather)), FIRST_WEATHER + index, weather.name());
    }
    add(MF_SEPARATOR, 0, "");
    add(tick(shown.paused), PAUSE, "Pause");
    add(MF_STRING, QUIT, "Quit");

    let mut spot: POINT = zeroed();
    GetCursorPos(&mut spot);
    SetForegroundWindow(window);
    let picked = TrackPopupMenu(menu, TPM_RETURNCMD | TPM_NONOTIFY, spot.x, spot.y, 0, window, null()) as usize;
    DestroyMenu(menu);
    CHOICE.set(match picked {
        AUTOMATIC => Some(Choice::Weather(None)),
        PAUSE => Some(Choice::Pause),
        QUIT => Some(Choice::Quit),
        id if id >= FIRST_WEATHER => {
            Weather::ALL.get(id - FIRST_WEATHER).map(|weather| Choice::Weather(Some(*weather)))
        }
        _ => None,
    });
}
