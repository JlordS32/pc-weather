use super::shared::{Shared, State};
use super::wide;
use pc_weather::forecast::Weather;
use pc_weather::icon;
use std::cell::RefCell;
use std::mem::{size_of, zeroed};
use std::ptr::{null, null_mut};
use std::sync::Arc;
use windows_sys::Win32::Foundation::{HWND, LPARAM, LRESULT, POINT, WPARAM};
use windows_sys::Win32::Graphics::Gdi::{CreateBitmap, DeleteObject};
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::UI::Shell::{
    Shell_NotifyIconW, NIF_ICON, NIF_MESSAGE, NIF_TIP, NIM_ADD, NIM_DELETE, NIM_MODIFY, NOTIFYICONDATAW,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    AppendMenuW, CreateIconIndirect, CreatePopupMenu, CreateWindowExW, DefWindowProcW, DestroyIcon, DestroyMenu,
    DestroyWindow, DispatchMessageW, GetCursorPos, GetMessageW, PostMessageW, PostQuitMessage, RegisterClassW,
    RegisterWindowMessageW, SetForegroundWindow, SetTimer, TrackPopupMenu, TranslateMessage, HICON, ICONINFO,
    MF_CHECKED, MF_GRAYED, MF_SEPARATOR, MF_STRING, MSG, TPM_NONOTIFY, TPM_RETURNCMD, WM_APP, WM_DESTROY, WM_LBUTTONUP,
    WM_NULL, WM_RBUTTONUP, WM_TIMER, WNDCLASSW, WS_POPUP,
};

const ICON_CLICKED: u32 = WM_APP + 1;
const AUTOMATIC: usize = 1;
const FIRST_WEATHER: usize = 10;
const PAUSE: usize = 20;
const QUIT: usize = 21;

const REFRESH: usize = 1;
const REFRESH_MILLISECONDS: u32 = 500;

struct Tray {
    window: HWND,
    shared: Arc<Shared>,
    icons: Vec<(Option<Weather>, HICON)>,
    shown: Option<State>,
    taskbar_restarted: u32,
}

thread_local! {
    static TRAY: RefCell<Option<Tray>> = const { RefCell::new(None) };
}

pub fn run(shared: &Arc<Shared>) {
    unsafe {
        let instance = GetModuleHandleW(null());
        let class = wide("PcWeatherTray");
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
        let now = self.shared.read();
        if self.shown.as_ref() == Some(&now) {
            return;
        }
        let picture = (!now.paused).then_some(now.weather);
        let mut data = self.data();
        data.uFlags = NIF_ICON | NIF_MESSAGE | NIF_TIP;
        data.uCallbackMessage = ICON_CLICKED;
        data.hIcon = self.icons.iter().find(|(kind, _)| *kind == picture).map_or(null_mut(), |(_, icon)| *icon);
        for (slot, letter) in data.szTip.iter_mut().zip(wide(headline(&now))) {
            *slot = letter;
        }
        let is_placed = unsafe { Shell_NotifyIconW(NIM_MODIFY, &data) != 0 || Shell_NotifyIconW(NIM_ADD, &data) != 0 };
        self.shown = is_placed.then_some(now);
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

fn headline(state: &State) -> &str {
    if state.paused {
        "Paused"
    } else {
        &state.headline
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

unsafe fn open_menu(window: HWND) {
    let Some(shared) = TRAY.with_borrow(|tray| tray.as_ref().map(|tray| tray.shared.clone())) else { return };
    let state = shared.read();
    let menu = CreatePopupMenu();
    let add = |flags, id, text: &str| {
        AppendMenuW(menu, flags, id, wide(text).as_ptr());
    };
    let tick = |yes: bool| if yes { MF_STRING | MF_CHECKED } else { MF_STRING };
    add(MF_STRING | MF_GRAYED, 0, headline(&state));
    add(MF_SEPARATOR, 0, "");
    add(tick(state.chosen.is_none()), AUTOMATIC, "Follow my PC");
    for (index, weather) in Weather::ALL.into_iter().enumerate() {
        add(tick(state.chosen == Some(weather)), FIRST_WEATHER + index, weather.name());
    }
    add(MF_SEPARATOR, 0, "");
    add(tick(state.paused), PAUSE, "Pause");
    add(MF_STRING, QUIT, "Quit");

    let mut spot: POINT = zeroed();
    GetCursorPos(&mut spot);
    SetForegroundWindow(window);
    let picked = TrackPopupMenu(menu, TPM_RETURNCMD | TPM_NONOTIFY, spot.x, spot.y, 0, window, null()) as usize;
    PostMessageW(window, WM_NULL, 0, 0);
    DestroyMenu(menu);
    match picked {
        0 => {}
        QUIT => {
            DestroyWindow(window);
        }
        PAUSE => shared.change(|state| state.paused = !state.paused),
        _ => shared.change(|state| {
            state.chosen = Weather::ALL.get(picked.wrapping_sub(FIRST_WEATHER)).copied();
            state.paused = false;
        }),
    }
}
