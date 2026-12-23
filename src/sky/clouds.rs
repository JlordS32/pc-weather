use super::space::{smooth, Space};
use super::sprite::Sprite;
use crate::canvas::{Canvas, Picture, Rgb};
use crate::rng::Rng;

const SPACING: f32 = 190.0;
const SPEED: f32 = 8.0;
const TUCKED_AWAY: f32 = 190.0;

struct Cloud {
    x: f32,
    y: f32,
    sprite: usize,
}

pub struct Mood {
    pub level: f32,
    pub dark: f32,
    pub flash: f32,
    pub visible: f32,
}

pub struct Clouds {
    clouds: Vec<Cloud>,
    sprites: Vec<Sprite>,
    painted: Vec<Picture>,
    painted_look: Option<[u8; 3]>,
}

impl Clouds {
    pub fn new(space: &Space, rng: &mut Rng) -> Self {
        let sprites: Vec<Sprite> = (0..4).map(|_| cloud_sprite(rng, space.scale)).collect();
        let count = (space.width / (SPACING * space.scale)).ceil() as usize + 2;
        let clouds = (0..count)
            .map(|index| Cloud {
                x: (index as f32 * SPACING + rng.range(-30.0, 30.0)) * space.scale,
                y: rng.range(-80.0, -50.0) * space.scale,
                sprite: index % sprites.len(),
            })
            .collect();
        Self { clouds, sprites, painted: Vec::new(), painted_look: None }
    }

    pub fn drift(&mut self, space: &Space, wind: f32, dt: f32) {
        let lap = self.clouds.len() as f32 * SPACING * space.scale;
        for cloud in &mut self.clouds {
            cloud.x += SPEED * space.scale * (1.0 + wind * 5.0) * dt;
            if cloud.x > space.width {
                cloud.x -= lap;
            }
        }
    }

    pub fn under_one(&self, space: &Space, rng: &mut Rng) -> (f32, f32) {
        let on_screen = |cloud: &&Cloud| cloud.x > -100.0 * space.scale && cloud.x < space.width - 230.0 * space.scale;
        let spots: Vec<(f32, f32)> = self.clouds.iter().filter(on_screen).map(|cloud| (cloud.x, cloud.y)).collect();
        let (x, y) = spots.get((rng.unit() * spots.len() as f32) as usize).copied().unwrap_or((0.0, 0.0));
        (x + 165.0 * space.scale, y + 90.0 * space.scale)
    }

    pub fn draw(&mut self, canvas: &mut Canvas, space: &Space, mood: Mood) {
        if mood.level <= 0.0 {
            return;
        }
        let look = [mood.flash, mood.dark, mood.visible].map(|part| (part * 64.0) as u8);
        if self.painted_look != Some(look) {
            let shade = Rgb(150, 168, 196).mix(Rgb(44, 50, 72), mood.dark).mix(Rgb(200, 205, 255), mood.flash);
            let bright = Rgb(240, 245, 252).mix(Rgb(112, 122, 150), mood.dark).mix(Rgb(255, 255, 255), mood.flash);
            self.painted = self.sprites.iter().map(|sprite| sprite.paint(shade, bright, mood.visible)).collect();
            self.painted_look = Some(look);
        }
        let hidden = (1.0 - smooth(mood.level)) * TUCKED_AWAY * space.scale;
        for cloud in &self.clouds {
            canvas.stamp(&self.painted[cloud.sprite], cloud.x as i32, (cloud.y - hidden) as i32);
        }
    }
}

fn cloud_sprite(rng: &mut Rng, scale: f32) -> Sprite {
    let (width, height) = ((330.0 * scale) as i32, (165.0 * scale) as i32);
    let mut puffs = Vec::new();
    for index in 0..7 {
        let along = index as f32 / 6.0;
        let middle = 1.0 - (along * 2.0 - 1.0).powi(2);
        let radius = (30.0 + 26.0 * middle + rng.range(-5.0, 8.0)) * scale;
        let x = (42.0 + 246.0 * along) * scale;
        let y = (80.0 + 22.0 * middle + rng.range(-8.0, 8.0)) * scale;
        puffs.push((x, y, radius));
    }
    let mut alpha = vec![0; (width * height) as usize];
    let mut light = vec![0; (width * height) as usize];
    for y in 0..height {
        for x in 0..width {
            let mut cover = 0.0f32;
            let mut shine = 0.0f32;
            let mut weight = 0.0001f32;
            for (cx, cy, radius) in &puffs {
                let (dx, dy) = ((x as f32 - cx) / radius, (y as f32 - cy) / radius);
                let inside = 1.0 - dx.hypot(dy);
                cover = cover.max((inside * radius + 0.5).clamp(0.0, 1.0));
                if inside > 0.0 {
                    let pull = inside * inside;
                    shine += pull * (0.55 - 0.6 * dy - 0.15 * dx).clamp(0.0, 1.0);
                    weight += pull;
                }
            }
            let at = (y * width + x) as usize;
            alpha[at] = (cover * 255.0) as u8;
            light[at] = (shine / weight * 255.0) as u8;
        }
    }
    Sprite { width, height, alpha, light }
}
