use super::space::{Ledge, Space};
use crate::canvas::{Canvas, Rgb};
use crate::rng::Rng;

const GRAVITY: f32 = 700.0;
const DROPS_PER_PIXEL: f32 = 0.3;
const COLOR: Rgb = Rgb(112, 176, 242);

struct Drop {
    x: f32,
    y: f32,
    depth: f32,
    hits_windows: bool,
}

struct Splash {
    x: f32,
    y: f32,
    vx: f32,
    vy: f32,
    bottom: f32,
}

#[derive(Default)]
pub struct Rain {
    drops: Vec<Drop>,
    splashes: Vec<Splash>,
}

fn lean(wind: f32) -> f32 {
    0.06 + wind * 0.28
}

impl Rain {
    pub fn is_gone(&self) -> bool {
        self.drops.is_empty() && self.splashes.is_empty()
    }

    pub fn step(&mut self, space: &Space, rng: &mut Rng, ledges: &[Ledge], level: f32, wind: f32, dt: f32) {
        let full = space.width / space.scale * DROPS_PER_PIXEL;
        let wanted = (full * level) as usize;
        let lean = lean(wind);
        let reach = space.floor * lean;
        let adding = ((full * dt * 2.0).ceil() as usize).min(wanted.saturating_sub(self.drops.len()));
        for _ in 0..adding {
            let y = rng.range(-0.6, 0.05) * space.floor;
            self.drops.push(new_drop(space, rng, reach, y));
        }
        let mut index = 0;
        while index < self.drops.len() {
            let drop = &mut self.drops[index];
            let speed = (900.0 + 500.0 * wind) * space.scale * drop.depth;
            let was = drop.y;
            drop.y += speed * dt;
            drop.x += speed * lean * dt;
            let landed = if drop.y >= space.floor {
                Some(space.floor)
            } else if drop.hits_windows {
                let hit =
                    |ledge: &&Ledge| was < ledge.top as f32 && drop.y >= ledge.top as f32 && ledge.is_open_at(drop.x);
                ledges.iter().find(hit).map(|ledge| ledge.top as f32)
            } else {
                None
            };
            let Some(bottom) = landed else {
                index += 1;
                continue;
            };
            let (x, depth) = (drop.x, drop.depth);
            if depth > 0.7 {
                self.splash(space, rng, x, bottom);
            }
            if self.drops.len() > wanted {
                self.drops.swap_remove(index);
            } else {
                let y = rng.range(-0.25, 0.03) * space.floor;
                self.drops[index] = new_drop(space, rng, reach, y);
                index += 1;
            }
        }
        for splash in &mut self.splashes {
            splash.vy += GRAVITY * space.scale * dt;
            splash.x += splash.vx * dt;
            splash.y += splash.vy * dt;
        }
        self.splashes.retain(|splash| splash.y < splash.bottom);
    }

    fn splash(&mut self, space: &Space, rng: &mut Rng, x: f32, bottom: f32) {
        for _ in 0..3 {
            self.splashes.push(Splash {
                x,
                y: bottom - 1.0,
                vx: rng.range(-80.0, 80.0) * space.scale,
                vy: rng.range(-170.0, -80.0) * space.scale,
                bottom,
            });
        }
    }

    pub fn draw(&self, canvas: &mut Canvas, space: &Space, wind: f32) {
        for drop in &self.drops {
            let length = (38.0 + 34.0 * wind) * drop.depth * space.scale;
            let width = 2.4 * drop.depth * space.scale;
            canvas.streak((drop.x, drop.y), length, lean(wind), width, COLOR, drop.depth);
        }
        for splash in &self.splashes {
            canvas.disc(splash.x, splash.y, 1.6 * space.scale, COLOR, 0.85);
        }
    }
}

fn new_drop(space: &Space, rng: &mut Rng, reach: f32, y: f32) -> Drop {
    Drop { x: rng.range(-reach, space.width), y, depth: rng.range(0.45, 1.0), hits_windows: rng.unit() < 0.6 }
}
