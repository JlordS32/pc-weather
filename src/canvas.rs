#[derive(Clone, Copy)]
pub struct Rgb(pub u8, pub u8, pub u8);

impl Rgb {
    pub fn mix(self, other: Rgb, amount: f32) -> Rgb {
        let part = |a: u8, b: u8| (a as f32 + (b as f32 - a as f32) * amount) as u8;
        Rgb(part(self.0, other.0), part(self.1, other.1), part(self.2, other.2))
    }
}

pub mod palette {
    use super::Rgb;

    pub const INK: Rgb = Rgb(35, 42, 77);
    pub const EDGE: Rgb = Rgb(88, 108, 170);
    pub const MIST: Rgb = Rgb(244, 247, 255);
    pub const FROST: Rgb = Rgb(184, 202, 242);
    pub const RAIN: Rgb = Rgb(68, 142, 232);
    pub const SPRAY: Rgb = Rgb(150, 204, 255);
    pub const GOLD: Rgb = Rgb(255, 200, 61);
    pub const GLINT: Rgb = Rgb(255, 236, 150);
    pub const AMBER: Rgb = Rgb(244, 150, 46);
    pub const EMBER: Rgb = Rgb(172, 82, 34);
    pub const CORAL: Rgb = Rgb(232, 93, 74);
    pub const FERN: Rgb = Rgb(122, 178, 86);
    pub const PLUM: Rgb = Rgb(138, 108, 214);
    pub const MOON: Rgb = Rgb(253, 240, 196);
}

pub mod shape {
    pub type Point = (f32, f32);

    pub fn circle((x, y): Point, (cx, cy): Point, radius: f32) -> f32 {
        (x - cx).hypot(y - cy) - radius
    }

    pub fn segment((x, y): Point, (ax, ay): Point, (bx, by): Point) -> (f32, f32) {
        let (dx, dy) = (bx - ax, by - ay);
        let along = (((x - ax) * dx + (y - ay) * dy) / (dx * dx + dy * dy).max(0.0001)).clamp(0.0, 1.0);
        ((x - ax - dx * along).hypot(y - ay - dy * along), along)
    }

    pub fn capsule(point: Point, from: Point, to: Point, radius: f32) -> f32 {
        segment(point, from, to).0 - radius
    }

    pub fn rounded_box((x, y): Point, (cx, cy): Point, (half_width, half_height): Point, corner: f32) -> f32 {
        let (dx, dy) = ((x - cx).abs() - half_width + corner, (y - cy).abs() - half_height + corner);
        dx.max(0.0).hypot(dy.max(0.0)) + dx.max(dy).min(0.0) - corner
    }

    pub fn polygon(point: Point, corners: &[Point]) -> f32 {
        let mut nearest = f32::MAX;
        let mut is_inside = false;
        let mut from = corners[corners.len() - 1];
        for &to in corners {
            nearest = nearest.min(segment(point, from, to).0);
            let crosses = (from.1 > point.1) != (to.1 > point.1);
            if crosses && point.0 < from.0 + (point.1 - from.1) / (to.1 - from.1) * (to.0 - from.0) {
                is_inside = !is_inside;
            }
            from = to;
        }
        if is_inside {
            -nearest
        } else {
            nearest
        }
    }
}

pub fn coverage(distance: f32) -> f32 {
    (0.5 - distance).clamp(0.0, 1.0)
}

pub type Bounds = (f32, f32, f32, f32);

#[derive(Clone)]
pub struct Picture {
    pub pixels: Vec<u32>,
    pub width: i32,
    pub height: i32,
}

impl Picture {
    pub fn draw(width: i32, height: i32, paint: impl FnOnce(&mut Canvas)) -> Picture {
        let (width, height) = (width.max(0), height.max(0));
        let mut pixels = vec![0; (width * height) as usize];
        paint(&mut Canvas::new(&mut pixels, width, height));
        Picture { pixels, width, height }
    }

