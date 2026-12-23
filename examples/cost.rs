use pc_weather::{
    canvas::{Area, Canvas},
    forecast::{Outlook, Weather},
    sky::Sky,
};
use std::time::Instant;

fn main() {
    for (width, height, scale) in [(1920, 1080, 1.0), (3840, 2160, 2.0)] {
        let mut pixels = vec![0; (width * height) as usize];
        for weather in Weather::ALL {
            let mut sky = Sky::new(width, height, height - 48, scale, 11);
            for _ in 0..600 {
                sky.step(1.0 / 30.0, Outlook { weather, strength: 1.0, showing: true }, None);
            }
            let started = Instant::now();
            for _ in 0..90 {
                sky.step(1.0 / 30.0, Outlook { weather, strength: 1.0, showing: true }, None);
                let mut canvas = Canvas::new(&mut pixels, width, height);
                canvas.clear(Area { left: 0, top: 0, right: width, bottom: height });
                sky.draw(&mut canvas);
            }
            println!(
                "{width}x{height} {:5} {:.2} ms a frame",
                weather.name(),
                started.elapsed().as_secs_f32() * 1000.0 / 90.0
            );
        }
    }
}
