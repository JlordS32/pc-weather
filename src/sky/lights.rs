use super::space::{smooth, wave, Space};
use super::sprite::{Puff, Row, Sprite, Tones};
use crate::canvas::{coverage, palette, shape, Canvas, Picture, Rgb};
use crate::rng::Rng;
use std::f32::consts::TAU;

const SUN_RADIUS: f32 = 42.0;
const SUN_REACH: f32 = 2.2;
const ORB_ACROSS: f32 = 0.8;
const ORB_DOWN: f32 = 100.0;
const STAR_ROOM: f32 = 16.0;
const REDRAWS_PER_SECOND: f32 = 8.0;
const RAYS: f32 = 12.0;
const RAINBOW_RADIUS: f32 = 430.0;
const RAINBOW_BAND: f32 = 14.0;
const RAINBOW: [Rgb; 6] = [palette::CORAL, palette::AMBER, palette::GOLD, palette::FERN, palette::RAIN, palette::PLUM];
const BOW_CLOUD: Tones =
    Tones { ink: palette::EDGE, deep: Rgb(172, 192, 236), shade: Rgb(212, 224, 250), face: Rgb(252, 253, 255) };
const SPARKLE_SHINES: usize = 4;
const SPARKLE_SIZES: usize = 3;

type Look = (u32, u32, bool);

struct Star {
    x: f32,
    y: f32,
    size: usize,
    twinkle: f32,
}

pub struct Lights {
    stars: Vec<Star>,
    sparkles: Vec<Picture>,
    painted: Option<(Look, Picture)>,
    painted_rainbow: Option<(u32, Picture)>,
}

impl Lights {
    pub fn new(space: &Space, rng: &mut Rng) -> Self {
        let mut stars: Vec<Star> = (0..(space.width / space.scale / 56.0) as usize)
            .map(|_| Star {
                x: rng.unit() * space.width,
                y: rng.unit().powi(2) * space.floor * 0.26 + 14.0 * space.scale,
                size: (rng.unit().powi(2) * SPARKLE_SIZES as f32) as usize,
                twinkle: rng.unit(),
            })
            .collect();
        stars.retain(|star| is_off_the_moon(space, (star.x, star.y)));
        Self { stars, sparkles: Vec::new(), painted: None, painted_rainbow: None }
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
        let visible = 0.94 * up * visible;
        if is_night {
            self.draw_stars(canvas, space, time, up);
        }
        let turn = if is_night { 0 } else { (time * REDRAWS_PER_SECOND) as u32 };
        let look = (turn, (visible * 64.0) as u32, is_night);
        if self.painted.as_ref().is_none_or(|(painted, _)| *painted != look) {
            let picture = if is_night { paint_moon(space.scale) } else { paint_sun(space.scale, time * 0.012) };
            self.painted = Some((look, picture.faded(visible)));
        }
        let reach = SUN_RADIUS * SUN_REACH * space.scale;
        let left = space.width * ORB_ACROSS - reach;
        let top = up * (reach + ORB_DOWN * space.scale) - 2.0 * reach;
        if let Some((_, picture)) = &self.painted {
            canvas.stamp(picture, left as i32, top as i32);
        }
    }

    fn draw_stars(&mut self, canvas: &mut Canvas, space: &Space, time: f32, level: f32) {
        if self.sparkles.is_empty() {
            self.sparkles = (0..SPARKLE_SIZES * SPARKLE_SHINES)
                .map(|index| {
                    let radius = (5.5 + 2.5 * (index / SPARKLE_SHINES) as f32) * space.scale;
                    let shine = 0.55 + 0.45 * (index % SPARKLE_SHINES) as f32 / (SPARKLE_SHINES - 1) as f32;
                    paint_sparkle(radius, space.scale).faded(shine)
                })
                .collect();
        }
        if level < 0.5 {
            return;
        }
        for star in &self.stars {
            let shine = 0.5 + 0.49 * wave(time, 0.25, star.twinkle);
            let picture = &self.sparkles[star.size * SPARKLE_SHINES + (shine * SPARKLE_SHINES as f32) as usize];
            canvas.stamp(picture, star.x as i32 - picture.width / 2, star.y as i32 - picture.height / 2);
        }
    }

