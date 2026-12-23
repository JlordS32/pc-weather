use super::space::{smooth, Space};
use crate::canvas::{premultiplied, Canvas, Picture, Rgb};
use crate::rng::Rng;

const HEIGHT: f32 = 0.42;
const TILE: f32 = 760.0;
const LAYERS: [(f32, f32); 2] = [(14.0, 0.0), (-9.0, 0.5)];

pub struct Fog {
    puffs: Vec<(f32, f32, f32)>,
    painted: Option<(u32, Picture)>,
}

impl Fog {
    pub fn new(rng: &mut Rng) -> Self {
        let puffs = (0..18).map(|_| (rng.unit(), rng.range(0.3, 1.0), rng.range(0.1, 0.24))).collect();
        Self { puffs, painted: None }
    }

    pub fn draw(&mut self, canvas: &mut Canvas, space: &Space, time: f32, level: f32) {
        let look = (level * 32.0) as u32;
        if look == 0 {
            return;
        }
        if self.painted.as_ref().is_none_or(|(painted, _)| *painted != look) {
            self.painted = Some((look, self.paint(space, look as f32 / 32.0)));
        }
        let Some((_, picture)) = &self.painted else { return };
        let width = picture.width;
        let top = space.floor as i32 - picture.height;
        for (speed, offset) in LAYERS {
            let mut left =
                ((time * speed * space.scale) as i32 + (offset * width as f32) as i32).rem_euclid(width) - width;
            while left < space.width as i32 {
                canvas.stamp(picture, left, top);
                left += width;
            }
        }
    }

    fn paint(&self, space: &Space, visible: f32) -> Picture {
        let (width, height) = ((TILE * space.scale) as i32, (space.floor * HEIGHT) as i32);
        let mut pixels = vec![0; (width * height) as usize];
        let ratio = height as f32 / width as f32;
        for y in 0..height {
            let down = y as f32 / height as f32;
            for x in 0..width {
                let along = x as f32 / width as f32;
                let mut thick = down * down * 0.3;
                for (px, py, radius) in &self.puffs {
                    let gap = (along - px).abs();
                    let dx = gap.min(1.0 - gap);
                    let dy = (down - py) * ratio;
                    let near = 1.0 - (dx * dx + dy * dy) / (radius * radius);
                    if near > 0.0 {
                        thick += near * near * 0.42;
                    }
                }
                let fade = smooth((down * 1.5).min(1.0));
                let alpha = (thick / (0.55 + thick)) * fade * 0.78 * visible;
                pixels[(y * width + x) as usize] = premultiplied(Rgb(206, 214, 226), (alpha * 255.0) as u32);
            }
        }
        Picture { pixels, width, height }
    }
}
