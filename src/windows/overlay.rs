use super::wide;
use pc_weather::canvas::{Area, Canvas};
use pc_weather::desk::{Overlay, Screen};
use std::mem::{size_of, zeroed};
use std::ptr::{null, null_mut};
use windows_sys::Win32::Foundation::{HWND, POINT, RECT, SIZE};
use windows_sys::Win32::Graphics::Gdi::{
    CreateCompatibleDC, CreateDIBSection, DeleteDC, DeleteObject, SelectObject, AC_SRC_ALPHA, AC_SRC_OVER, BITMAPINFO,
    BITMAPINFOHEADER, BLENDFUNCTION, DIB_RGB_COLORS, HBITMAP, HDC,
};
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, DestroyWindow, RegisterClassW, SetPropW, SetWindowDisplayAffinity, SetWindowPos,
    ShowWindow, UpdateLayeredWindowIndirect, HWND_TOPMOST, SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOSIZE, SW_HIDE,
    SW_SHOWNOACTIVATE, ULW_ALPHA, UPDATELAYEREDWINDOWINFO, WDA_EXCLUDEFROMCAPTURE, WDA_NONE, WNDCLASSW, WS_EX_LAYERED,
    WS_EX_NOACTIVATE, WS_EX_TOOLWINDOW, WS_EX_TOPMOST, WS_EX_TRANSPARENT, WS_POPUP,
};

pub struct LayeredWindow {
    screen: Screen,
    drawn: Area,
    window: HWND,
    surface: HDC,
    bitmap: HBITMAP,
    pixels: *mut u32,
    shown: bool,
}

impl LayeredWindow {
    pub fn new(screen: Screen) -> Option<Self> {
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
                screen.x,
                screen.y,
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
            if window.is_null() || bitmap.is_null() {
                DestroyWindow(window);
                DeleteDC(surface);
                DeleteObject(bitmap as _);
                return None;
            }
            SetPropW(window, wide("NonRudeHWND").as_ptr(), 1 as _);
            SelectObject(surface, bitmap as _);
            Some(Self {
                screen,
                drawn: Area::NOTHING,
                window,
                surface,
                bitmap,
                pixels: pixels as *mut u32,
                shown: false,
            })
        }
    }
}

impl Overlay for LayeredWindow {
    fn paint(&mut self, draw: &mut dyn FnMut(&mut Canvas)) {
        let (width, height) = (self.screen.width, self.screen.height);
        let pixels = unsafe { std::slice::from_raw_parts_mut(self.pixels, (width * height) as usize) };
        let mut canvas = Canvas::new(pixels, width, height);
        canvas.clear(self.drawn);
        draw(&mut canvas);
        let changed = self.drawn.with(canvas.touched);
        self.drawn = canvas.touched;
        if changed.is_nothing() {
            return;
        }
        unsafe {
            let place = POINT { x: self.screen.x, y: self.screen.y };
            let origin = POINT { x: 0, y: 0 };
            let size = SIZE { cx: width, cy: height };
            let blend = BLENDFUNCTION {
                BlendOp: AC_SRC_OVER as u8,
                BlendFlags: 0,
                SourceConstantAlpha: 255,
                AlphaFormat: AC_SRC_ALPHA as u8,
            };
            let dirty = RECT { left: changed.left, top: changed.top, right: changed.right, bottom: changed.bottom };
            let update = UPDATELAYEREDWINDOWINFO {
                cbSize: size_of::<UPDATELAYEREDWINDOWINFO>() as u32,
                hdcDst: null_mut(),
                pptDst: &place,
                psize: &size,
                hdcSrc: self.surface,
                pptSrc: &origin,
                crKey: 0,
                pblend: &blend,
                dwFlags: ULW_ALPHA,
                prcDirty: if self.shown { &dirty } else { null() },
            };
            UpdateLayeredWindowIndirect(self.window, &update);
            if !self.shown {
                ShowWindow(self.window, SW_SHOWNOACTIVATE);
                self.shown = true;
            }
        }
    }

    fn set_hidden_from_sharing(&mut self, is_hidden: bool) {
        unsafe { SetWindowDisplayAffinity(self.window, if is_hidden { WDA_EXCLUDEFROMCAPTURE } else { WDA_NONE }) };
    }

    fn hide(&mut self) {
        if self.shown {
            unsafe { ShowWindow(self.window, SW_HIDE) };
            self.shown = false;
        }
    }

    fn stay_on_top(&mut self) {
        if self.shown {
            unsafe { SetWindowPos(self.window, HWND_TOPMOST, 0, 0, 0, 0, SWP_NOACTIVATE | SWP_NOMOVE | SWP_NOSIZE) };
        }
    }
}

impl Drop for LayeredWindow {
    fn drop(&mut self) {
        unsafe {
            DestroyWindow(self.window);
            DeleteDC(self.surface);
            DeleteObject(self.bitmap as _);
        }
    }
}