    pub fn draw_rainbow(&mut self, canvas: &mut Canvas, space: &Space, level: f32) {
        let look = (smooth(level) * 32.0) as u32;
        if look == 0 {
            return;
        }
        if self.painted_rainbow.as_ref().is_none_or(|(painted, _)| *painted != look) {
            self.painted_rainbow = Some((look, paint_rainbow(space.scale, look as f32 / 32.0)));
        }
        if let Some((_, picture)) = &self.painted_rainbow {
            let left = space.width * 0.42 - picture.width as f32 / 2.0;
            canvas.stamp(picture, left as i32, space.floor as i32 - picture.height);
        }
    }
}

fn is_off_the_moon(space: &Space, star: shape::Point) -> bool {
    let across = space.width * ORB_ACROSS;
    let (from, to) = ((across, 0.0), (across, ORB_DOWN * space.scale));
    shape::capsule(star, from, to, (SUN_RADIUS + STAR_ROOM) * space.scale) > 0.0
}

fn paint_rainbow(scale: f32, visible: f32) -> Picture {
    let outer = RAINBOW_RADIUS * scale;
    let band = RAINBOW_BAND * scale;
    let margin = 80.0 * scale;
    let (width, height) = (((outer + margin) * 2.0) as i32, outer as i32 + 4);
    let middle = (width as f32 / 2.0, height as f32);
    let inner = outer - band * RAINBOW.len() as f32;
    let arc = Picture::draw(width, height, |canvas| {
        for y in 0..height {
            for x in 0..width {
                let distance = (x as f32 - middle.0).hypot(middle.1 - y as f32);
                if distance < inner - 3.0 || distance > outer + 3.0 {
                    continue;
                }
                let across = ((outer - distance) / band).clamp(0.0, RAINBOW.len() as f32 - 1.0);
                let ring = (distance - (outer + inner) / 2.0).abs() - (outer - inner) / 2.0;
                canvas.dot(x, y, palette::INK, 0.5 * coverage(ring - 1.6 * scale));
                canvas.dot(x, y, RAINBOW[across as usize], coverage(ring));
                let seam = coverage((across.fract() * band - 0.8 * scale).abs() - 0.6 * scale);
                canvas.dot(x, y, palette::MIST, 0.7 * seam * coverage(ring) * coverage(1.0 - across));
            }
        }
    });
    let mut arc = arc.faded(0.56 * visible);
    let feet = paint_feet(width, height, scale, [middle.0 - (outer + inner) / 2.0, middle.0 + (outer + inner) / 2.0]);
    let feet = feet.faded(0.96 * visible);
    Canvas::new(&mut arc.pixels, width, height).stamp(&feet, 0, height - feet.height);
    arc
}

fn paint_feet(width: i32, height: i32, scale: f32, middles: [f32; 2]) -> Picture {
    let tall = (84.0 * scale) as i32;
    let mut sprite = Sprite::blank(width, tall.min(height));
    let floor = sprite.height as f32;
    for middle in middles {
        let puffs = [(-40.0, -10.0, 24.0), (-12.0, -28.0, 33.0), (24.0, -18.0, 29.0), (48.0, -4.0, 20.0)];
        let puffs =
            puffs.map(|(x, y, radius)| Puff { x: middle + x * scale, y: floor + y * scale, radius: radius * scale });
        sprite.add_cloud(&puffs, scale, Row::Front);
    }
    sprite.paint(BOW_CLOUD, 1.0)
}

fn sparkle(point: shape::Point, (cx, cy): shape::Point, radius: f32) -> f32 {
    let (dx, dy) = ((point.0 - cx).abs() / radius, (point.1 - cy).abs() / radius);
    let pinched = (dx.powf(0.6) + dy.powf(0.6)).powf(1.0 / 0.6);
    (pinched - 1.0) * radius * 0.5
}

fn paint_sparkle(radius: f32, scale: f32) -> Picture {
    let size = (radius * 2.0 + 8.0 * scale) as i32;
    let middle = (size as f32 / 2.0, size as f32 / 2.0);
    Picture::draw(size, size, |canvas| {
        let bounds = (0.0, 0.0, size as f32, size as f32);
        canvas.fill(bounds, palette::EDGE, 0.8, |point| sparkle(point, middle, radius) - 1.4 * scale);
        canvas.fill(bounds, palette::MOON, 1.0, |point| sparkle(point, middle, radius));
    })
}

