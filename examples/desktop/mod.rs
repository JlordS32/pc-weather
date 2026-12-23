use fontdue::{Font, FontSettings};
use pc_weather::canvas::{shape, Canvas, Picture, Rgb};
use pc_weather::forecast::Weather;
use pc_weather::icon::{self, Face};
use pc_weather::ledges::{self, Frame};
use pc_weather::sky::Ledge;

const FONT: &[u8] = include_bytes!("../../assets/font/Nunito-Bold-subset.ttf");
const TASKBAR: f32 = 48.0;
const TITLE_BAR: f32 = 36.0;

#[derive(Clone, Copy)]
pub enum Kind {
    Page,
    Code,
    Board,
}

#[derive(Clone, Copy)]
pub struct Window {
    pub id: u64,
    pub left: f32,
    pub top: f32,
    pub width: f32,
    pub height: f32,
    pub title: &'static str,
    pub kind: Kind,
}

pub struct Desktop {
    pub width: i32,
    pub height: i32,
    pub scale: f32,
    pub windows: Vec<Window>,
    pub is_night: bool,
    font: Font,
}

impl Desktop {
    pub fn new(width: i32, height: i32, scale: f32) -> Self {
        let font = Font::from_bytes(FONT, FontSettings::default()).expect("the bundled font is readable");
        let (wide, tall) = (width as f32, height as f32 - TASKBAR * scale);
        let at = |id, title, kind, (left, top, width, height): (f32, f32, f32, f32)| Window {
            id,
            title,
            kind,
            left: left * wide,
            top: top * tall,
            width: width * wide,
            height: height * tall,
        };
        let windows = vec![
            at(3, "Allotment plan", Kind::Board, (0.33, 0.67, 0.27, 0.27)),
            at(1, "Seed order", Kind::Page, (0.53, 0.34, 0.39, 0.52)),
            at(2, "kite.rs", Kind::Code, (0.07, 0.47, 0.37, 0.44)),
        ];
        Self { width, height, scale, windows, is_night: false, font }
    }

    pub fn floor(&self) -> i32 {
        self.height - (TASKBAR * self.scale) as i32
    }

    pub fn ledges(&self) -> Vec<Ledge> {
        let frames: Vec<Frame> = self
            .windows
            .iter()
            .map(|window| Frame {
                is_fullscreen: false,
                id: window.id,
                left: window.left as i32,
                top: window.top as i32,
                right: (window.left + window.width) as i32,
                bottom: (window.top + window.height) as i32,
            })
            .collect();
        ledges::find(&frames, self.width, self.floor(), (60.0 * self.scale) as i32)
    }

    pub fn show(&self, weather: Weather, sky: &[u32]) -> Picture {
        let mut picture = Picture::draw(self.width, self.height, |canvas| {
            self.paint_wallpaper(canvas);
            for window in self.windows.iter().rev() {
                self.paint_window(canvas, window);
            }
            self.paint_taskbar(canvas, weather);
        });
        for (pixel, over) in picture.pixels.iter_mut().zip(sky) {
            let keep = 255 - (over >> 24);
            let blend =
                |shift: u32| (((*pixel >> shift) & 255) * keep / 255 + ((over >> shift) & 255)).min(255) << shift;
            *pixel = 0xff000000 | blend(16) | blend(8) | blend(0);
        }
        picture
    }

    pub fn measure(&self, text: &str, size: f32) -> f32 {
        text.chars().map(|letter| self.font.metrics(letter, size * self.scale).advance_width).sum()
    }

    pub fn write(&self, canvas: &mut Canvas, text: &str, (left, base): (f32, f32), size: f32, color: Rgb) {
        let mut x = left;
        for letter in text.chars() {
            let (metrics, cover) = self.font.rasterize(letter, size * self.scale);
            let top = base - metrics.height as f32 - metrics.ymin as f32;
            for (index, cover) in cover.iter().enumerate() {
                let (column, row) = (index % metrics.width, index / metrics.width);
                let spot = (x as i32 + metrics.xmin + column as i32, top as i32 + row as i32);
                canvas.dot(spot.0, spot.1, color, *cover as f32 / 255.0);
            }
            x += metrics.advance_width;
        }
    }

