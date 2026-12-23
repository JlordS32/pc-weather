use super::space::{smooth, wave, Space};
use crate::canvas::{Canvas, Picture, Rgb};
use crate::rng::Rng;
use std::f32::consts::TAU;

const SUN_RADIUS: f32 = 46.0;
const SUN_REACH: f32 = 2.3;
const REDRAWS_PER_SECOND: f32 = 8.0;
const RAINBOW_RADIUS: f32 = 430.0;
const RAINBOW_BAND: f32 = 13.0;
const RAINBOW: [Rgb; 6] =
    [Rgb(240, 84, 84), Rgb(250, 156, 70), Rgb(250, 214, 80), Rgb(96, 200, 120), Rgb(80, 160, 240), Rgb(150, 110, 220)];

type Look = (u32, u32, bool);

struct Star {
    x: f32,
    y: f32,
    size: f32,
    twinkle: f32,
}

pub struct Lights {
    stars: Vec<Star>,
    painted: Option<(Look, Picture)>,
    painted_rainbow: Option<(u32, Picture)>,
}

impl Lights {
    pub fn new(space: &Space, rng: &mut Rng) -> Self {
        let stars = (0..(space.width / space.scale / 38.0) as usize)
            .map(|_| Star {
                x: rng.unit() * space.width,
                y: rng.unit().powi(2) * space.floor * 0.4 + 8.0 * space.scale,
                size: rng.range(0.9, 2.2),
                twinkle: rng.unit(),
            })
            .collect();
        Self { stars, painted: None, painted_rainbow: None }
    }

    pub fn draw_sun_or_moon(
        &mut self,
        canvas: &mut Canvas,
        space: &Space,
        time: f32,
        level: f32,
        is_night: bool,
        visible: f32,
    ) {
        if level <= 0.0 {
            return;
        }
        let up = smooth(level);
        let visible = 0.92 * up * visible;
        if is_night {
            self.draw_stars(canvas, space, time, up);
        }
        let turn = if is_night { 0 } else { (time * REDRAWS_PER_SECOND) as u32 };
        let look = (turn, (visible * 64.0) as u32, is_night);
        if self.painted.as_ref().is_none_or(|(painted, _)| *painted != look) {
            let picture =
                if is_night { paint_moon(space.scale, visible) } else { paint_sun(space.scale, time * 0.02, visible) };
            self.painted = Some((look, picture));
        }
        let reach = SUN_RADIUS * SUN_REACH * space.scale;
        let left = space.width * 0.8 - reach;
        let top = up * (reach + 86.0 * space.scale) - 2.0 * reach;
        if let Some((_, picture)) = &self.painted {
            canvas.stamp(picture, left as i32, top as i32);
        }
    }

    fn draw_stars(&self, canvas: &mut Canvas, space: &Space, time: f32, level: f32) {
        for star in &self.stars {
            let shine = 0.65 + 0.35 * wave(time, 0.35, star.twinkle);
            let radius = star.size * space.scale;
            canvas.disc(star.x, star.y, radius * 2.4, Rgb(150, 180, 255), 0.22 * shine * level);
            canvas.disc(star.x, star.y, radius, Rgb(255, 250, 225), shine * level);
        }
    }

    pub fn draw_rainbow(&mut self, canvas: &mut Canvas, space: &Space, level: f32) {
        let look = (smooth(level) * 32.0) as u32;
        if look == 0 {
            return;
        }
        if self.painted_rainbow.as_ref().is_none_or(|(painted, _)| *painted != look) {
            self.painted_rainbow = Some((look, paint_rainbow(space.scale, look as f32 / 32.0 * 0.62)));
        }
        if let Some((_, picture)) = &self.painted_rainbow {
            let left = space.width * 0.42 - picture.width as f32 / 2.0;
            canvas.stamp(picture, left as i32, space.floor as i32 - picture.height);
        }
    }
}

fn paint_rainbow(scale: f32, visible: f32) -> Picture {
    let outer = RAINBOW_RADIUS * scale;
    let band = RAINBOW_BAND * scale;
    let (width, height) = ((outer * 2.0) as i32 + 2, outer as i32 + 2);
    let mut pixels = vec![0; (width * height) as usize];
    let mut canvas = Canvas::new(&mut pixels, width, height);
    for y in 0..height {
        for x in 0..width {
            let distance = (x as f32 - outer).hypot(outer - y as f32);
            let across = (outer - distance) / band;
            if across <= 0.0 || across >= RAINBOW.len() as f32 {
                continue;
            }
            let low = (y as f32 / outer).powi(3);
            let edge = (across.min(RAINBOW.len() as f32 - across) * 2.0).min(1.0);
            let (first, part) = ((across - 0.5).max(0.0) as usize, (across - 0.5).max(0.0).fract());
            let color = RAINBOW[first].mix(RAINBOW[(first + 1).min(RAINBOW.len() - 1)], part);
            canvas.dot(x, y, color, visible * edge * (1.0 - 0.75 * low));
        }
    }
    Picture { pixels, width, height }
}

fn paint_moon(scale: f32, visible: f32) -> Picture {
    let radius = SUN_RADIUS * 0.86 * scale;
    let reach = SUN_RADIUS * SUN_REACH * scale;
    let size = (reach * 2.0) as i32;
    let mut pixels = vec![0; (size * size) as usize];
    let mut canvas = Canvas::new(&mut pixels, size, size);
    let bite = (reach + radius * 0.46, reach - radius * 0.22);
    for y in 0..size {
        for x in 0..size {
            let distance = (x as f32 - reach).hypot(y as f32 - reach);
            let bitten = (x as f32 - bite.0).hypot(y as f32 - bite.1) - radius * 0.86;
            let halo = (1.0 - distance / reach).max(0.0).powi(2) * 0.3;
            let moon = (radius - distance + 0.5).clamp(0.0, 1.0) * (bitten + 0.5).clamp(0.0, 1.0);
            canvas.dot(x, y, Rgb(170, 190, 250), visible * halo);
            canvas.dot(x, y, Rgb(250, 241, 205), visible * moon);
        }
    }
    Picture { pixels, width: size, height: size }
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
