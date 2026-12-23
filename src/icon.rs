use crate::canvas::{Canvas, Rgb};
use crate::forecast::Weather;

pub const SIZE: i32 = 32;

pub fn draw(weather: Weather) -> Vec<u32> {
    let mut pixels = vec![0; (SIZE * SIZE) as usize];
    let mut canvas = Canvas::new(&mut pixels, SIZE, SIZE);
    let yellow = Rgb(255, 200, 50);

    if weather == Weather::Sun {
        for ray in 0..8 {
            let angle = ray as f32 * std::f32::consts::TAU / 8.0;
            for step in 0..4 {
                let away = 11.5 + step as f32;
                canvas.disc(15.5 + angle.cos() * away, 15.5 + angle.sin() * away, 1.4, yellow, 1.0);
            }
        }
        canvas.disc(15.5, 15.5, 8.0, yellow, 1.0);
        return pixels;
    }

    if weather == Weather::Wind || weather == Weather::Fog {
        let is_wind = weather == Weather::Wind;
        let color = if is_wind { Rgb(110, 190, 235) } else { Rgb(170, 182, 200) };
        for (y, left, right) in [(9.0, 7, 25), (16.0, 3, 28), (23.0, 9, 23)] {
            for x in left..right {
                let curl = if is_wind { (x as f32 * 0.42).sin() * 2.4 } else { 0.0 };
                canvas.disc(x as f32, y + curl, 1.9, color, 1.0);
            }
        }
        return pixels;
    }

    let cloud = if weather == Weather::Storm { Rgb(120, 130, 155) } else { Rgb(215, 225, 238) };
    for (x, y, radius) in [(8.0, 13.0, 6.0), (16.0, 9.5, 8.0), (24.0, 13.0, 6.0), (16.0, 14.0, 5.0)] {
        canvas.disc(x, y, radius, cloud, 1.0);
    }
    match weather {
        Weather::Rain => {
            for x in [9.0, 17.0, 25.0] {
                canvas.streak((x, 30.0), 9.0, -0.3, 2.6, Rgb(70, 160, 255), 2.0);
            }
        }
        Weather::Snow => {
            for (x, y) in [(8.0, 24.0), (16.0, 28.0), (24.0, 24.0)] {
                canvas.disc(x, y, 2.4, Rgb(150, 205, 255), 1.0);
            }
        }
        Weather::Storm => {
            for row in 0..14 {
                let shift = if row < 7 { 18 - row / 2 } else { 21 - row / 2 };
                for x in shift - 3..shift + 1 {
                    canvas.dot(x, 17 + row, yellow, 1.0);
                }
            }
        }
        _ => {}
    }
    pixels
}

pub fn draw_paused() -> Vec<u32> {
    let mut pixels = vec![0; (SIZE * SIZE) as usize];
    let mut canvas = Canvas::new(&mut pixels, SIZE, SIZE);
    canvas.disc(15.5, 15.5, 13.0, Rgb(150, 158, 172), 1.0);
    for y in 10..22 {
        for x in [11, 12, 13, 18, 19, 20] {
            canvas.dot(x, y, Rgb(255, 255, 255), 1.0);
        }
    }
    pixels
}