    fn dusk(&self, color: Rgb) -> Rgb {
        color.mix(Rgb(12, 16, 42), if self.is_night { 0.62 } else { 0.0 })
    }

    fn paint_wallpaper(&self, canvas: &mut Canvas) {
        let (wide, tall) = (self.width as f32, self.height as f32);
        for y in 0..self.height {
            let color = self.dusk(Rgb(62, 98, 142).mix(Rgb(146, 176, 196), y as f32 / tall));
            for x in 0..self.width {
                canvas.dot(x, y, color, 1.0);
            }
        }
        let hills = [
            (0.72, 0.07, 1.3, 0.6, Rgb(92, 130, 156)),
            (0.82, 0.05, 2.1, 2.4, Rgb(64, 108, 124)),
            (0.92, 0.04, 1.6, 4.4, Rgb(44, 84, 98)),
        ];
        for (base, rise, waves, offset, color) in hills {
            for x in 0..self.width {
                let ridge = tall * (base - rise * (x as f32 / wide * waves * 3.1 + offset).sin());
                for y in ridge as i32..self.height {
                    canvas.dot(x, y, self.dusk(color), (y as f32 + 1.0 - ridge).min(1.0));
                }
            }
        }
    }

    fn paint_window(&self, canvas: &mut Canvas, window: &Window) {
        let scale = self.scale;
        let Window { left, top, width, height, kind, title, .. } = *window;
        let middle = (left + width / 2.0, top + height / 2.0);
        let body = |point: shape::Point| shape::rounded_box(point, middle, (width / 2.0, height / 2.0), 9.0 * scale);
        let bounds = (left, top, left + width, top + height);
        let around = (left - 24.0, top - 8.0, left + width + 24.0, top + height + 30.0);
        for spread in [18.0, 11.0, 5.0] {
            canvas.fill(around, Rgb(8, 14, 30), 0.09, |(x, y)| body((x, y - 8.0 * scale)) - spread * scale);
        }
        let (paper, bar, words) = match kind {
            Kind::Page => (Rgb(255, 255, 255), Rgb(240, 242, 246), Rgb(54, 60, 76)),
            Kind::Code => (Rgb(26, 29, 40), Rgb(38, 42, 56), Rgb(196, 202, 220)),
            Kind::Board => (Rgb(250, 248, 242), Rgb(236, 232, 222), Rgb(62, 60, 54)),
        };
        canvas.fill(bounds, paper, 1.0, body);
        canvas.fill(bounds, bar, 1.0, |point| body(point).max(point.1 - top - TITLE_BAR * scale));
        self.write(canvas, title, (left + 14.0 * scale, top + 23.0 * scale), 15.0, words);
        for index in 0..3 {
            let x = left + width - (18.0 + 22.0 * index as f32) * scale;
            canvas.disc(x, top + 18.0 * scale, 5.0 * scale, words, 0.35);
        }
        let inner = (left + 20.0 * scale, top + (TITLE_BAR + 20.0) * scale);
        let room = (width - 40.0 * scale, height - (TITLE_BAR + 36.0) * scale);
        match kind {
            Kind::Page => self.paint_page(canvas, inner, room),
            Kind::Code => self.paint_code(canvas, inner, room),
            Kind::Board => self.paint_board(canvas, inner, room),
        }
    }

    fn bar(&self, canvas: &mut Canvas, (left, top): shape::Point, (width, height): shape::Point, color: Rgb) {
        let middle = (left + width / 2.0, top + height / 2.0);
        canvas.fill((left, top, left + width, top + height), color, 1.0, |point| {
            shape::rounded_box(point, middle, (width / 2.0, height / 2.0), height.min(width) / 2.0)
        });
    }

