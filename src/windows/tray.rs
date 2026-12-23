use super::shared::{Shared, Status};
use super::store;
use super::wide;
use pc_weather::forecast::Weather;
use pc_weather::icon;
use pc_weather::order::Order;
use pc_weather::settings::Amount;
use std::cell::RefCell;
use std::mem::{size_of, zeroed};
use std::ptr::{null, null_mut};
use std::sync::Arc;
use windows_sys::Win32::Foundation::{HWND, LPARAM, LRESULT, POINT, WPARAM};
use windows_sys::Win32::Graphics::Gdi::{CreateBitmap, DeleteObject};
use windows_sys::Win32::System::DataExchange::COPYDATASTRUCT;
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::UI::Shell::{
    Shell_NotifyIconW, NIF_ICON, NIF_INFO, NIF_MESSAGE, NIF_TIP, NIM_ADD, NIM_DELETE, NIM_MODIFY, NOTIFYICONDATAW,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    AppendMenuW, CreateIconIndirect, CreatePopupMenu, CreateWindowExW, DefWindowProcW, DestroyIcon, DestroyMenu,
    DestroyWindow, DispatchMessageW, FindWindowW, GetCursorPos, GetMessageW, PostMessageW, PostQuitMessage,
    RegisterClassW, RegisterWindowMessageW, SendMessageW, SetForegroundWindow, SetTimer, TrackPopupMenu,
    TranslateMessage, HICON, ICONINFO, MF_CHECKED, MF_GRAYED, MF_POPUP, MF_SEPARATOR, MF_STRING, MSG, TPM_NONOTIFY,
    TPM_RETURNCMD, WM_APP, WM_COPYDATA, WM_DESTROY, WM_LBUTTONUP, WM_NULL, WM_RBUTTONUP, WM_TIMER, WNDCLASSW, WS_POPUP,
};

const CLASS: &str = "PcWeatherTray";
const ICON_CLICKED: u32 = WM_APP + 1;
const WORD_PASSED_ON: usize = 0x57ea;

const FOLLOW: usize = 1;
const TOUR: usize = 2;
const PAUSE: usize = 3;
const QUIT: usize = 4;
const BREAKS: usize = 5;
const SAY_WHY: usize = 6;
const HIDE_FROM_SHARING: usize = 7;
const START_WITH_WINDOWS: usize = 8;
const FIRST_WEATHER: usize = 20;
const FIRST_AMOUNT: usize = 40;

const REFRESH: usize = 1;
const REFRESH_MILLISECONDS: u32 = 500;

struct Tray {
    window: HWND,
    shared: Arc<Shared>,
    icons: Vec<(Option<Weather>, HICON)>,
    shown: Option<Status>,
    taskbar_restarted: u32,
}

thread_local! {
    static TRAY: RefCell<Option<Tray>> = const { RefCell::new(None) };
}

pub fn run(shared: &Arc<Shared>) {
    unsafe {
        let instance = GetModuleHandleW(null());
        let class = wide(CLASS);
        let mut kind: WNDCLASSW = zeroed();
        kind.lpfnWndProc = Some(on_message);
        kind.hInstance = instance;
        kind.lpszClassName = class.as_ptr();
        RegisterClassW(&kind);
        let name = class.as_ptr();
        let window = CreateWindowExW(0, name, name, WS_POPUP, 0, 0, 0, 0, null_mut(), null_mut(), instance, null());
        let mut icons: Vec<_> = Weather::ALL.map(|weather| (Some(weather), make_icon(icon::draw(weather)))).into();
        icons.push((None, make_icon(icon::draw_paused())));
        let mut tray = Tray {
            window,
            shared: shared.clone(),
            icons,
            shown: None,
            taskbar_restarted: RegisterWindowMessageW(wide("TaskbarCreated").as_ptr()),
        };
        tray.refresh();
        TRAY.set(Some(tray));
        SetTimer(window, REFRESH, REFRESH_MILLISECONDS, None);

        let mut message: MSG = zeroed();
        while GetMessageW(&mut message, null_mut(), 0, 0) > 0 {
            TranslateMessage(&message);
            DispatchMessageW(&message);
        }
        TRAY.set(None);
    }
}