fn paint_moon(scale: f32) -> Picture {
    let radius = SUN_RADIUS * scale;
    let reach = SUN_RADIUS * SUN_REACH * scale;
    let size = (reach * 2.0) as i32;
    let middle = (reach, reach);
    let bite = (reach + radius * 0.56, reach - radius * 0.34);
    let crescent =
        |point: shape::Point| shape::circle(point, middle, radius).max(-shape::circle(point, bite, radius * 0.82));
    Picture::draw(size, size, |canvas| {
        let bounds = (reach - radius, reach - radius, reach + radius, reach + radius);
        halo(canvas, middle, radius, reach, Rgb(160, 176, 248), 0.3);
        canvas.inked(bounds, palette::MOON, palette::EDGE, 2.6 * scale, crescent);
        canvas.fill(bounds, Rgb(232, 208, 150), 1.0, |point| {
            crescent(point).max(-shape::circle(point, (reach + radius * 0.16, reach - radius * 0.14), radius))
        });
        for (x, y, size) in [(-0.56, 0.02, 0.13), (-0.3, 0.46, 0.09), (-0.52, -0.38, 0.06)] {
            let spot = (reach + x * radius, reach + y * radius);
            canvas.disc(spot.0, spot.1, size * radius, Rgb(232, 208, 150), 1.0);
        }
    })
}

fn halo(canvas: &mut Canvas, (cx, cy): shape::Point, from: f32, to: f32, color: Rgb, strength: f32) {
    for y in 0..canvas.height {
        for x in 0..canvas.width {
            let distance = (x as f32 - cx).hypot(y as f32 - cy);
            let fade = 1.0 - ((distance - from) / (to - from)).clamp(0.0, 1.0);
            canvas.dot(x, y, color, strength * fade * fade);
        }
    }
}

fn ray((x, y): shape::Point, radius: f32, turned: f32) -> f32 {
    let step = TAU / RAYS;
    let angle = y.atan2(x) - turned * TAU;
    let index = (angle / step).round();
    let (sin, cos) = (angle - index * step).sin_cos();
    let distance = x.hypot(y);
    let (from, to, thick) = if index.rem_euclid(2.0) == 0.0 { (1.4, 1.82, 0.095) } else { (1.42, 1.56, 0.085) };
    shape::capsule((distance * cos, distance * sin), (from * radius, 0.0), (to * radius, 0.0), thick * radius)
}

fn paint_sun(scale: f32, turned: f32) -> Picture {
    let radius = SUN_RADIUS * scale;
    let reach = radius * SUN_REACH;
    let size = (reach * 2.0) as i32;
    let middle = (reach, reach);
    let line = 2.6 * scale;
    let body = |point: shape::Point| shape::circle(point, middle, radius);
    Picture::draw(size, size, |canvas| {
        let all = (0.0, 0.0, size as f32, size as f32);
        let disc = (reach - radius, reach - radius, reach + radius, reach + radius);
        halo(canvas, middle, radius, reach, palette::GOLD, 0.32);
        canvas.inked(all, palette::GOLD, palette::EMBER, line, |(x, y)| {
            if (x - reach).hypot(y - reach) < radius * 1.2 {
                return f32::MAX;
            }
            ray((x - reach, y - reach), radius, turned)
        });
        canvas.inked(disc, palette::GOLD, palette::EMBER, line, body);
        canvas.fill(disc, palette::AMBER, 1.0, |point| {
            body(point).max(-shape::circle(point, (reach - radius * 0.18, reach - radius * 0.22), radius * 0.95))
        });
        canvas.fill(disc, palette::GLINT, 1.0, |point| {
            let band = shape::circle(point, middle, radius * 0.7).abs() - 0.06 * radius;
            let upper_left = shape::circle(point, (reach - radius * 0.6, reach - radius * 0.6), radius * 0.46);
            band.max(upper_left)
        });
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn no_star_sits_on_the_moon() {
        for seed in 1..40 {
            let space = Space { width: 1920.0, floor: 1032.0, scale: 1.0 };
            let lights = Lights::new(&space, &mut Rng::new(seed));
            let moon = (space.width * ORB_ACROSS, ORB_DOWN);
            assert!(!lights.stars.is_empty());
            assert!(lights.stars.iter().all(|star| shape::circle((star.x, star.y), moon, SUN_RADIUS + 14.0) > 0.0));
        }
    }
}
