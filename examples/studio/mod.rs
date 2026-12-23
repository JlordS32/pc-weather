pub mod menu;

use crate::desktop::Desktop;
use pc_weather::canvas::{palette, shape, Area, Canvas, Picture, Rgb};
use pc_weather::forecast::Weather;
use pc_weather::sky::{Scene, Sky};
use std::io::Write;
use std::ops::Range;
use std::process::{Command, Stdio};

pub const FOLDER: &str = "docs/pictures";
pub const FRAMES_A_SECOND: f32 = 20.0;
const FRAME: f32 = 1.0 / 30.0;

pub struct Shot {
    pub desktop: Desktop,
    pub sky: Sky,
    pub scene: Scene,
    pixels: Vec<u32>,
}

impl Shot {
    pub fn new(width: i32, height: i32, scale: f32, scene: Scene) -> Self {
        let mut desktop = Desktop::new(width, height, scale);
        desktop.is_night = scene.is_night;
        let mut sky = Sky::new(width, desktop.floor(), scale, 11);
        sky.set_ledges(desktop.ledges());
        let pixels = vec![0; (width * desktop.floor()) as usize];
        Self { desktop, sky, scene, pixels }
    }

    pub fn resize_sky(&mut self, width: i32, scale: f32) {
        self.sky = Sky::new(width, self.desktop.floor(), scale, 11);
        self.sky.set_ledges(self.desktop.ledges());
    }

    pub fn pass(&mut self, seconds: f32) {
        for _ in 0..(seconds / FRAME) as i32 {
            self.sky.step(FRAME, &self.scene, None);
        }
    }

    pub fn play_one_frame(&mut self, cursor: Option<(f32, f32)>) {
        for _ in 0..2 {
            self.sky.step(0.5 / FRAMES_A_SECOND, &self.scene, cursor);
        }
    }

    pub fn settle(&mut self, columns: Range<usize>) {
        match self.scene.weather {
            Weather::Snow => {
                self.sky.let_snow_lie(500.0);
                self.pass(30.0);
            }
            Weather::Storm => {
                self.pass(6.0);
                let below_the_clouds = self.desktop.floor() as usize / 3;
                self.wait_for(columns, below_the_clouds, 160, |[blue, green, red, _]| {
                    red > 235 && (180..225).contains(&green) && blue < 110
                });
                self.pass(0.22);
            }
            Weather::Wind => {
                self.pass(8.0);
                let least = columns.len() * 4;
                self.wait_for(columns, 0, least, |[_, _, _, alpha]| alpha > 220);
            }
            _ => self.pass(10.0),
        }
    }

    fn wait_for(&mut self, columns: Range<usize>, from_row: usize, least: usize, matches: impl Fn([u8; 4]) -> bool) {
        let width = self.desktop.width as usize;
        for _ in 0..1800 {
            self.pass(FRAME);
            self.paint_sky();
            let rows = self.pixels.chunks(width).skip(from_row);
            let found = rows.flat_map(|row| &row[columns.clone()]).filter(|pixel| matches(pixel.to_le_bytes()));
            if found.count() > least {
                return;
            }
        }
    }

    fn paint_sky(&mut self) {
        let (width, floor) = (self.desktop.width, self.desktop.floor());
        let mut canvas = Canvas::new(&mut self.pixels, width, floor);
        canvas.clear(Area { left: 0, top: 0, right: width, bottom: floor });
        self.sky.draw(&mut canvas);
    }

    pub fn frame(&mut self) -> Picture {
        self.paint_sky();
        self.desktop.show(self.scene.weather, &self.pixels)
    }
}

pub struct Movie(std::process::Child);

impl Movie {
    fn new(name: &str, (width, height): (i32, i32), inputs: &[&str], options: &[&str]) -> Self {
        let size = format!("{width}x{height}");
        let rate = FRAMES_A_SECOND.to_string();
        let child = Command::new("ffmpeg")
            .args(["-v", "error", "-y", "-f", "rawvideo", "-pix_fmt", "bgr0", "-s", &size, "-r", &rate, "-i", "-"])
            .args(inputs)
            .args(options)
            .arg(format!("{FOLDER}/{name}"))
            .stdin(Stdio::piped())
            .spawn()
            .expect("ffmpeg is installed");
        Self(child)
    }

    pub fn moving(name: &str, size: (i32, i32)) -> Self {
        Self::new(name, size, &[], &["-c:v", "libwebp_anim", "-loop", "0", "-quality", "74", "-compression_level", "6"])
    }

    pub fn fading(name: &str, size: (i32, i32)) -> Self {
        let whole_frames = ["-vf", "fps=16", "-c:v", "libwebp", "-loop", "0"];
        let options = [&whole_frames[..], &["-quality", "68", "-compression_level", "6"]].concat();
        Self::new(name, size, &[], &options)
    }

    pub fn add(&mut self, picture: &Picture) {
        let bytes: Vec<u8> = picture.pixels.iter().flat_map(|pixel| pixel.to_le_bytes()).collect();
        self.0.stdin.as_mut().expect("ffmpeg takes frames").write_all(&bytes).expect("ffmpeg is reading");
    }

    pub fn finish(mut self) {
        drop(self.0.stdin.take());
        assert!(self.0.wait().expect("ffmpeg finishes").success());
    }
}

pub fn save(name: &str, picture: &Picture) {
    save_with(name, picture, &[], &["-frames:v", "1", "-pix_fmt", "rgb24"]);
}

pub fn save_with(name: &str, picture: &Picture, inputs: &[&str], options: &[&str]) {
    let mut still = Movie::new(name, (picture.width, picture.height), inputs, options);
    still.add(picture);
    still.finish();
}

pub fn card(canvas: &mut Canvas, (left, top): shape::Point, (wide, tall): shape::Point, corner: f32) {
    let middle = (left + wide / 2.0, top + tall / 2.0);
    let body = |point| shape::rounded_box(point, middle, (wide / 2.0, tall / 2.0), corner);
    let below = (left, top, left + wide, top + tall + 8.0);
    canvas.fill(below, palette::INK, 0.3, |(x, y)| body((x, y - 6.0)));
    canvas.inked((left, top, left + wide, top + tall), palette::MIST, palette::INK, 2.4, body);
}

pub fn pointer(picture: &mut Picture, (x, y): shape::Point) {
    let (width, height) = (picture.width, picture.height);
    let mut canvas = Canvas::new(&mut picture.pixels, width, height);
    let corners = [(0.0, 0.0), (0.0, 19.0), (4.5, 15.0), (8.0, 22.0), (11.5, 20.5), (8.0, 13.5), (14.0, 13.5)]
        .map(|(dx, dy)| (x + dx, y + dy));
    canvas.inked((x, y, x + 14.0, y + 22.0), Rgb(255, 255, 255), palette::INK, 1.6, |point| {
        shape::polygon(point, &corners)
    });
}
