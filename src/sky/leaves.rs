use super::gusts::{self, Gusts};
use super::space::{wave, Space};
use crate::canvas::{coverage, palette, shape, Canvas, Picture, Rgb};
use crate::rng::Rng;
use std::f32::consts::TAU;

const LEAVES_PER_PIXEL: f32 = 0.018;
const FRAMES: usize = 32;
const SIZES: [f32; 2] = [14.0, 21.0];

#[derive(Clone, Copy)]
enum Outline {
    Almond,
    Maple,
    Fan,
}

const KINDS: [(Outline, Rgb); 5] = [
    (Outline::Almond, palette::FERN),
    (Outline::Maple, palette::CORAL),
    (Outline::Fan, palette::GOLD),
    (Outline::Almond, palette::AMBER),
    (Outline::Maple, palette::AMBER),
];

struct Leaf {
    x: f32,
    y: f32,
    speed: f32,
    size: usize,
    spin: f32,
    sway: f32,
    kind: usize,
}

#[derive(Default)]
pub struct Leaves {
    leaves: Vec<Leaf>,
    gusts: Gusts,
    frames: Vec<Option<Picture>>,
}

impl Leaves {
    pub fn is_gone(&self) -> bool {
        self.leaves.is_empty() && self.gusts.is_gone()
    }

    pub fn step(&mut self, space: &Space, rng: &mut Rng, level: f32, time: f32, dt: f32) {
        let full = space.width / space.scale * LEAVES_PER_PIXEL;
        let wanted = (full * level) as usize;
        if self.leaves.len() < wanted && rng.unit() < full * dt * 0.8 {
            self.leaves.push(new_leaf(space, rng));
        }
        self.gusts.step(space, rng, level, dt);
        for leaf in &mut self.leaves {
            leaf.x += leaf.speed * (1.0 + 0.35 * wave(time, 0.3, leaf.sway)) * space.scale * dt;
            leaf.y += (18.0 + 46.0 * wave(time, 0.45, leaf.sway)) * space.scale * dt;
        }
        let (right, floor) = (space.width + 30.0 * space.scale, space.floor);
        self.leaves.retain(|leaf| leaf.x < right && leaf.y < floor);
    }

    pub fn draw(&mut self, canvas: &mut Canvas, space: &Space, time: f32) {
        self.gusts.draw(canvas, space);
        self.frames.resize_with(KINDS.len() * SIZES.len() * FRAMES, || None);
        for leaf in &self.leaves {
            let frame = ((time * leaf.spin + leaf.sway).fract() * FRAMES as f32) as usize % FRAMES;
            let at = (leaf.kind * SIZES.len() + leaf.size) * FRAMES + frame;
            let picture = self.frames[at].get_or_insert_with(|| {
                let (outline, color) = KINDS[leaf.kind];
                paint_leaf(outline, color, SIZES[leaf.size] * space.scale, frame as f32 / FRAMES as f32, space.scale)
            });
            let (left, top) = (leaf.x as i32 - picture.width / 2, leaf.y as i32 - picture.height / 2);
            canvas.stamp(picture, left, top);
        }
    }
}

fn new_leaf(space: &Space, rng: &mut Rng) -> Leaf {
    Leaf {
        x: rng.range(-60.0, -10.0) * space.scale,
        y: rng.range(0.02, 0.85) * space.floor,
        speed: rng.range(gusts::SLOWEST_LEAF, gusts::FASTEST_LEAF),
        size: usize::from(rng.unit() < 0.35),
        spin: rng.range(0.25, 0.7),
        sway: rng.unit(),
        kind: (rng.unit() * KINDS.len() as f32) as usize % KINDS.len(),
    }
}

fn corners(outline: Outline) -> &'static [shape::Point] {
    match outline {
        Outline::Almond => &[
            (-1.0, 0.0),
            (-0.6, -0.36),
            (-0.15, -0.5),
            (0.35, -0.42),
            (0.72, -0.22),
            (1.05, 0.0),
            (0.72, 0.22),
            (0.35, 0.42),
            (-0.15, 0.5),
            (-0.6, 0.36),
        ],
        Outline::Maple => &[
            (-0.7, 0.0),
            (-0.55, -0.4),
            (-0.75, -0.78),
            (-0.2, -0.6),
            (0.02, -0.98),
            (0.28, -0.46),
            (0.66, -0.56),
            (0.56, -0.18),
            (1.05, 0.0),
            (0.56, 0.18),
            (0.66, 0.56),
            (0.28, 0.46),
            (0.02, 0.98),
            (-0.2, 0.6),
            (-0.75, 0.78),
            (-0.55, 0.4),
        ],
        Outline::Fan => &[
            (-0.55, 0.0),
            (0.05, -0.62),
            (0.45, -0.92),
            (0.8, -0.66),
            (0.94, -0.28),
            (0.6, 0.0),
            (0.94, 0.28),
            (0.8, 0.66),
            (0.45, 0.92),
            (0.05, 0.62),
        ],
    }
}

fn paint_leaf(outline: Outline, color: Rgb, length: f32, phase: f32, scale: f32) -> Picture {
    let size = (length * 2.6 + 8.0 * scale) as i32;
    let middle = size as f32 / 2.0;
    let (sin, cos) = (phase * TAU).sin_cos();
    let flat = 0.68 + 0.32 * (phase * TAU * 2.0).cos();
    let turned = |(x, y): shape::Point| {
        let (x, y) = (x * length, y * length * flat);
        (middle + x * cos - y * sin, middle + x * sin + y * cos)
    };
    let points: Vec<shape::Point> = corners(outline).iter().copied().map(turned).collect();
    let ink = color.mix(palette::INK, 0.62);
    let shaded = color.mix(palette::EMBER, 0.42);
    let (stem, heart, tip) = (turned((-1.3, 0.0)), turned((-0.6, 0.0)), turned((0.62, 0.0)));
    let line = 1.5 * scale;
    Picture::draw(size, size, |canvas| {
        for y in 0..size {
            for x in 0..size {
                let point = (x as f32, y as f32);
                let body = shape::polygon(point, &points);
                let below_midrib = (point.1 - middle) * cos - (point.0 - middle) * sin;
                canvas.dot(x, y, ink, coverage(shape::capsule(point, stem, heart, line)));
                canvas.dot(x, y, ink, coverage(body - line));
                canvas.dot(x, y, color, coverage(body));
                canvas.dot(x, y, shaded, coverage(body.max(-below_midrib)));
                canvas.dot(x, y, ink, 0.75 * coverage(shape::capsule(point, heart, tip, 0.7 * scale)));
            }
        }
    })
}
