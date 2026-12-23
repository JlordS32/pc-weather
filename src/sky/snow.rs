use super::space::{smooth, wave, Ledge, Space};
use crate::canvas::{Canvas, Rgb};
use crate::rng::Rng;

pub const DEEPEST_ON_FLOOR: f32 = 46.0;
const DEEPEST_ON_WINDOW: f32 = 24.0;
const FLAKES_PER_PIXEL: f32 = 0.11;
const GRAVITY: f32 = 900.0;
const MELT_PER_SECOND: f32 = 5.0;
const BROOM: f32 = 26.0;
const OUTLINE: Rgb = Rgb(112, 146, 200);
const FLAKE: Rgb = Rgb(222, 235, 255);
const PILE: Rgb = Rgb(250, 252, 255);

struct Flake {
    x: f32,
    y: f32,
    size: f32,
    sway: f32,
    lands_on_windows: bool,
}

struct Crumb {
    x: f32,
    y: f32,
    vx: f32,
    vy: f32,
    size: f32,
}

struct Pile {
    ledge: Ledge,
    deepest: f32,
    depth: Vec<f32>,
}

pub struct Broom {
    pub from: (f32, f32),
    pub to: (f32, f32),
}

pub struct Snow {
    flakes: Vec<Flake>,
    crumbs: Vec<Crumb>,
    floor: Pile,
    windows: Vec<Pile>,
}

impl Pile {
    fn new(ledge: Ledge, deepest: f32) -> Self {
        let depth = vec![0.0; (ledge.right - ledge.left).max(0) as usize];
        Self { ledge, deepest, depth }
    }

    fn is_bare(&self) -> bool {
        self.depth.iter().all(|depth| *depth <= 0.0)
    }

    fn height_at(&self, x: f32) -> f32 {
        let column = x as i32 - self.ledge.left;
        self.depth.get(column.max(0) as usize).copied().unwrap_or(0.0)
    }

    fn settle(&mut self, x: f32, size: f32, scale: f32) {
        let spread = (26.0 * scale) as i32;
        let middle = x as i32 - self.ledge.left;
        let width = self.depth.len() as i32;
        let is_window = self.ledge.id != 0;
        for offset in -spread..=spread {
            let column = middle + offset;
            if !(0..width).contains(&column) {
                continue;
            }
            let from_edge = column.min(width - 1 - column) as f32 / (16.0 * scale);
            let round = if is_window { smooth(from_edge.min(1.0)) } else { 1.0 };
            let limit = (self.deepest * round).max(0.01);
            let falloff = smooth(1.0 - offset.abs() as f32 / (spread + 1) as f32);
            let depth = &mut self.depth[column as usize];
            *depth += size * 0.35 * scale * falloff * (1.0 - *depth / limit).max(0.0);
        }
    }

    fn shed(&mut self, rng: &mut Rng, crumbs: &mut Vec<Crumb>, part: f32, push: (f32, f32), scale: f32) {
        let step = (9.0 * scale) as usize;
        for start in (0..self.depth.len()).step_by(step.max(1)) {
            let end = (start + step).min(self.depth.len());
            let lost = self.depth[start..end].iter().sum::<f32>() / (end - start) as f32 * part;
            self.depth[start..end].iter_mut().for_each(|depth| *depth *= 1.0 - part);
            let x = (self.ledge.left as usize + start) as f32;
            if lost > 0.4 && self.ledge.is_open_at(x) {
                crumbs.push(Crumb {
                    x,
                    y: self.ledge.top as f32 - lost,
                    vx: push.0 + rng.range(-40.0, 40.0) * scale,
                    vy: push.1 + rng.range(-60.0, 20.0) * scale,
                    size: (lost * 0.45).clamp(1.2 * scale, 6.0 * scale),
                });
            }
        }
    }

    fn draw(&self, canvas: &mut Canvas, scale: f32) {
        let deepest = self.depth.iter().fold(0.0f32, |most, depth| most.max(*depth));
        if deepest <= 0.0 {
            return;
        }
        let Ledge { left, right, top, .. } = self.ledge;
        canvas.touch(left, top - deepest as i32 - 2, right, top + 1);
        let rim = 2.5 * scale;
        for (from, to) in &self.ledge.open {
            for x in (*from).max(left)..(*to).min(right) {
                let depth = self.depth[(x - left) as usize];
                if depth <= 0.0 {
                    continue;
                }
                let surface = top as f32 - depth;
                for y in surface.max(0.0) as i32..top {
                    let below = y as f32 + 1.0 - surface;
                    let color = OUTLINE.mix(PILE, (below / rim).clamp(0.35, 1.0));
                    canvas.dot(x, y, color, 0.96 * below.min(1.0));
                }
            }
        }
    }
}