    fn paint_page(&self, canvas: &mut Canvas, (left, top): shape::Point, (width, height): shape::Point) {
        let scale = self.scale;
        self.bar(canvas, (left, top), (width * 0.42, 14.0 * scale), Rgb(70, 78, 98));
        let rows = ((height - 36.0 * scale) / (22.0 * scale)).max(0.0) as i32;
        for row in 0..rows {
            let length = [0.92, 0.8, 0.87, 0.55, 0.0, 0.9, 0.74, 0.83, 0.4, 0.0][row as usize % 10];
            if length > 0.0 {
                let y = top + (36.0 + 22.0 * row as f32) * scale;
                self.bar(canvas, (left, y), (width * length, 8.0 * scale), Rgb(208, 212, 222));
            }
        }
    }

    fn paint_code(&self, canvas: &mut Canvas, (left, top): shape::Point, (width, height): shape::Point) {
        let scale = self.scale;
        let colors = [Rgb(150, 130, 220), Rgb(110, 180, 200), Rgb(214, 178, 110), Rgb(100, 108, 134)];
        for row in 0..(height / (19.0 * scale)).max(0.0) as usize {
            let indent = [0, 1, 2, 2, 3, 2, 1, 0, 0, 1][row % 10] as f32 * 22.0 * scale;
            let mut x = left + indent;
            for word in 0..[3, 2, 4, 1, 2, 3, 1, 0, 2, 3][row % 10] {
                let length = (28.0 + ((row * 37 + word * 53) % 60) as f32) * scale;
                if x + length < left + width {
                    let color = colors[(row + word) % colors.len()];
                    self.bar(canvas, (x, top + 19.0 * scale * row as f32), (length, 7.0 * scale), color);
                }
                x += length + 9.0 * scale;
            }
        }
    }

    fn paint_board(&self, canvas: &mut Canvas, (left, top): shape::Point, (width, height): shape::Point) {
        let gap = 10.0 * self.scale;
        let cell = ((width - gap * 3.0) / 4.0, (height - gap) / 2.0);
        let beds = [Rgb(168, 196, 140), Rgb(226, 190, 132), Rgb(196, 214, 164), Rgb(214, 160, 140)];
        for index in 0..8 {
            let spot = (left + (index % 4) as f32 * (cell.0 + gap), top + (index / 4) as f32 * (cell.1 + gap));
            let middle = (spot.0 + cell.0 / 2.0, spot.1 + cell.1 / 2.0);
            canvas.fill((spot.0, spot.1, spot.0 + cell.0, spot.1 + cell.1), beds[(index * 3) % 4], 1.0, |point| {
                shape::rounded_box(point, middle, (cell.0 / 2.0, cell.1 / 2.0), 6.0 * self.scale)
            });
        }
    }

    fn paint_taskbar(&self, canvas: &mut Canvas, weather: Weather) {
        let scale = self.scale;
        let floor = self.floor() as f32;
        for y in self.floor()..self.height {
            for x in 0..self.width {
                canvas.dot(x, y, Rgb(28, 34, 50), 1.0);
            }
        }
        let colors =
            [Rgb(120, 150, 210), Rgb(200, 160, 100), Rgb(130, 180, 140), Rgb(170, 140, 200), Rgb(150, 156, 176)];
        let start = self.width as f32 / 2.0 - 110.0 * scale;
        for (index, color) in colors.iter().enumerate() {
            let x = start + 46.0 * scale * index as f32;
            self.bar(canvas, (x, floor + 10.0 * scale), (28.0 * scale, 28.0 * scale), *color);
        }
        let tray = icon::picture(Face::at(weather, self.is_night), (22.0 * scale) as i32);
        canvas.stamp(&tray, self.width - (104.0 * scale) as i32, (floor + 13.0 * scale) as i32);
        let time = "14:20";
        let clock = (self.width as f32 - self.measure(time, 15.0) - 26.0 * scale, floor + 29.0 * scale);
        self.write(canvas, time, clock, 15.0, Rgb(226, 230, 244));
    }
}
