use pc_weather::forecast::Readings;
use std::mem::{size_of, zeroed};
use windows_sys::Win32::Foundation::{FILETIME, POINT, RECT};
use windows_sys::Win32::System::SystemInformation::{GetTickCount, GlobalMemoryStatusEx, MEMORYSTATUSEX};
use windows_sys::Win32::System::Threading::GetSystemTimes;
use windows_sys::Win32::UI::HiDpi::GetDpiForSystem;
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{GetLastInputInfo, LASTINPUTINFO};
use windows_sys::Win32::UI::Shell::{
    SHQueryUserNotificationState, QUNS_BUSY, QUNS_PRESENTATION_MODE, QUNS_RUNNING_D3D_FULL_SCREEN,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    GetCursorPos, GetSystemMetrics, SystemParametersInfoW, SM_CXSCREEN, SM_CYSCREEN, SPI_GETWORKAREA,
};

#[derive(Clone, Copy, PartialEq)]
pub struct Screen {
    pub width: i32,
    pub height: i32,
    pub floor: i32,
    pub scale: f32,
}

pub struct Sensors {
    idle: u64,
    total: u64,
}

impl Sensors {
    pub fn new() -> Self {
        let (idle, total) = cpu_times();
        Self { idle, total }
    }

    pub fn read(&mut self) -> Readings {
        let (idle, total) = cpu_times();
        let passed = total.saturating_sub(self.total).max(1) as f32;
        let rested = idle.saturating_sub(self.idle) as f32;
        (self.idle, self.total) = (idle, total);
        Readings { cpu: (1.0 - rested / passed).clamp(0.0, 1.0), memory: memory(), idle_seconds: idle_seconds() }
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

pub fn screen() -> Screen {
    unsafe {
        let (width, height) = (GetSystemMetrics(SM_CXSCREEN), GetSystemMetrics(SM_CYSCREEN));
        let mut work: RECT = zeroed();
        SystemParametersInfoW(SPI_GETWORKAREA, 0, &mut work as *mut RECT as _, 0);
        let floor = if work.bottom > height / 2 { work.bottom.min(height) } else { height };
        Screen { width, height, floor, scale: GetDpiForSystem() as f32 / 96.0 }
    }
}

pub fn cursor_y(screen: &Screen) -> Option<f32> {
    unsafe {
        let mut spot: POINT = zeroed();
        let found = GetCursorPos(&mut spot) != 0;
        let inside = (0..screen.width).contains(&spot.x) && (0..screen.height).contains(&spot.y);
        (found && inside).then_some(spot.y as f32)
    }
}

pub fn fullscreen_app_is_open() -> bool {
    unsafe {
        let mut state = 0;
        SHQueryUserNotificationState(&mut state) == 0
            && matches!(state, QUNS_BUSY | QUNS_PRESENTATION_MODE | QUNS_RUNNING_D3D_FULL_SCREEN)
    }
}
