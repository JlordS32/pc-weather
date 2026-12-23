use crate::canvas::{premultiplied, Area, Canvas, Picture, Rgb};
use crate::forecast::{Outlook, Weather};
use crate::rng::Rng;
use std::f32::consts::TAU;

const SUN_RADIUS: f32 = 46.0;
const SUN_REACH: f32 = 2.3;
const SUN_REDRAWS_PER_SECOND: f32 = 8.0;
const CLOUD_SPEED: f32 = 8.0;
const GRAVITY: f32 = 700.0;
const DEEPEST_SNOW: f32 = 46.0;

struct Drop {
    x: f32,
    y: f32,
    depth: f32,
}

struct Splash {
    x: f32,
    y: f32,
    vx: f32,
    vy: f32,
}

struct Flake {
    x: f32,
    y: f32,
    size: f32,
    sway: f32,
}

struct Cloud {
    x: f32,
    y: f32,
    sprite: usize,
}

struct Sprite {
    width: i32,
    height: i32,
    alpha: Vec<u8>,
    light: Vec<u8>,
}

struct Spark {
    x: i32,
    y: i32,
    alpha: f32,
    color: Rgb,
}

struct Bolt {
    age: f32,
    area: Area,
    sparks: Vec<Spark>,
}

pub struct Sky {
    width: f32,
    height: f32,
    floor: f32,
    scale: f32,
    rng: Rng,
    time: f32,
    sun: f32,
    cloud: f32,
    dark: f32,
    rain: f32,
    wind: f32,
    snow: f32,
    keeps_snow: bool,
    parting: f32,
    drops: Vec<Drop>,
    splashes: Vec<Splash>,
    flakes: Vec<Flake>,
    snowdrift: Vec<f32>,
    clouds: Vec<Cloud>,
    sprites: Vec<Sprite>,
    painted: Vec<Picture>,
    painted_look: Option<[u8; 3]>,
    painted_sun: Option<((u32, u32), Picture)>,
    bolt: Option<Bolt>,
    next_bolt: f32,
}

fn ease(value: &mut f32, target: f32, per_second: f32, dt: f32) {
    *value += (target - *value).clamp(-per_second * dt, per_second * dt);
}

fn smooth(value: f32) -> f32 {
    value * value * (3.0 - 2.0 * value)
}

impl Sky {
    pub fn new(width: i32, height: i32, floor: i32, scale: f32, seed: u32) -> Self {
        let mut rng = Rng::new(seed);
        let sprites: Vec<Sprite> = (0..4).map(|_| cloud_sprite(&mut rng, scale)).collect();
        let spacing = 190.0 * scale;
        let count = (width as f32 / spacing).ceil() as usize + 2;
        let clouds = (0..count)
            .map(|index| Cloud {
                x: index as f32 * spacing + rng.range(-30.0, 30.0) * scale,
                y: rng.range(-76.0, -46.0) * scale,
                sprite: index % 4,
            })
            .collect();
        Self {
            width: width as f32,
            height: height as f32,
            floor: floor as f32,
            scale,
            rng,
            time: 0.0,
            sun: 0.0,
            cloud: 0.0,
            dark: 0.0,
            rain: 0.0,
            wind: 0.0,
            snow: 0.0,
            keeps_snow: false,
            parting: 0.0,
            drops: Vec::new(),
            splashes: Vec::new(),
            flakes: Vec::new(),
            snowdrift: vec![0.0; width as usize],
            clouds,
            sprites,
            painted: Vec::new(),
            painted_look: None,
            painted_sun: None,
            bolt: None,
            next_bolt: 2.5,
        }
    }

    pub fn is_clear(&self) -> bool {
        self.sun <= 0.0
            && self.cloud <= 0.0
            && self.drops.is_empty()
            && self.splashes.is_empty()
            && self.flakes.is_empty()
            && self.bolt.is_none()
            && self.snowdrift.iter().all(|depth| *depth <= 0.0)
    }

    pub fn is_still(&self) -> bool {
        self.sun <= 0.0
            && self.cloud <= 0.0
            && self.drops.is_empty()
            && self.splashes.is_empty()
            && self.flakes.is_empty()
            && self.bolt.is_none()
            && self.keeps_snow
    }

