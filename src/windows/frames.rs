use pc_weather::ledges::Frame;
use std::mem::{size_of, zeroed};
use std::ptr::from_mut;
use windows_sys::core::BOOL;
use windows_sys::Win32::Foundation::{HWND, LPARAM, RECT};
use windows_sys::Win32::Graphics::Dwm::{DwmGetWindowAttribute, DWMWA_CLOAKED, DWMWA_EXTENDED_FRAME_BOUNDS};
use windows_sys::Win32::Graphics::Gdi::{GetMonitorInfoW, MonitorFromWindow, MONITORINFO, MONITOR_DEFAULTTONEAREST};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    EnumWindows, GetClassNameW, GetWindowLongW, IsIconic, IsWindowVisible, GWL_EXSTYLE, GWL_STYLE, WS_CAPTION,
    WS_EX_LAYERED, WS_EX_NOACTIVATE, WS_EX_TOOLWINDOW, WS_EX_TRANSPARENT,
};

const SMALLEST: (i32, i32) = (120, 60);
const DESKTOP_CLASSES: [&str; 4] = ["Progman", "WorkerW", "Shell_TrayWnd", "Shell_SecondaryTrayWnd"];

pub fn front_to_back() -> Vec<Frame> {
    let mut frames: Vec<Frame> = Vec::new();
    unsafe { EnumWindows(Some(add_frame), from_mut(&mut frames) as LPARAM) };
    frames
}

unsafe extern "system" fn add_frame(window: HWND, frames: LPARAM) -> BOOL {
    if IsWindowVisible(window) == 0 || IsIconic(window) != 0 || is_ghost(window) {
        return 1;
    }
    let mut bounds: RECT = zeroed();
    let size = size_of::<RECT>() as u32;
    if DwmGetWindowAttribute(window, DWMWA_EXTENDED_FRAME_BOUNDS as u32, from_mut(&mut bounds) as _, size) != 0 {
        return 1;
    }
    let is_big = bounds.right - bounds.left >= SMALLEST.0 && bounds.bottom - bounds.top >= SMALLEST.1;
    let covers = covers_monitor(window, &bounds);
    let is_glass = covers && floats(window);
    if is_big && !is_desktop(window) && !is_glass {
        (*(frames as *mut Vec<Frame>)).push(Frame {
            id: window as u64,
            left: bounds.left,
            top: bounds.top,
            right: bounds.right,
            bottom: bounds.bottom,
            is_fullscreen: covers && !has_title(window),
        });
    }
    1
}

unsafe fn covers_monitor(window: HWND, bounds: &RECT) -> bool {
    let mut info: MONITORINFO = zeroed();
    info.cbSize = size_of::<MONITORINFO>() as u32;
    GetMonitorInfoW(MonitorFromWindow(window, MONITOR_DEFAULTTONEAREST), &mut info);
    let whole = info.rcMonitor;
    bounds.left <= whole.left && bounds.top <= whole.top && bounds.right >= whole.right && bounds.bottom >= whole.bottom
}

unsafe fn has_title(window: HWND) -> bool {
    GetWindowLongW(window, GWL_STYLE) as u32 & WS_CAPTION == WS_CAPTION
}

unsafe fn floats(window: HWND) -> bool {
    GetWindowLongW(window, GWL_EXSTYLE) as u32 & (WS_EX_LAYERED | WS_EX_TOOLWINDOW) != 0
}

unsafe fn is_ghost(window: HWND) -> bool {
    let style = GetWindowLongW(window, GWL_EXSTYLE) as u32;
    let mut cloaked = 0u32;
    DwmGetWindowAttribute(window, DWMWA_CLOAKED as u32, from_mut(&mut cloaked) as _, size_of::<u32>() as u32);
    cloaked != 0 || style & (WS_EX_TRANSPARENT | WS_EX_NOACTIVATE) != 0
}

unsafe fn is_desktop(window: HWND) -> bool {
    let mut letters = [0u16; 64];
    let length = GetClassNameW(window, letters.as_mut_ptr(), letters.len() as i32).max(0) as usize;
    let name = String::from_utf16_lossy(&letters[..length]);
    DESKTOP_CLASSES.contains(&name.as_str())
}
