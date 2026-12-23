use super::space::Space;
use crate::canvas::{palette, Canvas, Picture, Rgb};
use crate::rng::Rng;
use std::f32::consts::{PI, TAU};

const FEATHER: f32 = 14.0;
const GLOW: f32 = 30.0;

struct Bank {
    tile: f32,
    height: f32,
    speed: f32,
    swells: f32,
    scallops: f32,
    color: Rgb,
    density: f32,
}

const BANKS: [Bank; 3] = [
    Bank {
        tile: 1240.0,
        height: 0.25,
        speed: 8.0,
        swells: 2.0,
        scallops: 9.0,
        color: Rgb(170, 188, 230),
        density: 0.21,
    },
    Bank {
        tile: 1010.0,
        height: 0.17,
        speed: -11.0,
        swells: 2.0,
        scallops: 8.0,
        color: Rgb(204, 216, 246),
        density: 0.24,
    },
    Bank {
        tile: 830.0,
        height: 0.095,
        speed: 15.0,
        swells: 1.0,
        scallops: 6.0,
        color: Rgb(236, 241, 253),
        density: 0.32,
    },
];

pub struct Fog {
    offsets: [(f32, f32); BANKS.len()],
    layers: Vec<Picture>,
    painted: Option<(u32, Vec<Picture>)>,
}

impl Fog {
    pub fn new(rng: &mut Rng) -> Self {
        let offsets = [(); BANKS.len()].map(|_| (rng.unit(), rng.unit()));
        Self { offsets, layers: Vec::new(), painted: None }
    }

    pub fn draw(&mut self, canvas: &mut Canvas, space: &Space, time: f32, level: f32) {
        let look = (level * 32.0) as u32;
        if look == 0 {
            self.layers = Vec::new();
            self.painted = None;
            return;
        }
        if self.layers.is_empty() {
            let banks = BANKS.iter().zip(self.offsets);
            self.layers = banks.map(|(bank, offset)| paint_bank(space, bank, offset)).collect();
        }
        if self.painted.as_ref().is_none_or(|(painted, _)| *painted != look) {
            let visible = look as f32 / 32.0;
            self.painted = Some((look, self.layers.iter().map(|layer| layer.clone().faded(visible)).collect()));
        }
        let Some((_, pictures)) = &self.painted else { return };
        for (picture, bank) in pictures.iter().zip(&BANKS) {
            let width = picture.width.max(1);
            let top = space.floor as i32 - picture.height;
            let mut left = ((time * bank.speed * space.scale) as i32).rem_euclid(width) - width;
            while left < space.width as i32 {
                canvas.stamp(picture, left, top);
                left += width;
            }
        }
    }
}

fn crest_at(bank: &Bank, along: f32, (swell, scallop): (f32, f32)) -> f32 {
    let roll = 0.6 * ((along * bank.swells + swell) * TAU).sin() + 0.4 * ((along * (bank.swells + 1.0)) * TAU).sin();
    let puff = ((along * bank.scallops + scallop) * PI).sin().abs();
    let big_puff = ((along * (bank.scallops - 3.0) + swell) * PI).sin().abs();
    0.36 + 0.14 * roll - 0.12 * puff - 0.1 * big_puff
}

fn paint_bank(space: &Space, bank: &Bank, offset: (f32, f32)) -> Picture {
    let (width, height) = ((bank.tile * space.scale) as i32, (space.floor * bank.height) as i32);
    let (feather, glow) = (FEATHER * space.scale, GLOW * space.scale);
    Picture::draw(width, height, |canvas| {
        for x in 0..width {
            let crest = crest_at(bank, x as f32 / width as f32, offset) * height as f32;
            for y in (crest - feather).max(0.0) as i32..height {
                let below = y as f32 - crest;
                let down = y as f32 / height as f32;
                let body = (below + 0.5).clamp(0.0, 1.0);
                let haze = (1.0 + below / feather).clamp(0.0, 1.0).powi(2) * (1.0 - body) * 0.35;
                let fade_top = (y as f32 / feather).min(1.0);
                canvas.dot(x, y, bank.color, bank.density * fade_top * (body * (0.7 + 0.5 * down) + haze));
                let shine = body * (1.0 - below / glow).clamp(0.0, 1.0).powi(2);
                canvas.dot(x, y, palette::MIST, fade_top * shine * 0.2);
                let line = body * (2.0 * space.scale - below).clamp(0.0, 1.0);
                canvas.dot(x, y, palette::MIST, fade_top * line * 0.5);
            }
        }
    })
}
