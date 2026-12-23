use crate::canvas::{palette, shape, Canvas, Picture, Rgb};
use std::f32::consts::TAU;

const LINE: f32 = 1.1;
const FLAKE: Rgb = Rgb(226, 235, 255);
const CRYSTAL_FROM: f32 = 3.5;
const BIG_CRYSTAL_FROM: f32 = 3.9;
const CRYSTAL_ARMS: [f32; 2] = [7.0, 9.5];
const TURNS: usize = 8;
const DOTS: usize = 5;
const SMALLEST_DOT: f32 = 1.4;
const DOT_STEP: f32 = 0.5;

pub struct Flakes {
    dots: Vec<Picture>,
    crystals: Vec<Picture>,
}

impl Flakes {
    pub fn new(scale: f32) -> Self {
        let dots = (0..DOTS).map(|step| paint_dot((SMALLEST_DOT + DOT_STEP * step as f32) * scale, scale)).collect();
        let crystals = CRYSTAL_ARMS
            .iter()
            .flat_map(|arm| (0..TURNS).map(move |turn| paint_crystal(arm * scale, turn as f32 / TURNS as f32, scale)))
            .collect();
        Self { dots, crystals }
    }

    pub fn of(&self, size: f32, turn: f32) -> &Picture {
        if size < CRYSTAL_FROM {
            let step = ((size - SMALLEST_DOT) / DOT_STEP).round().max(0.0) as usize;
            return &self.dots[step.min(DOTS - 1)];
        }
        let big = usize::from(size >= BIG_CRYSTAL_FROM);
        let sixth = (turn * 6.0).rem_euclid(1.0);
        &self.crystals[big * TURNS + (sixth * TURNS as f32) as usize % TURNS]
    }
}

pub fn draw_clump(canvas: &mut Canvas, (x, y): shape::Point, radius: f32, scale: f32) {
    canvas.disc(x + 0.9 * scale, y + 1.3 * scale, radius, palette::EDGE, 0.75);
    canvas.disc(x, y, radius, FLAKE, 1.0);
}

fn paint_dot(radius: f32, scale: f32) -> Picture {
    let size = (radius * 2.0 + 8.0 * scale) as i32;
    let middle = size as f32 / 2.0;
    Picture::draw(size, size, |canvas| draw_clump(canvas, (middle, middle), radius, scale))
}

fn paint_crystal(arm: f32, turn: f32, scale: f32) -> Picture {
    let size = (arm * 2.0 + 8.0 * scale) as i32;
    let middle = size as f32 / 2.0;
    let out =
        |from: (f32, f32), angle: f32, length: f32| (from.0 + angle.cos() * length, from.1 + angle.sin() * length);
    let strokes: Vec<(shape::Point, shape::Point)> = (0..6)
        .flat_map(|index| {
            let angle = (turn + index as f32) / 6.0 * TAU;
            let knee = out((middle, middle), angle, arm * 0.55);
            let branch = |side: f32| (knee, out(knee, angle + side * TAU / 7.0, arm * 0.36));
            [((middle, middle), out((middle, middle), angle, arm)), branch(1.0), branch(-1.0)]
        })
        .collect();
    let distance = |point: shape::Point| {
        strokes.iter().map(|(from, to)| shape::capsule(point, *from, *to, 0.85 * scale)).fold(f32::MAX, f32::min)
    };
    Picture::draw(size, size, |canvas| {
        let bounds = (0.0, 0.0, size as f32, size as f32);
        canvas.fill(bounds, palette::EDGE, 0.95, |point| distance(point) - LINE * scale);
        canvas.fill(bounds, palette::MIST, 1.0, distance);
    })
}
