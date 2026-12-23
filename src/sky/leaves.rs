use super::space::{wave, Space};
use crate::canvas::{Canvas, Rgb};
use crate::rng::Rng;

const LEAVES_PER_PIXEL: f32 = 0.022;
const COLORS: [Rgb; 5] = [Rgb(226, 120, 44), Rgb(240, 178, 60), Rgb(204, 74, 52), Rgb(150, 176, 72), Rgb(196, 146, 84)];

struct Leaf {
    x: f32,
    y: f32,
    speed: f32,
    size: f32,
    spin: f32,
    sway: f32,
    color: Rgb,
}

struct Gust {
    x: f32,
    y: f32,
    length: f32,
    curl: f32,
}

#[derive(Default)]
pub struct Leaves {
    leaves: Vec<Leaf>,
    gusts: Vec<Gust>,
}

impl Leaves {
    pub fn is_gone(&self) -> bool {
        self.leaves.is_empty() && self.gusts.is_empty()
    }

    pub fn step(&mut self, space: &Space, rng: &mut Rng, level: f32, time: f32, dt: f32) {
        let full = space.width / space.scale * LEAVES_PER_PIXEL;
        let wanted = (full * level) as usize;
        if self.leaves.len() < wanted && rng.unit() < full * dt * 0.8 {
            self.leaves.push(new_leaf(space, rng));
        }
        if level > 0.2 && rng.unit() < dt * 1.6 * space.width / space.scale / 1920.0 {
            self.gusts.push(Gust {
                x: -0.2 * space.width,
                y: rng.range(0.12, 0.9) * space.floor,
                length: rng.range(160.0, 340.0) * space.scale,
                curl: rng.range(6.0, 16.0) * space.scale,
            });
        }
        for leaf in &mut self.leaves {
            leaf.x += leaf.speed * (1.0 + 0.35 * wave(time, 0.3, leaf.sway)) * space.scale * dt;
            leaf.y += (18.0 + 46.0 * wave(time, 0.45, leaf.sway)) * space.scale * dt;
        }
        for gust in &mut self.gusts {
            gust.x += 1150.0 * space.scale * dt;
        }
        let (right, floor) = (space.width + 30.0 * space.scale, space.floor);
        self.leaves.retain(|leaf| leaf.x < right && leaf.y < floor);
        self.gusts.retain(|gust| gust.x - gust.length < right);
    }

    pub fn draw(&self, canvas: &mut Canvas, space: &Space, time: f32) {
        for gust in &self.gusts {
            draw_gust(canvas, space, gust);
        }
        for leaf in &self.leaves {
            draw_leaf(canvas, space, leaf, time);
        }
    }
}

fn new_leaf(space: &Space, rng: &mut Rng) -> Leaf {
    Leaf {
        x: rng.range(-60.0, -10.0) * space.scale,
        y: rng.range(0.02, 0.85) * space.floor,
        speed: rng.range(210.0, 430.0),
        size: rng.range(9.0, 15.0),
        spin: rng.range(0.3, 0.9),
        sway: rng.unit(),
        color: COLORS[(rng.unit() * COLORS.len() as f32) as usize],
    }
}

fn draw_gust(canvas: &mut Canvas, space: &Space, gust: &Gust) {
    let steps = (gust.length / (2.0 * space.scale)) as i32;
    for step in 0..steps {
        let along = step as f32 / steps as f32;
        let x = gust.x - gust.length * along;
        let y = gust.y + wave(along, 0.8, 0.0) * gust.curl;
        let visible = (along * (1.0 - along) * 4.0).powf(1.5) * 0.34;
        canvas.disc(x, y, 1.1 * space.scale, Rgb(176, 200, 226), visible);
    }
}

fn draw_leaf(canvas: &mut Canvas, space: &Space, leaf: &Leaf, time: f32) {
    let angle = (time * leaf.spin + leaf.sway) * std::f32::consts::TAU;
    let (sin, cos) = angle.sin_cos();
    let length = leaf.size * space.scale;
    let flat = 0.35 + 0.2 * wave(time, leaf.spin * 1.7, leaf.sway);
    let reach = length as i32 + 2;
    let (cx, cy) = (leaf.x as i32, leaf.y as i32);
    canvas.touch(cx - reach, cy - reach, cx + reach + 1, cy + reach + 1);
    let vein = leaf.color.mix(Rgb(80, 40, 20), 0.35);
    for y in -reach..=reach {
        for x in -reach..=reach {
            let (px, py) = (x as f32, y as f32);
            let along = (px * cos + py * sin) / length;
            let across = (py * cos - px * sin).abs();
            let half = (1.0 - along * along).max(0.0) * length * flat * (1.0 - 0.35 * along);
            let cover = (half - across + 0.5).clamp(0.0, 1.0);
            if cover > 0.0 && along.abs() < 1.0 {
                let color = if across < 0.7 * space.scale { vein } else { leaf.color };
                canvas.dot(cx + x, cy + y, color, cover * 0.95);
            }
        }
    }
}
