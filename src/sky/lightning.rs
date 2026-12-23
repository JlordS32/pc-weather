use super::clouds::Clouds;
use super::space::Space;
use crate::canvas::{Area, Canvas, Rgb};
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
    fork(rng, &mut segments, start, length, 0.0, 3.2 * scale, scale, 2);

    let halo = |thick: f32| thick * 5.0;
    let bound = |pick: fn(Point) -> f32| {
        let ends = segments.iter().flat_map(|(from, to, thick)| {
            [(pick(*from), *thick), (pick(*to), *thick)].map(|(at, thick)| (at - halo(thick), at + halo(thick)))
        });
        ends.fold((f32::MAX, f32::MIN), |(low, high), (a, b)| (low.min(a), high.max(b)))
    };
    let (left, right) = bound(|point| point.0);
    let (top, bottom) = bound(|point| point.1);
    let (left, top) = (left as i32, top as i32);
    let (columns, rows) = (right as i32 - left + 1, bottom as i32 - top + 1);

    let area = Area { left, top, right: left + columns, bottom: top + rows };
    let mut cells = vec![(0u8, 0u8); (columns * rows) as usize];
    for (from, to, thick) in segments {
        let halo = halo(thick);
        let (dx, dy) = (to.0 - from.0, to.1 - from.1);
        let square = (dx * dx + dy * dy).max(0.01);
        for py in (from.1.min(to.1) - halo) as i32..(from.1.max(to.1) + halo) as i32 {
            for px in (from.0.min(to.0) - halo) as i32..(from.0.max(to.0) + halo) as i32 {
                let (rx, ry) = (px as f32 - from.0, py as f32 - from.1);
                let along = ((rx * dx + ry * dy) / square).clamp(0.0, 1.0);
                let distance = (rx - dx * along).hypot(ry - dy * along);
                let core = (thick / 2.0 - distance + 0.5).clamp(0.0, 1.0);
                let around = (1.0 - distance / halo).max(0.0).powi(2) * 0.65;
                let cell = &mut cells[((py - top) * columns + px - left) as usize];
                cell.0 = cell.0.max((core.max(around) * 255.0) as u8);
                cell.1 = cell.1.max((core * 255.0) as u8);
            }
        }
    }
    let sparks = cells.iter().enumerate().filter(|(_, cell)| cell.0 > 0).map(|(index, (alpha, light))| Spark {
        x: left + index as i32 % columns,
        y: top + index as i32 / columns,
        alpha: *alpha as f32 / 255.0,
        color: Rgb(130, 140, 255).mix(Rgb(255, 255, 255), *light as f32 / 255.0),
    });
    Bolt { age: 0.0, area, sparks: sparks.collect() }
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
    let steps = (length / (26.0 * scale)).ceil().max(2.0) as i32;
    for step in 0..steps {
        let wander = rng.range(-0.9, 0.9) + slant;
        let drop = length / steps as f32;
        let to = (from.0 + wander * drop, from.1 + drop);
        let taper = 1.0 - 0.6 * step as f32 / steps as f32;
        segments.push((from, to, thick * taper));
        if forks > 0 && step > 1 && rng.unit() < 0.2 {
            let side = if rng.unit() < 0.5 { -0.8 } else { 0.8 };
            let left = length * (1.0 - step as f32 / steps as f32) * 0.5;
            fork(rng, segments, to, left, side, thick * 0.55, scale, forks - 1);
        }
        from = to;
    }
}