    pub fn set_floor(&mut self, floor: i32) {
        self.floor = floor as f32;
    }

    pub fn step(&mut self, dt: f32, outlook: Outlook, cursor_y: Option<f32>) {
        let Outlook { weather, strength, showing } = outlook;
        self.time += dt;
        self.keeps_snow = weather == Weather::Snow;
        let sun_up = weather == Weather::Sun && showing;
        let storm = weather == Weather::Storm && showing;
        let is = |yes: bool| if yes { 1.0 } else { 0.0 };

        ease(&mut self.sun, is(sun_up), 0.7, dt);
        ease(&mut self.cloud, is(weather != Weather::Sun && showing), 0.6, dt);
        ease(&mut self.dark, is(storm), 0.7, dt);
        ease(&mut self.wind, is(storm), 0.5, dt);
        let pouring = match weather {
            _ if !showing => 0.0,
            Weather::Storm => 1.0,
            Weather::Rain => 0.3 + strength * 0.4,
            _ => 0.0,
        };
        ease(&mut self.rain, pouring, 0.4, dt);
        ease(&mut self.snow, is(weather == Weather::Snow && showing), 0.4, dt);
        let near_clouds = cursor_y.is_some_and(|y| y < 130.0 * self.scale);
        ease(&mut self.parting, is(near_clouds), 4.0, dt);

        for cloud in &mut self.clouds {
            cloud.x += CLOUD_SPEED * self.scale * (1.0 + self.wind * 5.0) * dt;
        }
        let lap = self.clouds.len() as f32 * 190.0 * self.scale;
        for cloud in &mut self.clouds {
            if cloud.x > self.width {
                cloud.x -= lap;
            }
        }

        self.step_rain(dt);
        self.step_snow(dt);
        self.step_lightning(dt, storm);
    }

    fn lean(&self) -> f32 {
        0.06 + self.wind * 0.28
    }

    fn step_rain(&mut self, dt: f32) {
        let full = self.width / self.scale * 0.3;
        let wanted = if self.cloud > 0.6 { (full * self.rain) as usize } else { 0 };
        let lean = self.lean();
        let reach = self.floor * lean;
        let adding = ((full * dt * 2.0).ceil() as usize).min(wanted.saturating_sub(self.drops.len()));
        for _ in 0..adding {
            self.drops.push(Drop {
                x: self.rng.range(-reach, self.width),
                y: self.rng.range(-0.6, 0.05) * self.floor,
                depth: self.rng.range(0.45, 1.0),
            });
        }
        let mut index = 0;
        while index < self.drops.len() {
            let drop = &mut self.drops[index];
            let speed = (900.0 + 500.0 * self.wind) * self.scale * drop.depth;
            drop.y += speed * dt;
            drop.x += speed * lean * dt;
            if drop.y < self.floor {
                index += 1;
                continue;
            }
            let (x, depth) = (drop.x, drop.depth);
            if depth > 0.7 {
                for _ in 0..2 {
                    self.splashes.push(Splash {
                        x,
                        y: self.floor - 1.0,
                        vx: self.rng.range(-70.0, 70.0) * self.scale,
                        vy: self.rng.range(-150.0, -70.0) * self.scale,
                    });
                }
            }
            if self.drops.len() > wanted {
                self.drops.swap_remove(index);
            } else {
                let x = self.rng.range(-reach, self.width);
                let y = self.rng.range(-0.25, 0.03) * self.floor;
                let drop = &mut self.drops[index];
                (drop.x, drop.y) = (x, y);
                index += 1;
            }
        }
        for splash in &mut self.splashes {
            splash.vy += GRAVITY * self.scale * dt;
            splash.x += splash.vx * dt;
            splash.y += splash.vy * dt;
        }
        let floor = self.floor;
        self.splashes.retain(|splash| splash.y < floor);
    }

