use crate::canvas::{palette, shape, Canvas, Picture, Rgb};
use crate::forecast::Weather;
use crate::shared::Status;
use std::f32::consts::TAU;

pub const SIZE: i32 = 32;

const LINE: f32 = 1.7;
const PALE: Rgb = Rgb(206, 220, 250);
const BRIGHT_RAIN: Rgb = Rgb(84, 164, 250);
const SLATE: Rgb = Rgb(124, 136, 182);
const HAZE: Rgb = Rgb(186, 200, 236);
const ASLEEP: Rgb = Rgb(142, 152, 184);

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Face {
    Weather(Weather),
    Moon,
    Paused,
}

impl Face {
    pub fn all() -> impl Iterator<Item = Face> {
        Weather::ALL.map(Face::Weather).into_iter().chain([Face::Moon, Face::Paused])
    }

    pub fn at(weather: Weather, is_night: bool) -> Face {
        if weather == Weather::Sun && is_night {
            Face::Moon
        } else {
            Face::Weather(weather)
        }
    }

    pub fn of(status: &Status) -> Face {
        if status.is_paused {
            Face::Paused
        } else {
            Face::at(status.icon, status.is_night)
        }
    }
}

struct Pen<'a, 'b> {
    canvas: &'a mut Canvas<'b>,
    unit: f32,
}

impl Pen<'_, '_> {
    fn sticker(&mut self, color: Rgb, distance: impl Fn(shape::Point) -> f32) {
        let unit = self.unit;
        let all = (0.0, 0.0, self.canvas.width as f32 - 1.0, self.canvas.height as f32 - 1.0);
        let scaled = |(x, y): shape::Point| distance(((x + 0.5) / unit - 0.5, (y + 0.5) / unit - 0.5)) * unit;
        self.canvas.inked(all, color, palette::INK, LINE * unit, scaled);
    }

    fn circle(&mut self, color: Rgb, middle: shape::Point, radius: f32) {
        self.sticker(color, |point| shape::circle(point, middle, radius));
    }

    fn stroke(&mut self, color: Rgb, points: &[shape::Point], thick: f32) {
        self.sticker(color, |point| {
            let parts = points.windows(2).map(|pair| shape::capsule(point, pair[0], pair[1], thick));
            parts.fold(f32::MAX, f32::min)
        });
    }

    fn cloud(&mut self, color: Rgb, lift: f32) {
        self.sticker(color, |point| {
            let puffs = [((8.5, 13.0), 5.6), ((16.0, 10.0), 7.6), ((23.5, 13.0), 5.6)];
            let round = puffs.map(|((x, y), radius)| shape::circle(point, (x, y - lift), radius));
            let base = shape::rounded_box(point, (16.0, 15.0 - lift), (12.5, 4.0), 4.0);
            round.into_iter().fold(base, f32::min)
        });
    }

    fn sun(&mut self) {
        for ray in 0..8 {
            let (sin, cos) = (ray as f32 * TAU / 8.0).sin_cos();
            let at = |away: f32| (15.5 + cos * away, 15.5 + sin * away);
            self.stroke(palette::GOLD, &[at(11.0), at(13.0)], 1.6);
        }
        self.circle(palette::GOLD, (15.5, 15.5), 7.2);
    }

    fn wind(&mut self) {
        let color = Rgb(150, 206, 252);
        self.stroke(color, &curl((3.0, 11.0), 17.0, -1.0), 1.7);
        self.stroke(color, &curl((3.0, 20.5), 21.0, 1.0), 1.7);
    }

    fn fog(&mut self) {
        self.cloud(PALE, 2.0);
        self.stroke(HAZE, &[(4.0, 21.0), (23.0, 21.0)], 1.7);
        self.stroke(HAZE, &[(9.0, 27.5), (28.0, 27.5)], 1.7);
    }

