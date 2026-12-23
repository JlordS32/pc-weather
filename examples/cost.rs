use pc_weather::{canvas::Canvas, forecast::Weather, sky::Sky};
use std::time::Instant;

fn main() {
    for (width, height, scale) in [(1920, 1080, 1.0), (3840, 2160, 2.0)] {
        let mut pixels = vec![0; (width * height) as usize];
        for weather in Weather::ALL {
            let mut sky = Sky::new(width, height, height - 48, scale, 11);
            for _ in 0..600 {
                sky.step(1.0 / 30.0, weather, 1.0, true, None);
            }
            let started = Instant::now();
            for _ in 0..90 {
                sky.step(1.0 / 30.0, weather, 1.0, true, None);
                let mut canvas = Canvas { pixels: &mut pixels, width, height };
                canvas.clear();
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
