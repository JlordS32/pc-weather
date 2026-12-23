use super::space::{Ledge, Space};
use crate::canvas::{palette, shape, Canvas, Picture};
use crate::rng::Rng;

const GRAVITY: f32 = 700.0;
const DROPS_PER_PIXEL: f32 = 0.24;
const NEAR: f32 = 0.7;
const RIPPLE_LASTS: f32 = 0.28;
const RIPPLE_FRAMES: usize = 5;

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

struct Ripple {
    x: f32,
    y: f32,
    age: f32,
}

#[derive(Default)]
pub struct Rain {
    drops: Vec<Drop>,
    splashes: Vec<Splash>,
    ripples: Vec<Ripple>,
    rings: Vec<Picture>,
}

fn lean(wind: f32) -> f32 {
    0.06 + wind * 0.28
}

impl Rain {
    pub fn is_gone(&self) -> bool {
        self.drops.is_empty() && self.splashes.is_empty() && self.ripples.is_empty()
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
            if depth > NEAR {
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
        self.settle_splashes(space, dt);
    }

    fn settle_splashes(&mut self, space: &Space, dt: f32) {
        for splash in &mut self.splashes {
            splash.vy += GRAVITY * space.scale * dt;
            splash.x += splash.vx * dt;
            splash.y += splash.vy * dt;
        }
        self.splashes.retain(|splash| splash.y < splash.bottom);
        for ripple in &mut self.ripples {
            ripple.age += dt;
        }
        self.ripples.retain(|ripple| ripple.age < RIPPLE_LASTS);
    }

    fn splash(&mut self, space: &Space, rng: &mut Rng, x: f32, bottom: f32) {
        self.ripples.push(Ripple { x, y: bottom, age: 0.0 });
        for side in [-1.0, 1.0] {
            self.splashes.push(Splash {
                x,
                y: bottom - 2.0,
                vx: side * rng.range(30.0, 90.0) * space.scale,
                vy: rng.range(-170.0, -90.0) * space.scale,
                bottom,
            });
        }
    }

    pub fn draw(&mut self, canvas: &mut Canvas, space: &Space, wind: f32) {
        if self.rings.is_empty() && !self.ripples.is_empty() {
            self.rings = (0..RIPPLE_FRAMES).map(|frame| paint_ring(space.scale, frame)).collect();
        }
        for ripple in &self.ripples {
            let frame = (ripple.age / RIPPLE_LASTS * RIPPLE_FRAMES as f32) as usize;
            let ring = &self.rings[frame.min(RIPPLE_FRAMES - 1)];
            let (left, top) = (ripple.x as i32 - ring.width / 2, ripple.y as i32 - ring.height / 2 - 1);
            canvas.stamp(ring, left, top);
        }
        for drop in &self.drops {
            let length = (34.0 + 34.0 * wind) * drop.depth * space.scale;
            let width = 3.0 * drop.depth * space.scale;
            let is_near = drop.depth > NEAR;
            let color = if is_near { palette::RAIN } else { palette::RAIN.mix(palette::SPRAY, 0.45) };
            canvas.streak((drop.x, drop.y), length, lean(wind), width, color, 0.35 + 0.6 * drop.depth);
            if is_near {
                canvas.disc(drop.x, drop.y, width * 0.66, color, 0.95);
                canvas.disc(drop.x - width * 0.18, drop.y - width * 0.1, width * 0.22, palette::MIST, 0.9);
            }
        }
        for splash in &self.splashes {
            canvas.disc(splash.x, splash.y, 1.5 * space.scale, palette::RAIN, 0.85);
        }
    }
}

fn paint_ring(scale: f32, frame: usize) -> Picture {
    let grown = (frame + 1) as f32 / RIPPLE_FRAMES as f32;
    let (across, down) = ((4.0 + 9.0 * grown) * scale, (1.4 + 2.4 * grown) * scale);
    let (width, height) = ((across * 2.0) as i32 + 6, (down * 2.0) as i32 + 6);
    let middle = (width as f32 / 2.0, height as f32 / 2.0);
    let ring = Picture::draw(width, height, |canvas| {
        canvas.fill((0.0, 0.0, width as f32, height as f32), palette::RAIN, 1.0, |(x, y)| {
            let squashed = (x, middle.1 + (y - middle.1) * across / down);
            shape::circle(squashed, middle, across).abs() * (down / across).max(0.5) - 0.8 * scale
        });
    });
    ring.faded(1.0 - 0.7 * grown)
}

fn new_drop(space: &Space, rng: &mut Rng, reach: f32, y: f32) -> Drop {
    Drop { x: rng.range(-reach, space.width), y, depth: rng.range(0.45, 1.0), hits_windows: rng.unit() < 0.6 }
}