    pub fn faded(mut self, visible: f32) -> Picture {
        let keep = (visible.clamp(0.0, 1.0) * 256.0) as u32;
        for pixel in &mut self.pixels {
            let red_blue = (((*pixel & 0x00ff00ff) * keep) >> 8) & 0x00ff00ff;
            let alpha_green = (((*pixel >> 8) & 0x00ff00ff) * keep) & 0xff00ff00;
            *pixel = red_blue | alpha_green;
        }
        self
    }
}

pub fn premultiplied(color: Rgb, alpha: u32) -> u32 {
    let part = |value: u8| (value as u32 * alpha + 127) / 255;
    alpha << 24 | part(color.0) << 16 | part(color.1) << 8 | part(color.2)
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Area {
    pub left: i32,
    pub top: i32,
    pub right: i32,
    pub bottom: i32,
}

impl Area {
    pub const NOTHING: Area = Area { left: i32::MAX, top: i32::MAX, right: 0, bottom: 0 };

    pub fn is_nothing(&self) -> bool {
        self.left >= self.right || self.top >= self.bottom
    }

    pub fn with(self, other: Area) -> Area {
        Area {
            left: self.left.min(other.left),
            top: self.top.min(other.top),
            right: self.right.max(other.right),
            bottom: self.bottom.max(other.bottom),
        }
    }
}

pub struct Canvas<'a> {
    pub pixels: &'a mut [u32],
    pub width: i32,
    pub height: i32,
    pub touched: Area,
}

impl<'a> Canvas<'a> {
    pub fn new(pixels: &'a mut [u32], width: i32, height: i32) -> Self {
        Self { pixels, width, height, touched: Area::NOTHING }
    }

    pub fn clear(&mut self, area: Area) {
        if area.is_nothing() {
            return;
        }
        for row in area.top..area.bottom {
            let start = (row * self.width) as usize;
            self.pixels[start + area.left as usize..start + area.right as usize].fill(0);
        }
    }

    pub fn touch(&mut self, left: i32, top: i32, right: i32, bottom: i32) {
        let area =
            Area { left: left.max(0), top: top.max(0), right: right.min(self.width), bottom: bottom.min(self.height) };
        if !area.is_nothing() {
            self.touched = self.touched.with(area);
        }
    }

    #[inline]
    pub fn dot(&mut self, x: i32, y: i32, color: Rgb, alpha: f32) {
        if x < 0 || y < 0 || x >= self.width || y >= self.height {
            return;
        }
        let a = (alpha.clamp(0.0, 1.0) * 255.0) as u32;
        if a == 0 {
            return;
        }
        let pixel = &mut self.pixels[(y * self.width + x) as usize];
        let keep = 255 - a;
        let over = |shift: u32, value: u32| {
            let under = (*pixel >> shift) & 255;
            ((value * a + under * keep + 127) / 255) << shift
        };
        *pixel = over(24, 255) | over(16, color.0 as u32) | over(8, color.1 as u32) | over(0, color.2 as u32);
    }

    pub fn stamp(&mut self, picture: &Picture, left: i32, top: i32) {
        self.touch(left, top, left + picture.width, top + picture.height);
        let first = (-left).max(0);
        let last = (self.width - left).min(picture.width);
        if first >= last {
            return;
        }
        for row in (-top).max(0)..(self.height - top).min(picture.height) {
            let from = (row * picture.width + first) as usize;
            let to = ((top + row) * self.width + left + first) as usize;
            let count = (last - first) as usize;
            let under = &mut self.pixels[to..to + count];
            for (pixel, over) in under.iter_mut().zip(&picture.pixels[from..from + count]) {
                let keep = 256 - (over >> 24) - (over >> 31);
                let red_blue = (((*pixel & 0x00ff00ff) * keep) >> 8) & 0x00ff00ff;
                let alpha_green = (((*pixel >> 8) & 0x00ff00ff) * keep) & 0xff00ff00;
                *pixel = over + (red_blue | alpha_green);
            }
        }
    }

