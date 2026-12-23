use super::space::Space;
use crate::canvas::{palette, shape, Canvas, Picture};
use crate::rng::Rng;
use std::f32::consts::TAU;

pub const SLOWEST_LEAF: f32 = 210.0;
pub const FASTEST_LEAF: f32 = 430.0;
const SPEED: f32 = 760.0;
const LENGTH: f32 = 300.0;
const CURLS: [f32; 2] = [20.0, 13.0];

struct Gust {
    x: f32,
    y: f32,
    look: usize,
}

#[derive(Default)]
pub struct Gusts {
    gusts: Vec<Gust>,
    looks: Vec<Picture>,
}

impl Gusts {
    pub fn is_gone(&self) -> bool {
        self.gusts.is_empty()
    }

    pub fn step(&mut self, space: &Space, rng: &mut Rng, level: f32, dt: f32) {
        if level > 0.2 && rng.unit() < dt * 1.3 * space.width / space.scale / 1920.0 {
            self.gusts.push(Gust {
                x: -LENGTH * 1.2 * space.scale,
                y: rng.range(0.12, 0.85) * space.floor,
                look: usize::from(rng.unit() < 0.5),
            });
        }
        for gust in &mut self.gusts {
            gust.x += SPEED * space.scale * dt;
        }
        self.gusts.retain(|gust| gust.x < space.width);
    }

    pub fn draw(&mut self, canvas: &mut Canvas, space: &Space) {
        if self.looks.is_empty() && !self.gusts.is_empty() {
            self.looks = CURLS.iter().map(|curl| paint_gust(space.scale, *curl)).collect();
        }
        for gust in &self.gusts {
            canvas.stamp(&self.looks[gust.look], gust.x as i32, gust.y as i32);
        }
    }
}

fn swoosh(curl: f32) -> Vec<shape::Point> {
    let base = curl * 2.0 + 14.0;
    let run = LENGTH - curl * 2.0;
    let line = (0..=24).map(|step| {
        let along = step as f32 / 24.0;
        (10.0 + run * along, base + (along * TAU).sin() * 7.0 * (1.0 - along))
    });
    let hook = (1..=20).map(|step| {
        let turn = step as f32 / 20.0;
        let angle = TAU * (0.25 - 0.82 * turn);
        let radius = curl * (1.0 - 0.45 * turn);
        (10.0 + run + angle.cos() * radius, base - curl + angle.sin() * radius)
    });
    line.chain(hook).collect()
}

fn paint_gust(scale: f32, curl: f32) -> Picture {
    let points: Vec<shape::Point> = swoosh(curl).iter().map(|(x, y)| (x * scale, y * scale)).collect();
    let (width, height) = (((LENGTH + 40.0) * scale) as i32, ((curl * 2.0 + 30.0) * scale) as i32);
    let count = points.len() - 1;
    let thick = |along: f32| (1.1 + 1.8 * (along * 1.6).min(1.0)) * scale;
    let mut outside = vec![f32::MAX; (width * height) as usize];
    for (index, pair) in points.windows(2).enumerate() {
        let ((from, to), margin) = ((pair[0], pair[1]), 6.0 * scale);
        for y in (from.1.min(to.1) - margin).max(0.0) as i32..((from.1.max(to.1) + margin) as i32).min(height) {
            for x in (from.0.min(to.0) - margin).max(0.0) as i32..((from.0.max(to.0) + margin) as i32).min(width) {
                let (distance, part) = shape::segment((x as f32, y as f32), from, to);
                let cell = &mut outside[(y * width + x) as usize];
                *cell = cell.min(distance - thick((index as f32 + part) / count as f32));
            }
        }
    }
    let picture = Picture::draw(width, height, |canvas| {
        let at = |x: f32, y: f32| outside[(y as i32 * width + x as i32) as usize];
        let bounds = (2.0, 2.0, width as f32 - 3.0, height as f32 - 3.0);
        canvas.fill(bounds, palette::EDGE, 0.8, |(x, y)| at(x.clamp(0.0, bounds.2), y.clamp(0.0, bounds.3)) - scale);
        canvas.fill(bounds, palette::MIST, 1.0, |(x, y)| at(x.clamp(0.0, bounds.2), y.clamp(0.0, bounds.3)));
    });
    picture.faded(0.8)
}
