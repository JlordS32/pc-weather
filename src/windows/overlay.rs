use super::sensors::Screen;
use super::wide;
use pc_weather::canvas::Canvas;
use std::mem::{size_of, zeroed};
use std::ptr::{null, null_mut};
use windows_sys::Win32::Foundation::{HWND, POINT, SIZE};
use windows_sys::Win32::Graphics::Gdi::{
    CreateCompatibleDC, CreateDIBSection, DeleteDC, DeleteObject, SelectObject, AC_SRC_ALPHA, AC_SRC_OVER, BITMAPINFO,
    BITMAPINFOHEADER, BLENDFUNCTION, DIB_RGB_COLORS, HBITMAP, HDC,
};
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, DestroyWindow, RegisterClassW, SetWindowPos, ShowWindow, UpdateLayeredWindow,
    HWND_TOPMOST, SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOSIZE, SW_HIDE, SW_SHOWNOACTIVATE, ULW_ALPHA, WNDCLASSW,
    WS_EX_LAYERED, WS_EX_NOACTIVATE, WS_EX_TOOLWINDOW, WS_EX_TOPMOST, WS_EX_TRANSPARENT, WS_POPUP,
};

pub struct Overlay {
    pub screen: Screen,
    window: HWND,
    surface: HDC,
    bitmap: HBITMAP,
    pixels: *mut u32,
    shown: bool,
}

impl Overlay {
    pub fn new(screen: Screen) -> Self {
        unsafe {
            let instance = GetModuleHandleW(null());
            let class = wide("PcWeatherSky");
            let mut kind: WNDCLASSW = zeroed();
            kind.lpfnWndProc = Some(DefWindowProcW);
            kind.hInstance = instance;
            kind.lpszClassName = class.as_ptr();
            RegisterClassW(&kind);

            let window = CreateWindowExW(
                WS_EX_LAYERED | WS_EX_TRANSPARENT | WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE,
                class.as_ptr(),
                wide("PC Weather").as_ptr(),
                WS_POPUP,
                0,
                0,
                screen.width,
                screen.height,
                null_mut(),
                null_mut(),
                instance,
                null(),
            );

            let mut info: BITMAPINFO = zeroed();
            info.bmiHeader.biSize = size_of::<BITMAPINFOHEADER>() as u32;
            info.bmiHeader.biWidth = screen.width;
            info.bmiHeader.biHeight = -screen.height;
            info.bmiHeader.biPlanes = 1;
            info.bmiHeader.biBitCount = 32;
            let mut pixels = null_mut();
            let surface = CreateCompatibleDC(null_mut());
            let bitmap = CreateDIBSection(surface, &info, DIB_RGB_COLORS, &mut pixels, null_mut(), 0);
            assert!(!window.is_null() && !bitmap.is_null(), "Windows would not give PC Weather a window");
            SelectObject(surface, bitmap as _);
            Self { screen, window, surface, bitmap, pixels: pixels as *mut u32, shown: false }
        }
    }

    pub fn paint(&mut self, draw: impl FnOnce(&mut Canvas)) {
        let (width, height) = (self.screen.width, self.screen.height);
        let pixels = unsafe { std::slice::from_raw_parts_mut(self.pixels, (width * height) as usize) };
        let mut canvas = Canvas { pixels, width, height };
        canvas.clear();
        draw(&mut canvas);
        unsafe {
            let origin = POINT { x: 0, y: 0 };
            let size = SIZE { cx: width, cy: height };
            let blend = BLENDFUNCTION {
                BlendOp: AC_SRC_OVER as u8,
                BlendFlags: 0,
                SourceConstantAlpha: 255,
                AlphaFormat: AC_SRC_ALPHA as u8,
            };
            UpdateLayeredWindow(self.window, null_mut(), &origin, &size, self.surface, &origin, 0, &blend, ULW_ALPHA);
            if !self.shown {
                ShowWindow(self.window, SW_SHOWNOACTIVATE);
                self.shown = true;
            }
        }
    }

    pub fn hide(&mut self) {
        if self.shown {
            unsafe { ShowWindow(self.window, SW_HIDE) };
            self.shown = false;
        }
    }

    pub fn stay_on_top(&self) {
        if self.shown {
            unsafe { SetWindowPos(self.window, HWND_TOPMOST, 0, 0, 0, 0, SWP_NOACTIVATE | SWP_NOMOVE | SWP_NOSIZE) };
        }
    }
}

impl Drop for Overlay {
    fn drop(&mut self) {
        unsafe {
            DestroyWindow(self.window);
            DeleteDC(self.surface);
            DeleteObject(self.bitmap as _);
        }
    }
}