    fn step_snow(&mut self, dt: f32) {
        let full = self.width / self.scale * 0.11;
        let wanted = if self.cloud > 0.6 { (full * self.snow) as usize } else { 0 };
        let adding = ((full * dt * 0.25).ceil() as usize).min(wanted.saturating_sub(self.flakes.len()));
        for _ in 0..adding {
            let flake = self.new_flake();
            self.flakes.push(flake);
        }
        let mut index = 0;
        while index < self.flakes.len() {
            let flake = &mut self.flakes[index];
            let fall = (35.0 + 22.0 * flake.size) * self.scale;
            flake.y += fall * dt;
            flake.x += (self.time * 1.3 + flake.sway).sin() * 22.0 * self.scale * dt;
            let column = flake.x.clamp(0.0, self.width - 1.0) as usize;
            if flake.y < self.floor - self.snowdrift[column] {
                index += 1;
                continue;
            }
            let size = flake.size;
            self.settle(column, size);
            if self.flakes.len() > wanted {
                self.flakes.swap_remove(index);
            } else {
                self.flakes[index] = self.new_flake();
                index += 1;
            }
        }
        if !self.keeps_snow {
            let melt = (6.0 + self.rain * 12.0) * self.scale * dt;
            for depth in &mut self.snowdrift {
                *depth = (*depth - melt).max(0.0);
            }
        }
    }

    pub fn let_snow_lie(&mut self, seconds: f32) {
        let flakes = (self.width / self.scale * 0.017 * seconds.min(1200.0)) as usize;
        for _ in 0..flakes {
            let column = (self.rng.unit() * self.width) as usize;
            let size = self.rng.range(1.3, 4.2);
            self.settle(column, size);
        }
    }

    fn new_flake(&mut self) -> Flake {
        Flake {
            x: self.rng.range(0.0, self.width),
            y: self.rng.range(-0.1, 0.05) * self.floor,
            size: self.rng.range(1.3, 4.2),
            sway: self.rng.range(0.0, TAU),
        }
    }

    fn settle(&mut self, column: usize, size: f32) {
        let spread = (26.0 * self.scale) as i32;
        let deepest = DEEPEST_SNOW * self.scale;
        for offset in -spread..=spread {
            let spot = column as i32 + offset;
            if spot < 0 || spot >= self.snowdrift.len() as i32 {
                continue;
            }
            let falloff = smooth(1.0 - offset.abs() as f32 / (spread + 1) as f32);
            let depth = &mut self.snowdrift[spot as usize];
            let room = 1.0 - *depth / deepest;
            *depth += size * 0.35 * self.scale * falloff * room.max(0.0);
        }
    }

    fn step_lightning(&mut self, dt: f32, storm: bool) {
        if let Some(bolt) = &mut self.bolt {
            bolt.age += dt;
            if bolt.age > 0.7 {
                self.bolt = None;
            }
        }
        if !storm || self.dark < 0.9 {
            return;
        }
        self.next_bolt -= dt;
        if self.next_bolt <= 0.0 {
            self.next_bolt = self.rng.range(4.0, 9.0);
            let start = self.under_a_cloud();
            let length = self.rng.range(0.45, 0.8) * self.floor;
            self.bolt = Some(strike(&mut self.rng, start, length, self.scale));
        }
    }

    fn under_a_cloud(&mut self) -> Point {
        let on_screen = |cloud: &&Cloud| cloud.x > -100.0 * self.scale && cloud.x < self.width - 230.0 * self.scale;
        let clouds: Vec<Point> = self.clouds.iter().filter(on_screen).map(|cloud| (cloud.x, cloud.y)).collect();
        let picked = clouds.get((self.rng.unit() * clouds.len() as f32) as usize).copied().unwrap_or((0.0, 0.0));
        (picked.0 + 165.0 * self.scale, picked.1 + 90.0 * self.scale)
    }

    pub fn draw(&mut self, canvas: &mut Canvas) {
        self.draw_sun(canvas);
        self.draw_bolt(canvas);
        self.draw_rain(canvas);
        self.draw_snow(canvas);
        self.draw_clouds(canvas);
    }

    fn draw_sun(&mut self, canvas: &mut Canvas) {
        if self.sun <= 0.0 {
            return;
        }
        let up = smooth(self.sun);
        let reach = SUN_RADIUS * SUN_REACH * self.scale;
        let visible = 0.9 * up * (1.0 - 0.7 * self.parting);
        let look = ((self.time * SUN_REDRAWS_PER_SECOND) as u32, (visible * 64.0) as u32);
        if self.painted_sun.as_ref().is_none_or(|(painted, _)| *painted != look) {
            self.painted_sun = Some((look, paint_sun(self.scale, self.time * 0.02, visible)));
        }
        let left = self.width * 0.8 - reach;
        let top = up * (reach + 86.0 * self.scale) - 2.0 * reach;
        if let Some((_, picture)) = &self.painted_sun {
            canvas.stamp(picture, left as i32, top as i32);
        }
    }

