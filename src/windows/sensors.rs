use super::meters::{DiskMeter, TrafficMeter};
use pc_weather::director::Audience;
use pc_weather::forecast::Readings;
use std::mem::{size_of, zeroed};
use std::ptr::{null, null_mut};
use windows_sys::core::BOOL;
use windows_sys::Win32::Foundation::{FILETIME, LPARAM, POINT, RECT};
use windows_sys::Win32::Graphics::Gdi::{EnumDisplayMonitors, GetMonitorInfoW, HDC, HMONITOR, MONITORINFO};
use windows_sys::Win32::System::SystemInformation::{GetLocalTime, GetTickCount, GlobalMemoryStatusEx, MEMORYSTATUSEX};
use windows_sys::Win32::System::Threading::GetSystemTimes;
use windows_sys::Win32::UI::HiDpi::{GetDpiForMonitor, MDT_EFFECTIVE_DPI};
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{GetLastInputInfo, LASTINPUTINFO};
use windows_sys::Win32::UI::Shell::{
    SHQueryUserNotificationState, QUNS_BUSY, QUNS_NOT_PRESENT, QUNS_PRESENTATION_MODE, QUNS_RUNNING_D3D_FULL_SCREEN,
};
use windows_sys::Win32::UI::WindowsAndMessaging::GetCursorPos;

#[derive(Clone, Copy)]
pub struct Screen {
    pub x: i32,
    pub y: i32,
    pub width: i32,
    pub height: i32,
    pub scale: f32,
}

impl Screen {
    pub fn is_same_place(&self, other: &Screen) -> bool {
        let shape = |screen: &Screen| (screen.x, screen.y, screen.width, screen.scale.to_bits());
        shape(self) == shape(other)
    }
}

pub struct Sensors {
    idle: u64,
    total: u64,
    disk: DiskMeter,
    traffic: TrafficMeter,
}

impl Sensors {
    pub fn new() -> Self {
        let (idle, total) = cpu_times();
        Self { idle, total, disk: DiskMeter::new(), traffic: TrafficMeter::default() }
    }

    pub fn read(&mut self, seconds: f32) -> Readings {
        let (idle, total) = cpu_times();
        let passed = total.saturating_sub(self.total).max(1) as f32;
        let rested = idle.saturating_sub(self.idle) as f32;
        (self.idle, self.total) = (idle, total);
        Readings {
            cpu: (1.0 - rested / passed).clamp(0.0, 1.0),
            memory: memory(),
            disk: self.disk.read(),
            traffic: self.traffic.read(seconds),
            idle_seconds: idle_seconds(),
        }
    }
}

fn cpu_times() -> (u64, u64) {
    unsafe {
        let (mut idle, mut kernel, mut user): (FILETIME, FILETIME, FILETIME) = zeroed();
        GetSystemTimes(&mut idle, &mut kernel, &mut user);
        let ticks = |time: FILETIME| (time.dwHighDateTime as u64) << 32 | time.dwLowDateTime as u64;
        (ticks(idle), ticks(kernel) + ticks(user))
    }
}

fn memory() -> f32 {
    unsafe {
        let mut status: MEMORYSTATUSEX = zeroed();
        status.dwLength = size_of::<MEMORYSTATUSEX>() as u32;
        GlobalMemoryStatusEx(&mut status);
        status.dwMemoryLoad as f32 / 100.0
    }
}

fn idle_seconds() -> f32 {
    unsafe {
        let mut last = LASTINPUTINFO { cbSize: size_of::<LASTINPUTINFO>() as u32, dwTime: 0 };
        if GetLastInputInfo(&mut last) == 0 {
            return 0.0;
        }
        GetTickCount().wrapping_sub(last.dwTime) as f32 / 1000.0
    }
}

pub fn screens() -> Vec<Screen> {
    let mut screens: Vec<Screen> = Vec::new();
    unsafe {
        EnumDisplayMonitors(null_mut(), null(), Some(add_screen), &mut screens as *mut Vec<Screen> as LPARAM);
    }
    screens
}

unsafe extern "system" fn add_screen(monitor: HMONITOR, _: HDC, _: *mut RECT, screens: LPARAM) -> BOOL {
    let mut info: MONITORINFO = zeroed();
    info.cbSize = size_of::<MONITORINFO>() as u32;
    if GetMonitorInfoW(monitor, &mut info) == 0 {
        return 1;
    }
    let (mut dpi, mut dpi_y) = (96, 96);
    GetDpiForMonitor(monitor, MDT_EFFECTIVE_DPI, &mut dpi, &mut dpi_y);
    let (whole, work) = (info.rcMonitor, info.rcWork);
    let height = (work.bottom - work.top).min(whole.bottom - whole.top - 1);
    let width = work.right - work.left;
    if width > 0 && height > 0 {
        let scale = dpi as f32 / 96.0;
        (*(screens as *mut Vec<Screen>)).push(Screen { x: work.left, y: work.top, width, height, scale });
    }
    1
}

pub fn cursor(screen: &Screen) -> Option<(f32, f32)> {
    unsafe {
        let mut spot: POINT = zeroed();
        let is_found = GetCursorPos(&mut spot) != 0;
        let (x, y) = (spot.x - screen.x, spot.y - screen.y);
        let is_inside = (0..screen.width).contains(&x) && (0..screen.height).contains(&y);
        (is_found && is_inside).then_some((x as f32, y as f32))
    }
}

pub fn hour() -> u32 {
    unsafe {
        let mut now = zeroed();
        GetLocalTime(&mut now);
        now.wHour as u32
    }
}

pub fn audience() -> Audience {
    let mut state = 0;
    if unsafe { SHQueryUserNotificationState(&mut state) } != 0 {
        return Audience::Watching;
    }
    match state {
        QUNS_NOT_PRESENT => Audience::Away,
        QUNS_BUSY | QUNS_PRESENTATION_MODE | QUNS_RUNNING_D3D_FULL_SCREEN => Audience::Busy,
        _ => Audience::Watching,
    }
}