    pub fn fill(&mut self, bounds: Bounds, color: Rgb, alpha: f32, distance: impl Fn(shape::Point) -> f32) {
        let (left, top) = (bounds.0.floor() as i32 - 1, bounds.1.floor() as i32 - 1);
        let (right, bottom) = (bounds.2.ceil() as i32 + 2, bounds.3.ceil() as i32 + 2);
        self.touch(left, top, right, bottom);
        for y in top.max(0)..bottom.min(self.height) {
            for x in left.max(0)..right.min(self.width) {
                let cover = coverage(distance((x as f32, y as f32)));
                if cover > 0.0 {
                    self.dot(x, y, color, alpha * cover);
                }
            }
        }
    }

    pub fn inked(&mut self, bounds: Bounds, color: Rgb, ink: Rgb, line: f32, distance: impl Fn(shape::Point) -> f32) {
        let around = (bounds.0 - line, bounds.1 - line, bounds.2 + line, bounds.3 + line);
        self.fill(around, ink, 1.0, |point| distance(point) - line);
        self.fill(bounds, color, 1.0, distance);
    }

    pub fn disc(&mut self, x: f32, y: f32, radius: f32, color: Rgb, alpha: f32) {
        let bounds = (x - radius, y - radius, x + radius, y + radius);
        self.fill(bounds, color, alpha, |point| shape::circle(point, (x, y), radius));
    }

    pub fn streak(&mut self, (x, y): (f32, f32), length: f32, lean: f32, width: f32, color: Rgb, alpha: f32) {
        let rows = length.max(1.0) as i32;
        let (one, other) = (x, x - lean * rows as f32);
        let sides = ((one.min(other) - width) as i32 - 1, (one.max(other) + width) as i32 + 2);
        self.touch(sides.0, y as i32 - rows, sides.1, y as i32 + 1);
        for row in 0..rows {
            let along = row as f32 / rows as f32;
            let thick = width * (1.0 - 0.6 * along);
            let left = x - lean * row as f32 - thick / 2.0;
            let right = left + thick;
            for px in left.floor() as i32..=right.floor() as i32 {
                let cover = right.min(px as f32 + 1.0) - left.max(px as f32);
                self.dot(px, y as i32 - row, color, alpha * (1.0 - along * along) * cover);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_stamp_matches_drawing_dot_by_dot() {
        for (under, over, alpha) in [(200, 90, 128), (255, 255, 255), (0, 40, 30), (255, 255, 1), (255, 255, 200)] {
            let mut stamped = [premultiplied(Rgb(under, under, under), 255)];
            let mut dotted = stamped;
            let picture = Picture { pixels: vec![premultiplied(Rgb(over, over, over), alpha)], width: 1, height: 1 };
            Canvas::new(&mut stamped, 1, 1).stamp(&picture, 0, 0);
            Canvas::new(&mut dotted, 1, 1).dot(0, 0, Rgb(over, over, over), alpha as f32 / 255.0);
            for shift in [0, 8, 16, 24] {
                let gap = ((stamped[0] >> shift) & 255).abs_diff((dotted[0] >> shift) & 255);
                assert!(gap <= 3, "{:08x} {:08x}", stamped[0], dotted[0]);
            }
        }
    }

    #[test]
    fn drawing_off_the_edge_is_safe_and_colours_never_exceed_alpha() {
        let mut pixels = vec![0; 40 * 30];
        let mut canvas = Canvas::new(&mut pixels, 40, 30);
        for spot in [-20.0, 0.0, 15.0, 39.0, 80.0] {
            canvas.disc(spot, spot, 9.0, Rgb(255, 255, 255), 0.4);
            canvas.streak((spot, spot), 30.0, 0.3, 2.0, Rgb(90, 200, 255), 0.7);
        }
        assert!(pixels.iter().any(|pixel| *pixel != 0));
        for pixel in pixels {
            let alpha = pixel >> 24;
            assert!((0..3).all(|channel| (pixel >> (channel * 8)) & 255 <= alpha));
        }
    }
}
