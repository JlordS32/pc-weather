mod desktop;

use desktop::Desktop;
use pc_weather::canvas::{Area, Canvas};
use pc_weather::forecast::Weather;
use pc_weather::sky::{Scene, Sky};
use std::io::Write;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let weather = Weather::from_name(&args[0]).unwrap();
    let number = |index: usize| args[index].parse::<i32>().unwrap();
    let (skip, frames, width, height) = (number(1), number(2), number(3), number(4));
    let has = |word: &str| args.iter().any(|arg| arg == word);
    let caption = args.iter().find_map(|arg| arg.strip_prefix("caption=")).map(String::from);
    let scene = Scene { is_night: has("night"), has_rainbow: has("rainbow"), caption, ..Scene::of(weather) };
    let desktop = Desktop::new(width, height, 1.0);
    let floor = desktop.floor();
    let mut sky = Sky::new(width, floor, desktop.scale, 11);
    sky.set_ledges(desktop.ledges());
    for _ in 0..skip * 30 {
        sky.step(1.0 / 30.0, &scene, None);
    }
    let mut pixels = vec![0; (width * floor) as usize];
    let mut out = std::io::stdout().lock();
    for _ in 0..frames {
        sky.step(1.0 / 30.0, &scene, None);
        let mut canvas = Canvas::new(&mut pixels, width, floor);
        canvas.clear(Area { left: 0, top: 0, right: width, bottom: floor });
        sky.draw(&mut canvas);
        let shown = desktop.show(weather, &pixels);
        let bytes: Vec<u8> = shown.pixels.iter().flat_map(|pixel| pixel.to_le_bytes()).collect();
        out.write_all(&bytes).unwrap();
    }
}