    fn draw_clouds(&mut self, canvas: &mut Canvas) {
        if self.cloud <= 0.0 {
            return;
        }
        let flash = self.bolt.as_ref().map_or(0.0, |bolt| glow(bolt.age) * 0.55);
        let visible = (0.8 + 0.06 * self.dark) * (1.0 - 0.75 * self.parting);
        let look = [flash, self.dark, visible].map(|part| (part * 64.0) as u8);
        if self.painted_look != Some(look) {
            let shade = Rgb(150, 168, 196).mix(Rgb(44, 50, 72), self.dark).mix(Rgb(200, 205, 255), flash);
            let bright = Rgb(240, 245, 252).mix(Rgb(112, 122, 150), self.dark).mix(Rgb(255, 255, 255), flash);
            self.painted = self.sprites.iter().map(|sprite| paint(sprite, shade, bright, visible)).collect();
            self.painted_look = Some(look);
        }
        let hidden = (1.0 - smooth(self.cloud)) * 190.0 * self.scale;
        for cloud in &self.clouds {
            canvas.stamp(&self.painted[cloud.sprite], cloud.x as i32, (cloud.y - hidden) as i32);
        }
    }

    fn draw_bolt(&self, canvas: &mut Canvas) {
        let Some(bolt) = &self.bolt else { return };
        let visible = glow(bolt.age);
        canvas.touch(bolt.area.left, bolt.area.top, bolt.area.right, bolt.area.bottom);
        for spark in &bolt.sparks {
            canvas.dot(spark.x, spark.y, spark.color, spark.alpha * visible);
        }
    }

    fn draw_rain(&self, canvas: &mut Canvas) {
        let color = Rgb(112, 176, 242);
        for drop in &self.drops {
            let length = (16.0 + 14.0 * self.wind) * drop.depth * self.scale * 2.4;
            let width = 2.3 * drop.depth * self.scale;
            canvas.streak(drop.x, drop.y, length, self.lean(), width, color, drop.depth);
        }
        for splash in &self.splashes {
            canvas.disc(splash.x, splash.y, 1.2 * self.scale, color, 0.75);
        }
    }

    fn draw_snow(&self, canvas: &mut Canvas) {
        let outline = Rgb(112, 146, 200);
        let white = Rgb(250, 252, 255);
        let flake_white = Rgb(222, 235, 255);
        for flake in &self.flakes {
            let radius = flake.size * self.scale;
            canvas.disc(flake.x, flake.y, radius + 0.9 * self.scale, outline, 0.35);
            canvas.disc(flake.x, flake.y, radius, flake_white, 0.95);
        }
        let rim = 2.5 * self.scale;
        let deepest = self.snowdrift.iter().fold(0.0f32, |most, depth| most.max(*depth));
        if deepest > 0.0 {
            canvas.touch(0, (self.floor - deepest) as i32 - 1, self.width as i32, self.floor as i32 + 1);
        }
        for (x, depth) in self.snowdrift.iter().enumerate() {
            if *depth <= 0.0 {
                continue;
            }
            let top = self.floor - depth;
            for y in top as i32..(self.floor.min(self.height)) as i32 {
                let below = y as f32 + 1.0 - top;
                let color = outline.mix(white, (below / rim).clamp(0.35, 1.0));
                canvas.dot(x as i32, y, color, 0.96 * below.min(1.0));
            }
        }
    }
}

fn glow(age: f32) -> f32 {
    (1.0 - age / 0.7).clamp(0.0, 1.0).powf(1.5)
}

fn paint(sprite: &Sprite, shade: Rgb, bright: Rgb, visible: f32) -> Picture {
    let tints: Vec<Rgb> = (0..256).map(|light| shade.mix(bright, light as f32 / 255.0)).collect();
    let strength = (visible * 256.0) as u32;
    let pixels = sprite
        .alpha
        .iter()
        .zip(&sprite.light)
        .map(|(alpha, light)| premultiplied(tints[*light as usize], (*alpha as u32 * strength) >> 8))
        .collect();
    Picture { pixels, width: sprite.width, height: sprite.height }
}

