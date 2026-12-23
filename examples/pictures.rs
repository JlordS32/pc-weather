mod desktop;

use desktop::Desktop;
use pc_weather::canvas::{palette, shape, Area, Canvas, Picture, Rgb};
use pc_weather::forecast::Weather;
use pc_weather::icon::{self, Face};
use pc_weather::sky::{Scene, Sky};
use std::io::Write;
use std::ops::Range;
use std::process::{Command, Stdio};

const FOLDER: &str = "docs/pictures";
const FRAME: f32 = 1.0 / 30.0;
const WIDTH: i32 = 1280;
const HEIGHT: i32 = 720;

struct Shot {
    desktop: Desktop,
    sky: Sky,
    scene: Scene,
    pixels: Vec<u32>,
}

impl Shot {
    fn new(width: i32, height: i32, sky_width: i32, scene: Scene) -> Self {
        let mut desktop = Desktop::new(width, height, 1.0);
        desktop.is_night = scene.is_night;
        let mut sky = Sky::new(sky_width, desktop.floor(), 1.0, 11);
        sky.set_ledges(desktop.ledges());
        let pixels = vec![0; (width * desktop.floor()) as usize];
        Self { desktop, sky, scene, pixels }
    }

    fn pass(&mut self, seconds: f32) {
        for _ in 0..(seconds / FRAME) as i32 {
            self.sky.step(FRAME, &self.scene, None);
        }
    }