fn floor_ledge(space: &Space) -> Ledge {
    let width = space.width as i32;
    Ledge { id: 0, left: 0, right: width, top: space.floor as i32, open: vec![(0, width)] }
}

impl Snow {
    pub fn new(space: &Space) -> Self {
        let floor = Pile::new(floor_ledge(space), DEEPEST_ON_FLOOR * space.scale);
        Self { flakes: Vec::new(), crumbs: Vec::new(), floor, windows: Vec::new() }
    }

    pub fn set_floor(&mut self, floor: i32) {
        self.floor.ledge.top = floor;
    }

    pub fn is_bare(&self) -> bool {
        self.floor.is_bare() && self.windows.iter().all(Pile::is_bare)
    }

    pub fn is_falling(&self) -> bool {
        !self.flakes.is_empty() || !self.crumbs.is_empty()
    }

    pub fn average_on_floor(&self) -> f32 {
        self.floor.depth.iter().sum::<f32>() / self.floor.depth.len().max(1) as f32
    }

    pub fn windows_with_snow(&self) -> usize {
        self.windows.iter().filter(|pile| !pile.is_bare()).count()
    }

    pub fn set_ledges(&mut self, space: &Space, rng: &mut Rng, ledges: &[Ledge]) {
        let crumbs = &mut self.crumbs;
        self.windows.retain_mut(|pile| {
            let Some(now) = ledges.iter().find(|ledge| ledge.id == pile.ledge.id) else {
                pile.shed(rng, crumbs, 1.0, (0.0, 0.0), space.scale);
                return false;
            };
            let moved = ((now.left - pile.ledge.left) as f32, (now.top - pile.ledge.top) as f32);
            let distance = moved.0.hypot(moved.1) / space.scale;
            if distance > 2.0 {
                let push = (moved.0 * -2.0, moved.1.min(0.0));
                pile.shed(rng, crumbs, (distance / 90.0).clamp(0.12, 1.0), push, space.scale);
            }
            pile.depth.resize((now.right - now.left).max(0) as usize, 0.0);
            pile.ledge = now.clone();
            true
        });
        for ledge in ledges {
            if !self.windows.iter().any(|pile| pile.ledge.id == ledge.id) {
                self.windows.push(Pile::new(ledge.clone(), DEEPEST_ON_WINDOW * space.scale));
            }
        }
    }

    pub fn step(&mut self, space: &Space, rng: &mut Rng, level: f32, wind: f32, time: f32, dt: f32) {
        let full = space.width / space.scale * FLAKES_PER_PIXEL;
        let wanted = (full * level) as usize;
        let adding = ((full * dt * 0.25).ceil() as usize).min(wanted.saturating_sub(self.flakes.len()));
        for _ in 0..adding {
            self.flakes.push(new_flake(space, rng, wind));
        }
        let mut index = 0;
        while index < self.flakes.len() {
            let flake = &mut self.flakes[index];
            let was = flake.y;
            flake.y += (35.0 + 22.0 * flake.size) * space.scale * dt;
            flake.x += (wave(time, 0.2, flake.sway) * 22.0 + wind * 130.0) * space.scale * dt;
            let (x, y, size) = (flake.x, flake.y, flake.size);
            let lands_on = |pile: &&mut Pile| {
                let surface = pile.ledge.top as f32 - pile.height_at(x);
                pile.ledge.is_open_at(x) && was <= pile.ledge.top as f32 && y >= surface
            };
            let window = if flake.lands_on_windows { self.windows.iter_mut().find(lands_on) } else { None };
            let has_landed = match window {
                Some(pile) => {
                    pile.settle(x, size, space.scale);
                    true
                }
                None if y >= space.floor - self.floor.height_at(x) => {
                    self.floor.settle(x, size, space.scale);
                    true
                }
                None => false,
            };
            if !has_landed {
                index += 1;
            } else if self.flakes.len() > wanted {
                self.flakes.swap_remove(index);
            } else {
                self.flakes[index] = new_flake(space, rng, wind);
                index += 1;
            }
        }
        self.step_crumbs(space, dt);
    }

