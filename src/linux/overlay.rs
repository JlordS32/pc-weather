use super::display::Display;
use pc_weather::canvas::{Area, Canvas};
use pc_weather::desk::{Overlay, Screen};
use std::error::Error;
use std::os::fd::{AsRawFd, FromRawFd, OwnedFd};
use std::rc::Rc;
use x11rb::connection::{Connection, RequestConnection};
use x11rb::protocol::shape::SK;
use x11rb::protocol::shm::{self, ConnectionExt as _};
use x11rb::protocol::xfixes::ConnectionExt as _;
use x11rb::protocol::xproto::{
    AtomEnum, ColormapAlloc, ConfigureWindowAux, ConnectionExt as _, CreateGCAux, CreateWindowAux, Gcontext,
    ImageFormat, PropMode, StackMode, VisualClass, Visualid, Window, WindowClass,
};
use x11rb::wrapper::ConnectionExt as _;

const DEPTH: u8 = 32;
const NEVER_BYPASS: u32 = 2;
const LARGEST_PARCEL: usize = 200_000;

pub struct GlassWindow {
    display: Rc<Display>,
    screen: Screen,
    window: Window,
    colormap: u32,
    pen: Gcontext,
    pixels: Pixels,
    drawn: Area,
    is_shown: bool,
}

enum Pixels {
    Shared { start: *mut u32, length: usize, segment: shm::Seg },
    Own(Vec<u32>),
}

impl GlassWindow {
    pub fn new(display: Rc<Display>, screen: Screen) -> Result<Self, Box<dyn Error>> {
        let link = &display.link;
        let visual = see_through_visual(&display).ok_or("this display has no see-through windows")?;
        let (window, colormap, pen) = (link.generate_id()?, link.generate_id()?, link.generate_id()?);
        link.create_colormap(ColormapAlloc::NONE, colormap, display.root.root, visual)?;
        let look = CreateWindowAux::new().background_pixel(0).border_pixel(0).colormap(colormap).override_redirect(1);
        let (x, y, width, height) = (screen.x as i16, screen.y as i16, screen.width as u16, screen.height as u16);
        let kind = WindowClass::INPUT_OUTPUT;
        link.create_window(DEPTH, window, display.root.root, x, y, width, height, 0, kind, visual, &look)?.check()?;
        link.create_gc(pen, window, &CreateGCAux::new().graphics_exposures(0))?;
        introduce(&display, window)?;
        let_clicks_through(&display, window)?;
        let pixels = Pixels::new(&display, (screen.width * screen.height) as usize);
        Ok(Self { display, screen, window, colormap, pen, pixels, drawn: Area::NOTHING, is_shown: false })
    }

    fn send(&self, area: Area) -> Result<(), Box<dyn Error>> {
        let link = &self.display.link;
        let (left, top) = (area.left as i16, area.top as i16);
        let (width, height) = ((area.right - area.left) as u16, (area.bottom - area.top) as u16);
        let format = ImageFormat::Z_PIXMAP;
        match &self.pixels {
            Pixels::Shared { segment, .. } => {
                let (whole_width, whole_height) = (self.screen.width as u16, self.screen.height as u16);
                link.shm_put_image(
                    self.window,
                    self.pen,
                    whole_width,
                    whole_height,
                    left as u16,
                    top as u16,
                    width,
                    height,
                    left,
                    top,
                    DEPTH,
                    format.into(),
                    false,
                    *segment,
                    0,
                )?;
            }
            Pixels::Own(pixels) => {
                let rows_at_once = (LARGEST_PARCEL / (width as usize * 4)).max(1);
                let rows: Vec<usize> = (area.top as usize..area.bottom as usize).collect();
                for rows in rows.chunks(rows_at_once) {
                    let row_start = |row: usize| row * self.screen.width as usize + area.left as usize;
                    let bytes: Vec<u8> = rows
                        .iter()
                        .flat_map(|row| &pixels[row_start(*row)..row_start(*row) + width as usize])
                        .flat_map(|pixel| pixel.to_ne_bytes())
                        .collect();
                    let (tall, first) = (rows.len() as u16, rows[0] as i16);
                    link.put_image(format, self.window, self.pen, width, tall, left, first, 0, DEPTH, &bytes)?;
                }
            }
        }
        link.sync()?;
        Ok(())
    }
}

impl Overlay for GlassWindow {
    fn paint(&mut self, draw: &mut dyn FnMut(&mut Canvas)) {
        let mut canvas = Canvas::new(self.pixels.all(), self.screen.width, self.screen.height);
        canvas.clear(self.drawn);
        draw(&mut canvas);
        let touched = canvas.touched;
        let changed = self.drawn.with(touched);
        self.drawn = touched;
        if !self.is_shown {
            self.display.link.map_window(self.window).ok();
            self.is_shown = true;
            self.stay_on_top();
        }
        if !changed.is_nothing() {
            self.send(changed).ok();
        }
    }