    fn settle(&mut self, columns: Range<usize>) {
        match self.scene.weather {
            Weather::Snow => {
                self.sky.let_snow_lie(500.0);
                self.pass(30.0);
            }
            Weather::Storm => {
                self.pass(6.0);
                self.wait_for(columns, 230, 250, |[blue, green, red, _]| {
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

    fn frame(&mut self) -> Picture {
        self.paint_sky();
        self.desktop.show(self.scene.weather, &self.pixels)
    }
}

struct Movie(std::process::Child);

impl Movie {
    fn new(name: &str, width: i32, height: i32, options: &[&str]) -> Self {
        let size = format!("{width}x{height}");
        let child = Command::new("ffmpeg")
            .args(["-v", "error", "-y", "-f", "rawvideo", "-pix_fmt", "bgr0", "-s", &size, "-r", "20", "-i", "-"])
            .args(options)
            .arg(format!("{FOLDER}/{name}"))
            .stdin(Stdio::piped())
            .spawn()
            .expect("ffmpeg is installed");
        Self(child)
    }

    fn add(&mut self, picture: &Picture) {
        let bytes: Vec<u8> = picture.pixels.iter().flat_map(|pixel| pixel.to_le_bytes()).collect();
        self.0.stdin.as_mut().expect("ffmpeg takes frames").write_all(&bytes).expect("ffmpeg is reading");
    }

    fn finish(mut self) {
        drop(self.0.stdin.take());
        assert!(self.0.wait().expect("ffmpeg finishes").success());
    }
}

fn save(name: &str, picture: &Picture) {
    let mut still = Movie::new(name, picture.width, picture.height, &["-frames:v", "1"]);
    still.add(picture);
    still.finish();
}

fn stills() {
    let captioned = [
        ("sun", Weather::Sun, None),
        ("rain", Weather::Rain, Some("Memory is 91% full, mostly kite")),
        ("storm", Weather::Storm, Some("kite is using 71% of the processor")),
        ("snow", Weather::Snow, None),
        ("wind", Weather::Wind, Some("18 MB a second is flying by")),
        ("fog", Weather::Fog, Some("The disk is flat out")),
    ];
    let plain = captioned
        .map(|(name, weather, caption)| (name, Scene { caption: caption.map(String::from), ..Scene::of(weather) }));
    let rare = [
        ("rainbow", Scene { has_rainbow: true, ..Scene::of(Weather::Sun) }),
        ("night", Scene { is_night: true, ..Scene::of(Weather::Sun) }),
    ];
    for (name, scene) in plain.into_iter().chain(rare) {
        let mut shot = Shot::new(WIDTH, HEIGHT, WIDTH, scene);
        shot.settle(0..WIDTH as usize);
        save(&format!("{name}.png"), &shot.frame());
    }
}

fn hero() {
    let (width, height, slice, lean) = (1920, 720, 320, 0.14);
    let slices = [
        (Weather::Storm, "Storm", "processor maxed"),
        (Weather::Rain, "Rain", "memory filling up"),
        (Weather::Snow, "Snow", "you walked away"),
        (Weather::Fog, "Fog", "busy disk"),
        (Weather::Sun, "Sun", "all good"),
        (Weather::Wind, "Wind", "big download"),
    ];
    let edge = |index: usize, y: i32| (index as i32 * slice) as f32 + (height / 2 - y) as f32 * lean;
    let mut hero = Picture::draw(width, height, |_| {});
    for (index, (weather, _, _)) in slices.iter().enumerate() {
        let sky_width = if *weather == Weather::Sun { width * 15 / 16 } else { width };
        let mut shot = Shot::new(width, height, width, Scene::of(*weather));
        if sky_width != width {
            shot.sky = Sky::new(sky_width, shot.desktop.floor(), 1.0, 11);
        }
        shot.settle((index * 320 + 30)..(index * 320 + 290));
        let part = shot.frame();
        for y in 0..height {
            let from = if index == 0 { 0 } else { edge(index, y) as i32 };
            let to = if index == slices.len() - 1 { width } else { edge(index + 1, y) as i32 };
            let row = (y * width) as usize;
            let span = row + from.max(0) as usize..row + to.min(width) as usize;
            hero.pixels[span.clone()].copy_from_slice(&part.pixels[span]);
        }
    }
    label_slices(&mut hero, &slices, edge);
    save("hero.png", &hero);
}

fn label_slices(hero: &mut Picture, slices: &[(Weather, &str, &str)], edge: impl Fn(usize, i32) -> f32) {
    let (width, height) = (hero.width, hero.height);
    let desktop = Desktop::new(width, height, 1.0);
    let mut canvas = Canvas::new(&mut hero.pixels, width, height);
    for index in 1..slices.len() {
        let (top, bottom) = ((edge(index, 0), 0.0), (edge(index, height), height as f32));
        let bounds = (bottom.0, 0.0, top.0, bottom.1);
        canvas.fill(bounds, palette::MIST, 0.9, |point| shape::capsule(point, top, bottom, 1.5));
    }
    for (index, (weather, name, why)) in slices.iter().enumerate() {
        let (left, top) = (index as f32 * 320.0 + 40.0, 176.0);
        let middle = (left + 108.0, top + 30.0);
        let card = |point| shape::rounded_box(point, middle, (108.0, 30.0), 16.0);
        let bounds = (left, top, left + 216.0, top + 60.0);
        canvas.fill((left, top, left + 216.0, top + 66.0), palette::INK, 0.3, |(x, y)| card((x, y - 5.0)));
        canvas.inked(bounds, palette::MIST, palette::INK, 2.4, card);
        canvas.stamp(&icon::picture(Face::Weather(*weather), 40), left as i32 + 10, top as i32 + 10);
        desktop.write(&mut canvas, name, (left + 58.0, top + 29.0), 22.0, palette::INK);
        desktop.write(&mut canvas, why, (left + 58.0, top + 48.0), 15.0, palette::EDGE);
    }
}

fn pointer(picture: &mut Picture, (x, y): (f32, f32)) {
    let (width, height) = (picture.width, picture.height);
    let mut canvas = Canvas::new(&mut picture.pixels, width, height);
    let corners = [(0.0, 0.0), (0.0, 19.0), (4.5, 15.0), (8.0, 22.0), (11.5, 20.5), (8.0, 13.5), (14.0, 13.5)]
        .map(|(dx, dy)| (x + dx, y + dy));
    canvas.inked((x, y, x + 14.0, y + 22.0), Rgb(255, 255, 255), palette::INK, 1.6, |point| {
        shape::polygon(point, &corners)
    });
}

fn glide(from: (f32, f32), to: (f32, f32), part: f32) -> (f32, f32) {
    let part = part.clamp(0.0, 1.0);
    let eased = part * part * (3.0 - 2.0 * part);
    (from.0 + (to.0 - from.0) * eased, from.1 + (to.1 - from.1) * eased)
}

fn shaken(time: f32) -> f32 {
    let path = [(0.0, 0.0), (0.7, -90.0), (1.2, 40.0), (1.7, -120.0), (2.6, 0.0)];
    let step = path.windows(2).find(|step| time < step[1].0);
    let Some(step) = step else { return 0.0 };
    glide((step[0].1, 0.0), (step[1].1, 0.0), (time - step[0].0) / (step[1].0 - step[0].0)).0
}

fn knocked_off() {
    let (width, height) = (960, 540);
    let mut shot = Shot::new(width, height, width, Scene::of(Weather::Snow));
    shot.sky.let_snow_lie(1100.0);
    shot.pass(25.0);
    let dragged = shot.desktop.windows.iter().position(|window| window.title == "Seed order").expect("a window");
    let home = shot.desktop.windows[dragged];
    let grip = (home.left + home.width * 0.45, home.top + 14.0);
    let floor = shot.desktop.floor() as f32;
    let (rest, sweep_from, sweep_to) = ((880.0, 130.0), (40.0, floor - 12.0), (920.0, floor - 12.0));
    let options = ["-c:v", "libwebp_anim", "-loop", "0", "-quality", "72", "-compression_level", "6"];
    let mut movie = Movie::new("snow.webp", width, height, &options);
    for step in 0..150 {
        let time = step as f32 / 20.0;
        let shift = shaken(time - 1.2);
        let cursor = match time {
            t if t < 1.2 => glide(rest, grip, t / 1.0),
            t if t < 3.8 => (grip.0 + shift, grip.1),
            t if t < 5.0 => glide(grip, sweep_from, (t - 3.8) / 1.0),
            t => glide(sweep_from, sweep_to, (t - 5.0) / 1.6),
        };
        shot.desktop.windows[dragged].left = home.left + shift;
        shot.sky.set_ledges(shot.desktop.ledges());
        for _ in 0..2 {
            shot.sky.step(0.025, &shot.scene, Some(cursor));
        }
        let mut picture = shot.frame();
        pointer(&mut picture, cursor);
        movie.add(&picture);
    }
    movie.finish();
}

fn main() {
    std::fs::create_dir_all(FOLDER).expect("the pictures folder can be made");
    stills();
    hero();
    knocked_off();
}
