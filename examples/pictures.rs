mod desktop;
mod studio;

use desktop::Desktop;
use pc_weather::canvas::{palette, shape, Canvas, Picture};
use pc_weather::forecast::Weather;
use pc_weather::icon::{self, Face};
use pc_weather::sky::Scene;
use studio::{card, menu::menu, pointer, save, save_with, Movie, Shot, FOLDER, FRAMES_A_SECOND};

const TILE: (i32, i32) = (800, 500);
const SLICE_LEAN: f32 = 0.14;
const SLICES: [(Weather, &str, &str); 6] = [
    (Weather::Storm, "Storm", "processor maxed"),
    (Weather::Rain, "Rain", "memory filling up"),
    (Weather::Snow, "Snow", "you walked away"),
    (Weather::Fog, "Fog", "busy disk"),
    (Weather::Sun, "Sun", "all good"),
    (Weather::Wind, "Wind", "big download"),
];

fn tiles() {
    let plain = [
        ("sun", Weather::Sun),
        ("rain", Weather::Rain),
        ("storm", Weather::Storm),
        ("snow", Weather::Snow),
        ("wind", Weather::Wind),
        ("fog", Weather::Fog),
    ];
    let plain = plain.map(|(name, weather)| (name, 1.0, Scene::of(weather)));
    let rare = [
        ("rainbow", 0.8, Scene { has_rainbow: true, ..Scene::of(Weather::Sun) }),
        ("night", 1.0, Scene { is_night: true, ..Scene::of(Weather::Sun) }),
    ];
    for (name, scale, scene) in plain.into_iter().chain(rare) {
        let mut shot = Shot::new(TILE.0, TILE.1, 1.0, scene);
        shot.resize_sky(TILE.0, scale);
        shot.settle(0..TILE.0 as usize);
        save(&format!("{name}.png"), &shot.frame());
    }
}

fn slice_edge(width: i32, height: i32, index: usize, y: i32) -> f32 {
    (index as i32 * width / SLICES.len() as i32) as f32 + (height / 2 - y) as f32 * SLICE_LEAN
}

fn sliced(width: i32, height: i32) -> Picture {
    let slice = width / SLICES.len() as i32;
    let mut all = Picture::draw(width, height, |_| {});
    for (index, (weather, _, _)) in SLICES.iter().enumerate() {
        let mut shot = Shot::new(width, height, 1.0, Scene::of(*weather));
        if *weather == Weather::Sun {
            shot.resize_sky(width * 15 / 16, 1.0);
        }
        let start = index as i32 * slice;
        shot.settle((start + slice / 10) as usize..(start + slice * 9 / 10) as usize);
        let part = shot.frame();
        for y in 0..height {
            let from = if index == 0 { 0 } else { slice_edge(width, height, index, y) as i32 };
            let is_last = index == SLICES.len() - 1;
            let to = if is_last { width } else { slice_edge(width, height, index + 1, y) as i32 };
            let row = (y * width) as usize;
            let span = row + from.max(0) as usize..row + to.min(width) as usize;
            all.pixels[span.clone()].copy_from_slice(&part.pixels[span]);
        }
    }
    let mut canvas = Canvas::new(&mut all.pixels, width, height);
    for index in 1..SLICES.len() {
        let top = (slice_edge(width, height, index, 0), 0.0);
        let bottom = (slice_edge(width, height, index, height), height as f32);
        canvas.fill((bottom.0, 0.0, top.0, bottom.1), palette::MIST, 0.9, |point| {
            shape::capsule(point, top, bottom, 1.5)
        });
    }
    all
}

