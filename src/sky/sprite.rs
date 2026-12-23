use crate::canvas::{coverage, premultiplied, shape, Picture, Rgb};

const DEEP_AT: u8 = 110;
const SHADE_AT: u8 = 180;

#[derive(Clone, Copy)]
pub struct Tones {
    pub ink: Rgb,
    pub deep: Rgb,
    pub shade: Rgb,
    pub face: Rgb,
}

impl Tones {
    pub fn mix(self, other: Tones, amount: f32) -> Tones {
        Tones {
            ink: self.ink.mix(other.ink, amount),
            deep: self.deep.mix(other.deep, amount),
            shade: self.shade.mix(other.shade, amount),
            face: self.face.mix(other.face, amount),
        }
    }

    fn at(&self, light: u8) -> Rgb {
        let between = |from: Rgb, to: Rgb, low: u8, high: u8| from.mix(to, (light - low) as f32 / (high - low) as f32);
        match light {
            0..DEEP_AT => between(self.ink, self.deep, 0, DEEP_AT),
            DEEP_AT..SHADE_AT => between(self.deep, self.shade, DEEP_AT, SHADE_AT),
            _ => between(self.shade, self.face, SHADE_AT, 255),
        }
    }
}

#[derive(Clone, Copy)]
pub struct Puff {
    pub x: f32,
    pub y: f32,
    pub radius: f32,
}

#[derive(Clone, Copy)]
pub enum Row {
    Back,
    Front,
}

impl Row {
    fn lights(self) -> [u8; 3] {
        match self {
            Row::Back => [DEEP_AT - 30, DEEP_AT + 30, SHADE_AT],
            Row::Front => [SHADE_AT - 25, SHADE_AT + 20, 255],
        }
    }
}

pub struct Sprite {
    pub width: i32,
    pub height: i32,
    alpha: Vec<u8>,
    light: Vec<u8>,
}

struct Cloud<'a> {
    puffs: &'a [Puff],
    scale: f32,
    row: Row,
}

impl Cloud<'_> {
    fn distance(&self, point: shape::Point) -> f32 {
        let puffs = self.puffs.iter().map(|puff| shape::circle(point, (puff.x, puff.y), puff.radius));
        puffs.fold(f32::MAX, f32::min)
    }

    fn pixel(&self, (x, y): shape::Point) -> Option<(f32, f32)> {
        let line = 2.0 * self.scale;
        let outside = self.distance((x, y));
        let cover = coverage(outside - line);
        if cover <= 0.0 {
            let shadow = coverage(self.distance((x, y - 9.0 * self.scale)) - line);
            return (shadow > 0.0).then_some((0.0, shadow * 0.16));
        }
        let inside = coverage(outside);
        if inside <= 0.0 {
            return Some((0.0, cover));
        }
        Some((self.tone((x, y)) * inside, cover))
    }

    fn tone(&self, (x, y): shape::Point) -> f32 {
        let [deep, shade, face] = self.row.lights().map(f32::from);
        let mut tone = shade;
        for puff in self.puffs {
            let inside = coverage(shape::circle((x, y), (puff.x, puff.y), puff.radius));
            if inside <= 0.0 {
                continue;
            }
            let lit =
                coverage(shape::circle((x + 2.0 * self.scale, y + 7.0 * self.scale), (puff.x, puff.y), puff.radius));
            let flat = shade + (face - shade) * lit;
            tone += (flat - tone) * inside;
        }
        let belly = 1.0 - coverage(self.distance((x, y + 13.0 * self.scale)));
        tone + (deep - tone) * belly
    }
}

impl Sprite {
    pub fn blank(width: i32, height: i32) -> Self {
        let size = (width.max(0) * height.max(0)) as usize;
        Self { width, height, alpha: vec![0; size], light: vec![0; size] }
    }

    pub fn add_cloud(&mut self, puffs: &[Puff], scale: f32, row: Row) {
        let cloud = Cloud { puffs, scale, row };
        let margin = 12.0 * scale;
        let edge = |pick: fn(&Puff) -> f32| {
            puffs.iter().fold((f32::MAX, f32::MIN), |(low, high), puff| {
                (low.min(pick(puff) - puff.radius - margin), high.max(pick(puff) + puff.radius + margin))
            })
        };
        let ((left, right), (top, bottom)) = (edge(|puff| puff.x), edge(|puff| puff.y));
        for y in (top as i32).max(0)..(bottom as i32 + 1).min(self.height) {
            for x in left.floor() as i32..right as i32 + 1 {
                if let Some((light, alpha)) = cloud.pixel((x as f32, y as f32)) {
                    self.lay(x.rem_euclid(self.width), y, light, alpha);
                }
            }
        }
    }

    fn lay(&mut self, x: i32, y: i32, light: f32, alpha: f32) {
        let at = (y * self.width + x) as usize;
        let under = self.alpha[at] as f32 / 255.0 * (1.0 - alpha);
        let both = alpha + under;
        if both > 0.0 {
            self.light[at] = ((light * alpha + self.light[at] as f32 * under) / both) as u8;
            self.alpha[at] = (both * 255.0) as u8;
        }
    }

    pub fn paint(&self, tones: Tones, visible: f32) -> Picture {
        let strength = (visible * 256.0) as u32;
        let ramp: Vec<Rgb> = (0..=255).map(|light| tones.at(light)).collect();
        let pixels = self
            .alpha
            .iter()
            .zip(&self.light)
            .map(|(alpha, light)| match *alpha {
                0 => 0,
                alpha => premultiplied(ramp[*light as usize], (alpha as u32 * strength) >> 8),
            })
            .collect();
        Picture { pixels, width: self.width, height: self.height }
    }
}