impl Tray {
    fn refresh(&mut self) {
        let now = self.shared.status();
        if self.shown.as_ref() == Some(&now) {
            return;
        }
        let picture = (!now.is_paused).then_some(now.icon);
        let mut data = self.data();
        data.uFlags = NIF_ICON | NIF_MESSAGE | NIF_TIP;
        data.uCallbackMessage = ICON_CLICKED;
        data.hIcon = self.icons.iter().find(|(kind, _)| *kind == picture).map_or(null_mut(), |(_, icon)| *icon);
        for (slot, letter) in data.szTip.iter_mut().zip(shortened(headline(&now), 127)) {
            *slot = letter;
        }
        let is_placed = unsafe { Shell_NotifyIconW(NIM_MODIFY, &data) != 0 || Shell_NotifyIconW(NIM_ADD, &data) != 0 };
        self.shown = is_placed.then_some(now);
    }

    fn say_hello(&self) {
        let mut data = self.data();
        data.uFlags = NIF_INFO;
        for (slot, letter) in data.szInfoTitle.iter_mut().zip(wide("PC Weather is already running")) {
            *slot = letter;
        }
        for (slot, letter) in data.szInfo.iter_mut().zip(wide("Click the weather icon by the clock to change things."))
        {
            *slot = letter;
        }
        unsafe { Shell_NotifyIconW(NIM_MODIFY, &data) };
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

fn shortened(text: &str, longest: usize) -> Vec<u16> {
    let mut letters = wide(text);
    if letters.len() > longest {
        letters.truncate(longest);
        letters.push(0);
    }
    letters
}

fn headline(status: &Status) -> &str {
    if status.is_paused {
        "Paused"
    } else {
        &status.headline
    }
}

fn make_icon(pixels: Vec<u32>) -> HICON {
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
    let with_tray = |act: fn(&mut Tray)| {
        TRAY.with(|tray| {
            if let Ok(mut tray) = tray.try_borrow_mut() {
                tray.as_mut().map(act);
            }
        })
    };
    match message {
        WM_TIMER => with_tray(Tray::refresh),
        WM_COPYDATA => {
            let parcel = &*(lparam as *const COPYDATASTRUCT);
            if parcel.dwData != WORD_PASSED_ON {
                return 0;
            }
            let bytes = std::slice::from_raw_parts(parcel.lpData as *const u8, parcel.cbData as usize);
            receive(window, std::str::from_utf8(bytes).unwrap_or(""));
            return 1;
        }
        ICON_CLICKED if matches!(lparam as u32, WM_LBUTTONUP | WM_RBUTTONUP) => open_menu(window),
        WM_DESTROY => PostQuitMessage(0),
        _ => {
            with_tray_restart(message);
            return DefWindowProcW(window, message, wparam, lparam);
        }
    }
    0
}

fn with_tray_restart(message: u32) {
    TRAY.with(|tray| {
        if let Ok(mut tray) = tray.try_borrow_mut() {
            if let Some(tray) = tray.as_mut().filter(|tray| tray.taskbar_restarted == message) {
                tray.shown = None;
                tray.refresh();
            }
        }
    });
}

pub fn pass_on(word: Option<&str>) {
    let word = word.unwrap_or("hello");
    unsafe {
        let window = FindWindowW(wide(CLASS).as_ptr(), null());
        if window.is_null() {
            return;
        }
        let parcel =
            COPYDATASTRUCT { dwData: WORD_PASSED_ON, cbData: word.len() as u32, lpData: word.as_ptr() as *mut _ };
        SendMessageW(window, WM_COPYDATA, 0, &parcel as *const COPYDATASTRUCT as LPARAM);
    }
}

unsafe fn receive(window: HWND, word: &str) {
    match Order::from_word(word) {
        Some(Order::Quit) => {
            DestroyWindow(window);
        }
        Some(order) => give(order),
        None => TRAY.with_borrow(|tray| {
            if let Some(tray) = tray {
                tray.say_hello();
            }
        }),
    }
}

fn give(order: Order) {
    TRAY.with_borrow(|tray| {
        if let Some(tray) = tray {
            tray.shared.give(order);
        }
    });
}

unsafe fn open_menu(window: HWND) {
    let Some(status) = TRAY.with_borrow(|tray| tray.as_ref().map(|tray| tray.shared.status())) else { return };
    let settings = &status.settings;
    let add = |menu, flags, id, text: &str| {
        AppendMenuW(menu, flags, id, wide(text).as_ptr());
    };
    let tick = |yes: bool| if yes { MF_STRING | MF_CHECKED } else { MF_STRING };

    let weathers = CreatePopupMenu();
    for (index, weather) in Weather::ALL.into_iter().enumerate() {
        add(weathers, tick(status.chosen == Some(weather)), FIRST_WEATHER + index, weather.name());
    }
    let amounts = CreatePopupMenu();
    for (index, amount) in Amount::ALL.into_iter().enumerate() {
        add(amounts, tick(settings.amount == amount), FIRST_AMOUNT + index, amount.name());
    }

    let menu = CreatePopupMenu();
    add(menu, MF_STRING | MF_GRAYED, 0, headline(&status));
    add(menu, MF_SEPARATOR, 0, "");
    add(menu, tick(status.chosen.is_none()), FOLLOW, "Follow my PC");
    add(menu, MF_POPUP, weathers as usize, "Pick a weather");
    add(menu, MF_STRING, TOUR, "Show me around");
    add(menu, MF_SEPARATOR, 0, "");
    add(menu, MF_POPUP, amounts as usize, "How much");
    add(menu, tick(!settings.never_rests), BREAKS, "Take breaks");
    add(menu, tick(settings.says_why), SAY_WHY, "Say why");
    add(menu, tick(settings.hides_from_sharing), HIDE_FROM_SHARING, "Hide from screen sharing");
    add(menu, tick(store::starts_with_windows()), START_WITH_WINDOWS, "Start with Windows");
    add(menu, MF_SEPARATOR, 0, "");
    add(menu, tick(status.is_paused), PAUSE, "Pause");
    add(menu, MF_STRING, QUIT, "Quit");

    let mut spot: POINT = zeroed();
    GetCursorPos(&mut spot);
    SetForegroundWindow(window);
    let picked = TrackPopupMenu(menu, TPM_RETURNCMD | TPM_NONOTIFY, spot.x, spot.y, 0, window, null()) as usize;
    PostMessageW(window, WM_NULL, 0, 0);
    DestroyMenu(menu);
    obey_menu(window, picked, status);
}

unsafe fn obey_menu(window: HWND, picked: usize, status: Status) {
    let mut settings = status.settings;
    match picked {
        0 => return,
        QUIT => {
            DestroyWindow(window);
            return;
        }
        FOLLOW => return give(Order::Follow),
        TOUR => return give(Order::Tour),
        PAUSE => return give(if status.is_paused { Order::Resume } else { Order::Pause }),
        START_WITH_WINDOWS => return store::set_starts_with_windows(!store::starts_with_windows()),
        BREAKS => settings.never_rests = !settings.never_rests,
        SAY_WHY => settings.says_why = !settings.says_why,
        HIDE_FROM_SHARING => settings.hides_from_sharing = !settings.hides_from_sharing,
        _ => {
            if let Some(amount) = picked.checked_sub(FIRST_AMOUNT).and_then(|index| Amount::ALL.get(index)) {
                settings.amount = *amount;
            } else if let Some(weather) = picked.checked_sub(FIRST_WEATHER).and_then(|index| Weather::ALL.get(index)) {
                return give(Order::Choose(*weather));
            }
        }
    }
    give(Order::Change(settings));
}