fn hero() {
    let (width, height) = (1920, 720);
    let mut hero = sliced(width, height);
    let desktop = Desktop::new(width, height, 1.0);
    let mut canvas = Canvas::new(&mut hero.pixels, width, height);
    for (index, (weather, name, why)) in SLICES.iter().enumerate() {
        let (left, top) = (index as f32 * 320.0 + 40.0, 192.0);
        card(&mut canvas, (left, top), (216.0, 60.0), 16.0);
        canvas.stamp(&icon::picture(Face::Weather(*weather), 40), left as i32 + 10, top as i32 + 10);
        desktop.write(&mut canvas, name, (left + 58.0, top + 29.0), 22.0, palette::INK);
        desktop.write(&mut canvas, why, (left + 58.0, top + 48.0), 15.0, palette::EDGE);
    }
    save("hero.png", &hero);
}

fn social() {
    let (width, height) = (1280, 640);
    let mut picture = sliced(width, height);
    let desktop = Desktop::new(width, height, 1.0);
    let mut canvas = Canvas::new(&mut picture.pixels, width, height);
    card(&mut canvas, (150.0, 190.0), (980.0, 260.0), 36.0);
    desktop.write(&mut canvas, "PC Weather", (420.0, 318.0), 108.0, palette::INK);
    let line = "Your desktop gets weather from your PC";
    desktop.write(&mut canvas, line, (426.0, 386.0), 33.0, palette::EDGE);
    let overlay = "[1:v]scale=208:208:flags=lanczos[mark];[0:v][mark]overlay=188:216:format=rgb";
    let options = ["-filter_complex", overlay, "-frames:v", "1", "-pix_fmt", "rgb24"];
    save_with("social.png", &picture, &["-i", "assets/icon-256.png"], &options);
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
    let mut shot = Shot::new(width, height, 1.0, Scene::of(Weather::Snow));
    shot.sky.let_snow_lie(1100.0);
    shot.pass(25.0);
    let dragged = shot.desktop.windows.iter().position(|window| window.title == "Seed order").expect("a window");
    let home = shot.desktop.windows[dragged];
    let grip = (home.left + home.width * 0.45, home.top + 14.0);
    let floor = shot.desktop.floor() as f32;
    let (rest, sweep_from, sweep_to) = ((880.0, 130.0), (40.0, floor - 12.0), (920.0, floor - 12.0));
    let mut movie = Movie::moving("snow.webp", (width, height));
    for step in 0..150 {
        let time = step as f32 / FRAMES_A_SECOND;
        let shift = shaken(time - 1.2);
        let cursor = match time {
            t if t < 1.2 => glide(rest, grip, t / 1.0),
            t if t < 3.8 => (grip.0 + shift, grip.1),
            t if t < 5.0 => glide(grip, sweep_from, (t - 3.8) / 1.0),
            t => glide(sweep_from, sweep_to, (t - 5.0) / 1.6),
        };
        shot.desktop.windows[dragged].left = home.left + shift;
        shot.sky.set_ledges(shot.desktop.ledges());
        shot.play_one_frame(Some(cursor));
        let mut picture = shot.frame();
        pointer(&mut picture, cursor);
        movie.add(&picture);
    }
    movie.finish();
}

fn storm_then_rainbow() {
    let (width, height) = (800, 450);
    let calm = Scene { is_showing: false, ..Scene::of(Weather::Sun) };
    let mut shot = Shot::new(width, height, 1.0, calm.clone());
    let caption = Some("kite is using 71% of the processor".into());
    let acts = [
        (0.6, calm.clone()),
        (5.2, Scene { caption, ..Scene::of(Weather::Storm) }),
        (4.6, Scene { has_rainbow: true, ..Scene::of(Weather::Sun) }),
        (2.2, calm),
    ];
    shot.resize_sky(width, 0.9);
    let mut movie = Movie::fading("storm.webp", (width, height));
    for (seconds, scene) in acts {
        shot.scene = scene;
        for _ in 0..(seconds * FRAMES_A_SECOND) as i32 {
            shot.play_one_frame(None);
            movie.add(&shot.frame());
        }
    }
    movie.finish();
}

fn main() {
    std::fs::create_dir_all(FOLDER).expect("the pictures folder can be made");
    tiles();
    hero();
    social();
    menu();
    knocked_off();
    storm_then_rainbow();
}
