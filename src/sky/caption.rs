use super::space::{ease, smooth, Space};
use crate::canvas::{Canvas, Rgb};
use fontdue::{Font, FontSettings, Metrics};

const FONT: &[u8] = include_bytes!("../../assets/font/Nunito-Bold-subset.ttf");
const TEXT_SIZE: f32 = 19.0;
const TOP: f32 = 128.0;

struct Glyph {
    x: i32,
    y: i32,
    metrics: Metrics,
    cover: Vec<u8>,
}

pub struct Caption {
    font: Font,
    text: String,
    glyphs: Vec<Glyph>,
    width: f32,
    level: f32,
}

impl Caption {
    pub fn new() -> Self {
        let font = Font::from_bytes(FONT, FontSettings::default()).expect("the bundled font is readable");
        Self { font, text: String::new(), glyphs: Vec::new(), width: 0.0, level: 0.0 }
    }

    pub fn is_gone(&self) -> bool {
        self.level <= 0.0
    }

    pub fn step(&mut self, space: &Space, wanted: Option<&str>, dt: f32) {
        let is_same = wanted.is_some_and(|text| text == self.text);
        ease(&mut self.level, if is_same { 1.0 } else { 0.0 }, 3.0, dt);
        if let Some(text) = wanted.filter(|text| *text != self.text && self.level <= 0.0) {
            self.write(text, space.scale);
        }
    }

    fn write(&mut self, text: &str, scale: f32) {
        self.text = text.into();
        self.glyphs.clear();
        let size = TEXT_SIZE * scale;
        let mut x = 0.0;
        for letter in text.chars().map(|letter| if self.font.has_glyph(letter) { letter } else { '?' }) {
            let (metrics, cover) = self.font.rasterize(letter, size);
            let top = size * 0.95 - metrics.height as f32 - metrics.ymin as f32;
            self.glyphs.push(Glyph { x: x as i32 + metrics.xmin, y: top as i32, metrics, cover });
            x += metrics.advance_width;
        }
        self.width = x;
    }

    pub fn draw(&self, canvas: &mut Canvas, space: &Space) {
        if self.level <= 0.0 {
            return;
        }
        let shown = smooth(self.level);
        let scale = space.scale;
        let (side, height) = (18.0 * scale, 38.0 * scale);
        let left = (space.width - self.width) / 2.0 - side;
        let top = (TOP - 10.0 * (1.0 - shown)) * scale;
        canvas.pill((left, top), (self.width + side * 2.0, height), Rgb(24, 29, 44), 0.86 * shown);
        let (text_left, text_top) = ((left + side) as i32, (top + height * 0.21) as i32);
        for glyph in &self.glyphs {
            for (index, cover) in glyph.cover.iter().enumerate().filter(|(_, cover)| **cover > 0) {
                let (column, row) = (index % glyph.metrics.width, index / glyph.metrics.width);
                let (x, y) = (text_left + glyph.x + column as i32, text_top + glyph.y + row as i32);
                canvas.dot(x, y, Rgb(244, 247, 255), *cover as f32 / 255.0 * shown);
            }
        }
    }
}