    fn rain(&mut self) {
        self.cloud(PALE, 1.0);
        for x in [10.5, 21.0] {
            self.sticker(BRIGHT_RAIN, |point| {
                let body = shape::circle(point, (x - 0.5, 26.0), 3.0);
                let tip = shape::polygon(point, &[(x + 2.0, 18.5), (x + 2.4, 25.0), (x - 2.9, 24.6)]);
                body.min(tip)
            });
        }
    }

    fn storm(&mut self) {
        self.cloud(SLATE, 2.0);
        self.sticker(palette::GOLD, |point| {
            let bolt =
                [(15.0, 12.0), (23.0, 12.0), (19.0, 19.0), (23.5, 19.0), (11.0, 30.5), (14.5, 21.5), (10.5, 21.5)];
            shape::polygon(point, &bolt)
        });
    }

    fn snow(&mut self) {
        let middle = (15.5, 15.5);
        let at = |from: shape::Point, angle: f32, length: f32| {
            (from.0 + angle.cos() * length, from.1 + angle.sin() * length)
        };
        let strokes: Vec<(shape::Point, shape::Point)> = (0..6)
            .flat_map(|arm| {
                let angle = (arm as f32 + 0.5) * TAU / 6.0;
                let knee = at(middle, angle, 7.5);
                let branch = |side: f32| (knee, at(knee, angle + side * TAU / 6.0, 4.5));
                [(middle, at(middle, angle, 13.0)), branch(1.0), branch(-1.0)]
            })
            .collect();
        self.sticker(palette::MIST, |point| {
            let parts = strokes.iter().map(|(from, to)| shape::capsule(point, *from, *to, 1.4));
            parts.fold(f32::MAX, f32::min)
        });
    }

    fn moon(&mut self) {
        self.sticker(palette::MOON, |point| {
            let bite = shape::circle(point, (20.0, 12.0), 9.5);
            shape::circle(point, (14.0, 17.0), 12.0).max(-bite)
        });
        self.sticker(palette::GOLD, |point| shape::polygon(point, &star((23.5, 9.0), 7.0, 2.8)));
    }

    fn paused(&mut self) {
        self.circle(ASLEEP, (15.5, 15.5), 13.0);
        for x in [11.5, 19.5] {
            self.sticker(palette::MIST, |point| shape::rounded_box(point, (x, 15.5), (2.2, 6.5), 1.6));
        }
    }
}

fn star((x, y): shape::Point, long: f32, short: f32) -> [shape::Point; 8] {
    std::array::from_fn(|tip| {
        let (sin, cos) = (tip as f32 * TAU / 8.0).sin_cos();
        let reach = if tip % 2 == 0 { long } else { short };
        (x + cos * reach, y + sin * reach)
    })
}

fn curl((left, base): shape::Point, run: f32, side: f32) -> Vec<shape::Point> {
    let radius = 4.0;
    let hook = (0..=12).map(|step| {
        let turn = step as f32 / 12.0;
        let angle = TAU * 0.25 * -side + TAU * 0.68 * turn * side;
        (left + run + angle.cos() * radius, base + radius * side + angle.sin() * radius)
    });
    std::iter::once((left, base)).chain(hook).collect()
}

fn paint(size: i32, draw: impl FnOnce(&mut Pen)) -> Picture {
    Picture::draw(size, size, |canvas| draw(&mut Pen { canvas, unit: size as f32 / SIZE as f32 }))
}

pub fn picture(face: Face, size: i32) -> Picture {
    paint(size, |pen| match face {
        Face::Weather(Weather::Sun) => pen.sun(),
        Face::Weather(Weather::Wind) => pen.wind(),
        Face::Weather(Weather::Fog) => pen.fog(),
        Face::Weather(Weather::Rain) => pen.rain(),
        Face::Weather(Weather::Storm) => pen.storm(),
        Face::Weather(Weather::Snow) => pen.snow(),
        Face::Moon => pen.moon(),
        Face::Paused => pen.paused(),
    })
}