    fn hide(&mut self) {
        if self.is_shown {
            self.display.link.unmap_window(self.window).ok();
            self.display.link.flush().ok();
            self.is_shown = false;
        }
    }

    fn stay_on_top(&mut self) {
        if self.is_shown {
            let above = ConfigureWindowAux::new().stack_mode(StackMode::ABOVE);
            self.display.link.configure_window(self.window, &above).ok();
        }
    }

    fn set_hidden_from_sharing(&mut self, _: bool) {}
}

impl Drop for GlassWindow {
    fn drop(&mut self) {
        let link = &self.display.link;
        if let Pixels::Shared { segment, .. } = self.pixels {
            link.shm_detach(segment).ok();
        }
        link.free_gc(self.pen).ok();
        link.destroy_window(self.window).ok();
        link.free_colormap(self.colormap).ok();
        link.flush().ok();
    }
}

impl Pixels {
    fn new(display: &Display, length: usize) -> Self {
        Self::shared(display, length).unwrap_or_else(|| Self::Own(vec![0; length]))
    }

    fn shared(display: &Display, length: usize) -> Option<Self> {
        let link = &display.link;
        link.extension_information(shm::X11_EXTENSION_NAME).ok()??;
        let version = link.shm_query_version().ok()?.reply().ok()?;
        if (version.major_version, version.minor_version) < (1, 2) {
            return None;
        }
        let bytes = length * 4;
        unsafe {
            let raw = libc::memfd_create(c"pc-weather".as_ptr(), libc::MFD_CLOEXEC);
            if raw < 0 {
                return None;
            }
            let file = OwnedFd::from_raw_fd(raw);
            if libc::ftruncate(file.as_raw_fd(), bytes as libc::off_t) != 0 {
                return None;
            }
            let access = libc::PROT_READ | libc::PROT_WRITE;
            let start = libc::mmap(std::ptr::null_mut(), bytes, access, libc::MAP_SHARED, file.as_raw_fd(), 0);
            if start == libc::MAP_FAILED {
                return None;
            }
            let segment = link.generate_id().ok();
            let is_attached = segment.is_some_and(|segment| {
                let asked = link.shm_attach_fd(segment, file, true);
                asked.is_ok_and(|cookie| cookie.check().is_ok())
            });
            match segment.filter(|_| is_attached) {
                Some(segment) => Some(Self::Shared { start: start as *mut u32, length, segment }),
                None => {
                    libc::munmap(start, bytes);
                    None
                }
            }
        }
    }

    fn all(&mut self) -> &mut [u32] {
        match self {
            Self::Shared { start, length, .. } => unsafe { std::slice::from_raw_parts_mut(*start, *length) },
            Self::Own(pixels) => pixels,
        }
    }
}

impl Drop for Pixels {
    fn drop(&mut self) {
        if let Self::Shared { start, length, .. } = self {
            unsafe { libc::munmap(*start as *mut _, *length * 4) };
        }
    }
}

fn see_through_visual(display: &Display) -> Option<Visualid> {
    let depths = display.root.allowed_depths.iter().filter(|depth| depth.depth == DEPTH);
    let mut visuals = depths.flat_map(|depth| &depth.visuals);
    let fits = |class, red| class == VisualClass::TRUE_COLOR && red == 0x00ff_0000;
    visuals.find(|visual| fits(visual.class, visual.red_mask)).map(|visual| visual.visual_id)
}

fn introduce(display: &Display, window: Window) -> Result<(), Box<dyn Error>> {
    let (link, atoms) = (&display.link, &display.atoms);
    let mode = PropMode::REPLACE;
    link.change_property8(mode, window, AtomEnum::WM_CLASS, AtomEnum::STRING, b"pc-weather\0PcWeather\0")?;
    link.change_property8(mode, window, atoms._NET_WM_NAME, atoms.UTF8_STRING, b"PC Weather")?;
    let kind = [atoms._NET_WM_WINDOW_TYPE_NOTIFICATION];
    link.change_property32(mode, window, atoms._NET_WM_WINDOW_TYPE, AtomEnum::ATOM, &kind)?;
    let bypass = atoms._NET_WM_BYPASS_COMPOSITOR;
    link.change_property32(mode, window, bypass, AtomEnum::CARDINAL, &[NEVER_BYPASS])?;
    Ok(())
}

fn let_clicks_through(display: &Display, window: Window) -> Result<(), Box<dyn Error>> {
    let link = &display.link;
    let nowhere = link.generate_id()?;
    link.xfixes_create_region(nowhere, &[])?;
    link.xfixes_set_window_shape_region(window, SK::INPUT, 0, 0, nowhere)?.check()?;
    link.xfixes_destroy_region(nowhere)?;
    Ok(())
}