fn paint_sun(scale: f32, turned: f32, visible: f32) -> Picture {
    let radius = SUN_RADIUS * scale;
    let reach = radius * SUN_REACH;
    let size = (reach * 2.0) as i32;
    let mut pixels = vec![0; (size * size) as usize];
    let mut canvas = Canvas::new(&mut pixels, size, size);
    for py in 0..size {
        for px in 0..size {
            let (dx, dy) = (px as f32 - reach, py as f32 - reach);
            let distance = dx.hypot(dy);
            if distance > reach {
                continue;
            }
            let halo = (1.0 - distance / reach).powi(2) * 0.45;
            let turn = (dy.atan2(dx) / TAU + turned).rem_euclid(1.0) * 12.0;
            let ray_start = radius * 1.25;
            let ray_end = radius * if turn as i32 % 2 == 0 { 1.85 } else { 1.6 };
            let along = ((distance - ray_start) / (ray_end - ray_start)).clamp(0.0, 1.0);
            let half_width = radius * 0.13 * (1.0 - along * 0.7);
            let sideways = ((turn.fract() - 0.5) * TAU / 12.0).sin().abs() * distance;
            let ray = (half_width - sideways + 0.5).clamp(0.0, 1.0)
                * (distance - ray_start + 0.5).clamp(0.0, 1.0)
                * (ray_end - distance + 0.5).clamp(0.0, 1.0);
            let disc = (radius - distance + 0.5).clamp(0.0, 1.0);
            canvas.dot(px, py, Rgb(255, 190, 40), visible * halo.max(ray));
            canvas.dot(px, py, Rgb(255, 208, 64), visible * disc);
        }
    }
    Picture { pixels, width: size, height: size }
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

fn strike(rng: &mut Rng, start: Point, length: f32, scale: f32) -> Bolt {
    let mut segments = Vec::new();
    fork(rng, &mut segments, start, length, 0.0, 3.2 * scale, scale, 2);

    let halo = |thick: f32| thick * 5.0;
    let bound = |pick: fn(Point) -> f32| {
        let ends = segments.iter().flat_map(|(from, to, thick)| {
            [(pick(*from), *thick), (pick(*to), *thick)].map(|(at, thick)| (at - halo(thick), at + halo(thick)))
        });
        ends.fold((f32::MAX, f32::MIN), |(low, high), (a, b)| (low.min(a), high.max(b)))
    };
    let (left, right) = bound(|point| point.0);
    let (top, bottom) = bound(|point| point.1);
    let (left, top) = (left as i32, top as i32);
    let (columns, rows) = (right as i32 - left + 1, bottom as i32 - top + 1);

    let area = Area { left, top, right: left + columns, bottom: top + rows };
    let mut cells = vec![(0u8, 0u8); (columns * rows) as usize];
    for (from, to, thick) in segments {
        let halo = halo(thick);
        let (dx, dy) = (to.0 - from.0, to.1 - from.1);
        let square = (dx * dx + dy * dy).max(0.01);
        for py in (from.1.min(to.1) - halo) as i32..(from.1.max(to.1) + halo) as i32 {
            for px in (from.0.min(to.0) - halo) as i32..(from.0.max(to.0) + halo) as i32 {
                let (rx, ry) = (px as f32 - from.0, py as f32 - from.1);
                let along = ((rx * dx + ry * dy) / square).clamp(0.0, 1.0);
                let distance = (rx - dx * along).hypot(ry - dy * along);
                let core = (thick / 2.0 - distance + 0.5).clamp(0.0, 1.0);
                let around = (1.0 - distance / halo).max(0.0).powi(2) * 0.65;
                let cell = &mut cells[((py - top) * columns + px - left) as usize];
                cell.0 = cell.0.max((core.max(around) * 255.0) as u8);
                cell.1 = cell.1.max((core * 255.0) as u8);
            }
        }
    }
    let sparks = cells.iter().enumerate().filter(|(_, cell)| cell.0 > 0).map(|(index, (alpha, light))| Spark {
        x: left + index as i32 % columns,
        y: top + index as i32 / columns,
        alpha: *alpha as f32 / 255.0,
        color: Rgb(130, 140, 255).mix(Rgb(255, 255, 255), *light as f32 / 255.0),
    });
    Bolt { age: 0.0, area, sparks: sparks.collect() }
}

type Point = (f32, f32);

#[allow(clippy::too_many_arguments)]
fn fork(
    rng: &mut Rng,
    segments: &mut Vec<(Point, Point, f32)>,
    start: Point,
    length: f32,
    slant: f32,
    thick: f32,
    scale: f32,
    forks: u32,
) {
    let mut from = start;
    let steps = (length / (26.0 * scale)).ceil().max(2.0) as i32;
    for step in 0..steps {
        let wander = rng.range(-0.9, 0.9) + slant;
        let drop = length / steps as f32;
        let to = (from.0 + wander * drop, from.1 + drop);
        let taper = 1.0 - 0.6 * step as f32 / steps as f32;
        segments.push((from, to, thick * taper));
        if forks > 0 && step > 1 && rng.unit() < 0.2 {
            let side = if rng.unit() < 0.5 { -0.8 } else { 0.8 };
            let left = length * (1.0 - step as f32 / steps as f32) * 0.5;
            fork(rng, segments, to, left, side, thick * 0.55, scale, forks - 1);
        }
        from = to;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run(sky: &mut Sky, weather: Weather, seconds: f32) {
        run_showing(sky, weather, seconds, true);
    }

    fn run_showing(sky: &mut Sky, weather: Weather, seconds: f32, showing: bool) {
        for _ in 0..(seconds * 30.0) as i32 {
            sky.step(1.0 / 30.0, Outlook { weather, strength: 1.0, showing }, None);
        }
    }

    fn sky() -> Sky {
        Sky::new(800, 450, 420, 1.0, 7)
    }

    #[test]
    fn the_sun_sets_and_leaves_an_empty_screen() {
        let mut sky = sky();
        run(&mut sky, Weather::Sun, 5.0);
        assert!(!sky.is_clear());
        run_showing(&mut sky, Weather::Sun, 5.0, false);
        assert!(sky.is_clear());
    }

    #[test]
    fn snow_piles_up_to_a_limit_then_melts() {
        let mut sky = sky();
        run(&mut sky, Weather::Snow, 600.0);
        let deepest = sky.snowdrift.iter().fold(0.0f32, |most, depth| most.max(*depth));
        assert!(deepest > 10.0 && deepest <= DEEPEST_SNOW, "{deepest}");
        run_showing(&mut sky, Weather::Snow, 40.0, false);
        assert!(sky.is_still() && !sky.is_clear());
        run_showing(&mut sky, Weather::Sun, 12.0, false);
        assert!(sky.is_clear());
    }

    #[test]
    fn snow_that_fell_unseen_is_there_on_return() {
        let mut sky = sky();
        sky.let_snow_lie(900.0);
        assert!(sky.snowdrift.iter().all(|depth| *depth > 10.0));
        run_showing(&mut sky, Weather::Sun, 12.0, false);
        assert!(sky.is_clear());
    }

    #[test]
    fn storms_clear_up_completely() {
        let mut sky = sky();
        run(&mut sky, Weather::Storm, 20.0);
        assert!(sky.drops.len() > 100);
        run_showing(&mut sky, Weather::Sun, 10.0, false);
        assert!(sky.is_clear());
    }

    #[test]
    fn everything_drawn_is_inside_the_touched_area() {
        for weather in Weather::ALL {
            let mut sky = sky();
            for _ in 0..40 {
                run(&mut sky, weather, 0.5);
                let mut pixels = vec![0; 800 * 450];
                let mut canvas = Canvas::new(&mut pixels, 800, 450);
                sky.draw(&mut canvas);
                let touched = canvas.touched;
                canvas.clear(touched);
                assert!(pixels.iter().all(|pixel| *pixel == 0), "{weather:?}");
            }
        }
    }

    #[test]
    fn nothing_is_drawn_below_the_floor() {
        let mut sky = sky();
        let mut pixels = vec![0; 800 * 450];
        for weather in [Weather::Snow, Weather::Storm] {
            run(&mut sky, weather, 30.0);
            let mut canvas = Canvas::new(&mut pixels, 800, 450);
            sky.draw(&mut canvas);
        }
        assert!(pixels[800 * 424..].iter().all(|pixel| *pixel == 0));
    }
}
