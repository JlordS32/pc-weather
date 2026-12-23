use super::clouds::Clouds;
use super::space::Space;
use crate::canvas::{coverage, palette, shape, Area, Canvas, Rgb};
use crate::rng::Rng;

const FADES_AFTER: f32 = 0.7;

struct Spark {
    x: i32,
    y: i32,
    alpha: f32,
    color: Rgb,
}

struct Bolt {
    age: f32,
    area: Area,
    sparks: Vec<Spark>,
}

pub struct Lightning {
    bolt: Option<Bolt>,
    next: f32,
}

impl Lightning {
    pub fn new() -> Self {
        Self { bolt: None, next: 2.0 }
    }

    pub fn is_gone(&self) -> bool {
        self.bolt.is_none()
    }

    pub fn glow(&self) -> f32 {
        self.bolt.as_ref().map_or(0.0, |bolt| (1.0 - bolt.age / FADES_AFTER).clamp(0.0, 1.0).powf(1.5))
    }

    pub fn step(&mut self, space: &Space, rng: &mut Rng, clouds: &Clouds, is_storming: bool, dt: f32) {
        if let Some(bolt) = &mut self.bolt {
            bolt.age += dt;
            if bolt.age > FADES_AFTER {
                self.bolt = None;
            }
        }
        if !is_storming {
            return;
        }
        self.next -= dt;
        if self.next <= 0.0 {
            self.next = rng.range(4.0, 9.0);
            let start = clouds.under_one(space, rng);
            let length = rng.range(0.45, 0.8) * space.floor;
            self.bolt = Some(strike(rng, start, length, space.scale));
        }
    }

    pub fn draw(&self, canvas: &mut Canvas) {
        let Some(bolt) = &self.bolt else { return };
        let visible = self.glow();
        canvas.touch(bolt.area.left, bolt.area.top, bolt.area.right, bolt.area.bottom);
        for spark in &bolt.sparks {
            canvas.dot(spark.x, spark.y, spark.color, spark.alpha * visible);
        }
    }
}

fn strike(rng: &mut Rng, start: Point, length: f32, scale: f32) -> Bolt {
    let mut segments = Vec::new();
    fork(rng, &mut segments, start, length, 0.0, 6.5 * scale, scale, 2);

    let halo = 20.0 * scale;
    let bound = |pick: fn(Point) -> f32| {
        let ends = segments.iter().flat_map(|(from, to, _)| [pick(*from), pick(*to)]);
        ends.fold((f32::MAX, f32::MIN), |(low, high), at| (low.min(at - halo), high.max(at + halo)))
    };
    let (left, right) = bound(|point| point.0);
    let (top, bottom) = bound(|point| point.1);
    let (left, top) = (left as i32, top as i32);
    let (columns, rows) = (right as i32 - left + 1, bottom as i32 - top + 1);

    let area = Area { left, top, right: left + columns, bottom: top + rows };
    let mut outside = vec![f32::MAX; (columns * rows) as usize];
    for (from, to, thick) in segments {
        for py in (from.1.min(to.1) - halo) as i32..(from.1.max(to.1) + halo) as i32 {
            for px in (from.0.min(to.0) - halo) as i32..(from.0.max(to.0) + halo) as i32 {
                let distance = shape::capsule((px as f32, py as f32), from, to, thick / 2.0);
                let cell = &mut outside[((py - top) * columns + px - left) as usize];
                *cell = cell.min(distance);
            }
        }
    }
    let sparks = outside.iter().enumerate().filter(|(_, distance)| **distance < halo).map(|(index, distance)| {
        let (color, alpha) = glow_at(*distance, halo, scale);
        Spark { x: left + index as i32 % columns, y: top + index as i32 / columns, alpha, color }
    });
    Bolt { age: 0.0, area, sparks: sparks.collect() }
}

fn glow_at(distance: f32, halo: f32, scale: f32) -> (Rgb, f32) {
    let rim = 1.8 * scale;
    let core = coverage(distance);
    let edge = coverage(distance - rim);
    let around = (1.0 - distance.max(0.0) / halo).powi(2) * 0.55;
    let heart = palette::GOLD.mix(palette::MIST, ((-distance - 0.5) / scale).clamp(0.0, 1.0));
    let color = palette::PLUM.mix(palette::INK, edge).mix(heart, core);
    (color, edge.max(around))
}

type Point = (f32, f32);

#[allow(clippy::too_many_arguments)]
fn fork(
    rng: &mut Rng,
    segments: &mut Vec<(Point, Point, f32)>,
    start: Point,
    length: f32,
    slant: f32,
    thick: f32,
    scale: f32,
    forks: u32,
) {
    let mut from = start;
    let steps = (length / (52.0 * scale)).ceil().max(2.0) as i32;
    let mut side = if rng.unit() < 0.5 { -1.0 } else { 1.0 };
    for step in 0..steps {
        let wander = side * rng.range(0.25, 0.8) + slant;
        let drop = length / steps as f32 * if side < 0.0 { 1.25 } else { 0.75 };
        let to = (from.0 + wander * drop, from.1 + drop);
        let taper = 1.0 - 0.75 * step as f32 / steps as f32;
        segments.push((from, to, thick * taper));
        if forks > 0 && step > 0 && rng.unit() < 0.3 {
            let left = length * (1.0 - step as f32 / steps as f32) * 0.45;
            fork(rng, segments, to, left, side * 0.8, thick * taper * 0.55, scale, forks - 1);
        }
        side = -side;
        from = to;
    }
}
