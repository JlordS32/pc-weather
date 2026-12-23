use pc_weather::canvas::{Area, Canvas};
use pc_weather::forecast::Weather;
use pc_weather::sky::{Ledge, Scene, Sky};
use std::io::Write;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let weather = Weather::from_name(&args[0]).unwrap();
    let number = |index: usize| args[index].parse::<i32>().unwrap();
    let (skip, frames, width, height) = (number(1), number(2), number(3), number(4));
    let has = |word: &str| args.iter().any(|arg| arg == word);
    let caption = args.iter().find_map(|arg| arg.strip_prefix("caption=")).map(String::from);
    let scene = Scene { is_night: has("night"), has_rainbow: has("rainbow"), caption, ..Scene::of(weather) };
    let floor = height - 48;
    let mut sky = Sky::new(width, floor, 1.0, 11);
    let window = Ledge { id: 1, left: width / 2, right: width - 60, top: 220, open: vec![(width / 2, width - 60)] };
    sky.set_ledges(vec![window]);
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
        let bytes: Vec<u8> = (0..width * height)
            .flat_map(|index| {
                let over = pixels.get(index as usize).copied().unwrap_or(0);
                backdrop(index, width, height, over).to_le_bytes()
            })
            .collect();
        out.write_all(&bytes).unwrap();
    }
}

fn backdrop(index: i32, width: i32, height: i32, over: u32) -> u32 {
    let (x, y) = (index % width, index / width);
    let under: u32 = if y >= height - 48 {
        0x1c2230
    } else if x >= width / 2 && x < width - 60 && y >= 220 && y < height - 160 {
        0xf4f5f7
    } else {
        0x2f5d7c
    };
    let keep = 255 - (over >> 24);
    let blend = |shift: u32| (((under >> shift) & 255) * keep / 255 + ((over >> shift) & 255)).min(255) << shift;
    0xff000000 | blend(16) | blend(8) | blend(0)
}
