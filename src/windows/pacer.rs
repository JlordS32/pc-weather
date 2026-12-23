use std::ptr::null;
use std::time::{Duration, Instant};
use windows_sys::Win32::Foundation::{CloseHandle, HANDLE};
use windows_sys::Win32::System::Threading::{
    CreateWaitableTimerExW, SetWaitableTimer, CREATE_WAITABLE_TIMER_HIGH_RESOLUTION, TIMER_ALL_ACCESS,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    DispatchMessageW, MsgWaitForMultipleObjects, PeekMessageW, MSG, PM_REMOVE, QS_ALLINPUT,
};

pub struct Pacer {
    timer: HANDLE,
    due: Instant,
}

impl Pacer {
    pub fn new() -> Self {
        let timer =
            unsafe { CreateWaitableTimerExW(null(), null(), CREATE_WAITABLE_TIMER_HIGH_RESOLUTION, TIMER_ALL_ACCESS) };
        Self { timer, due: Instant::now() }
    }

    pub fn wait(&mut self, frame: Duration) {
        self.due = (self.due + frame).max(Instant::now());
        loop {
            answer_messages();
            let left = self.due.saturating_duration_since(Instant::now());
            if left.is_zero() {
                return;
            }
            unsafe {
                let ticks = -((left.as_nanos() / 100) as i64).max(1);
                let armed = !self.timer.is_null() && SetWaitableTimer(self.timer, &ticks, 0, None, null(), 0) != 0;
                let limit = left.as_millis() as u32 + 1;
                MsgWaitForMultipleObjects(armed as u32, &self.timer, 0, limit, QS_ALLINPUT);
            }
        }
    }
}

impl Drop for Pacer {
    fn drop(&mut self) {
        if !self.timer.is_null() {
            unsafe { CloseHandle(self.timer) };
        }
    }
}

fn answer_messages() {
    unsafe {
        let mut message: MSG = std::mem::zeroed();
        while PeekMessageW(&mut message, std::ptr::null_mut(), 0, 0, PM_REMOVE) != 0 {
            DispatchMessageW(&message);
        }
    }
}