    fn step_crumbs(&mut self, space: &Space, dt: f32) {
        let floor = &mut self.floor;
        self.crumbs.retain_mut(|crumb| {
            crumb.vy += GRAVITY * space.scale * dt;
            crumb.x += crumb.vx * dt;
            crumb.y += crumb.vy * dt;
            if crumb.y < space.floor - floor.height_at(crumb.x) {
                return true;
            }
            floor.settle(crumb.x, crumb.size / space.scale, space.scale);
            false
        });
    }

    pub fn melt(&mut self, space: &Space, rain: f32, dt: f32) {
        for flake in &mut self.flakes {
            flake.size -= 2.5 * dt;
        }
        self.flakes.retain(|flake| flake.size > 0.4);
        let gone = (MELT_PER_SECOND + rain * 12.0) * space.scale * dt;
        for pile in self.windows.iter_mut().chain([&mut self.floor]) {
            for depth in &mut pile.depth {
                *depth = (*depth - gone).max(0.0);
            }
        }
    }

    pub fn sweep(&mut self, space: &Space, rng: &mut Rng, broom: &Broom, dt: f32) {
        let speed = (broom.to.0 - broom.from.0) / dt.max(0.001);
        if speed.abs() < 30.0 * space.scale {
            return;
        }
        let reach = BROOM * space.scale;
        let (left, right) = (broom.from.0.min(broom.to.0) - reach, broom.from.0.max(broom.to.0) + reach);
        for pile in self.windows.iter_mut().chain([&mut self.floor]) {
            let top = pile.ledge.top as f32;
            let surface = top - pile.height_at(broom.to.0);
            if broom.to.1 < surface - reach * 0.6 || broom.to.1 > top + 4.0 {
                continue;
            }
            let width = pile.depth.len() as i32;
            let columns = (left as i32 - pile.ledge.left).max(0)..(right as i32 - pile.ledge.left).min(width);
            for column in columns {
                let depth = &mut pile.depth[column as usize];
                if *depth > 1.0 && rng.unit() < 0.09 {
                    self.crumbs.push(Crumb {
                        x: (pile.ledge.left + column) as f32,
                        y: top - *depth,
                        vx: (speed * 0.35).clamp(-500.0, 500.0) + rng.range(-60.0, 60.0),
                        vy: rng.range(-260.0, -90.0) * space.scale,
                        size: rng.range(1.4, 3.6) * space.scale,
                    });
                }
                *depth *= 0.45;
                if *depth < 0.6 {
                    *depth = 0.0;
                }
            }
        }
    }

    pub fn lie(&mut self, space: &Space, rng: &mut Rng, seconds: f32) {
        let flakes = (space.width / space.scale * 0.017 * seconds.min(1200.0)) as usize;
        for _ in 0..flakes {
            let (x, size) = (rng.unit() * space.width, rng.range(1.3, 4.2));
            let window = self.windows.iter_mut().find(|pile| pile.ledge.is_open_at(x));
            match window {
                Some(pile) if rng.unit() < 0.6 => pile.settle(x, size, space.scale),
                _ => self.floor.settle(x, size, space.scale),
            }
        }
    }

    pub fn draw(&self, canvas: &mut Canvas, space: &Space) {
        for flake in &self.flakes {
            let radius = flake.size * space.scale;
            canvas.disc(flake.x, flake.y, radius + 0.9 * space.scale, OUTLINE, 0.35);
            canvas.disc(flake.x, flake.y, radius, FLAKE, 0.95);
        }
        for pile in self.windows.iter().chain([&self.floor]) {
            pile.draw(canvas, space.scale);
        }
        for crumb in &self.crumbs {
            canvas.disc(crumb.x, crumb.y, crumb.size + 0.7 * space.scale, OUTLINE, 0.35);
            canvas.disc(crumb.x, crumb.y, crumb.size, PILE, 1.0);
        }
    }
}

fn new_flake(space: &Space, rng: &mut Rng, wind: f32) -> Flake {
    Flake {
        x: rng.range(-0.8 * wind, 1.0) * space.width,
        y: rng.range(-0.1, 0.05) * space.floor,
        size: rng.range(1.3, 4.2),
        sway: rng.unit(),
        lands_on_windows: rng.unit() < 0.6,
    }
}
