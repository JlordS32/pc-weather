#[derive(Clone, Copy)]
pub struct Rgb(pub u8, pub u8, pub u8);

impl Rgb {
    pub fn mix(self, other: Rgb, amount: f32) -> Rgb {
        let part = |a: u8, b: u8| (a as f32 + (b as f32 - a as f32) * amount) as u8;
        Rgb(part(self.0, other.0), part(self.1, other.1), part(self.2, other.2))
    }
}

pub struct Picture {
    pub pixels: Vec<u32>,
    pub width: i32,
    pub height: i32,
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

    pub fn disc(&mut self, x: f32, y: f32, radius: f32, color: Rgb, alpha: f32) {
        let reach = radius + 1.0;
        self.touch((x - reach) as i32 - 1, (y - reach) as i32 - 1, (x + reach) as i32 + 2, (y + reach) as i32 + 2);
        for py in (y - reach) as i32..=(y + reach) as i32 {
            for px in (x - reach) as i32..=(x + reach) as i32 {
                let distance = (px as f32 - x).hypot(py as f32 - y);
                self.dot(px, py, color, alpha * (radius - distance + 0.5).clamp(0.0, 1.0));
            }
        }
    }

    pub fn pill(&mut self, (left, top): (f32, f32), (width, height): (f32, f32), color: Rgb, alpha: f32) {
        let radius = height / 2.0;
        let (right, bottom) = (left + width, top + height);
        self.touch(left as i32 - 1, top as i32 - 1, right as i32 + 2, bottom as i32 + 2);
        for y in top as i32..=bottom as i32 {
            for x in left as i32..=right as i32 {
                let nearest = (x as f32).clamp(left + radius, (right - radius).max(left + radius));
                let distance = (x as f32 - nearest).hypot(y as f32 - top - radius);
                self.dot(x, y, color, alpha * (radius - distance + 0.5).clamp(0.0, 1.0));
            }
        }
    }

    pub fn streak(&mut self, (x, y): (f32, f32), length: f32, lean: f32, width: f32, color: Rgb, alpha: f32) {
        let rows = length.max(1.0) as i32;
        let (one, other) = (x, x - lean * rows as f32);
        let sides = ((one.min(other) - width) as i32 - 1, (one.max(other) + width) as i32 + 2);
        self.touch(sides.0, y as i32 - rows, sides.1, y as i32 + 1);
        for row in 0..rows {
            let along = row as f32 / rows as f32;
            let left = x - lean * row as f32 - width / 2.0;
            let right = left + width;
            for px in left.floor() as i32..=right.floor() as i32 {
                let cover = right.min(px as f32 + 1.0) - left.max(px as f32);
                self.dot(px, y as i32 - row, color, alpha * (1.0 - along) * cover);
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
