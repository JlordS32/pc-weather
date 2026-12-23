use pc_weather::{
    canvas::{Area, Canvas},
    forecast::{Outlook, Weather},
    sky::Sky,
};
use std::io::Write;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let weather = Weather::from_name(&args[0]).unwrap();
    let number = |index: usize| args[index].parse::<i32>().unwrap();
    let (skip, frames, width, height) = (number(1), number(2), number(3), number(4));
    let mut sky = Sky::new(width, height, height - 48, 1.0, 11);
    for _ in 0..skip * 30 {
        sky.step(1.0 / 30.0, Outlook { weather, strength: 1.0, showing: true }, None);
    }
    let mut pixels = vec![0; (width * height) as usize];
    let mut out = std::io::stdout().lock();
    for _ in 0..frames {
        sky.step(1.0 / 30.0, Outlook { weather, strength: 1.0, showing: true }, None);
        let mut canvas = Canvas::new(&mut pixels, width, height);
        canvas.clear(Area { left: 0, top: 0, right: width, bottom: height });
        sky.draw(&mut canvas);
        let bytes: Vec<u8> = pixels
            .iter()
            .enumerate()
            .flat_map(|(index, pixel)| backdrop(index as i32, width, height, *pixel).to_le_bytes())
            .collect();
        out.write_all(&bytes).unwrap();
    }
}

fn backdrop(index: i32, width: i32, height: i32, over: u32) -> u32 {
    let (x, y) = (index % width, index / width);
    let under: u32 = if y >= height - 48 {
        0x1c2230
    } else if x > width / 2 && x < width - 60 && y > 60 && y < height - 160 {
        0xf4f5f7
    } else {
        0x2f5d7c
    };
    let keep = 255 - (over >> 24);
    let blend = |shift: u32| (((under >> shift) & 255) * keep / 255 + ((over >> shift) & 255)).min(255) << shift;
    0xff000000 | blend(16) | blend(8) | blend(0)
}
