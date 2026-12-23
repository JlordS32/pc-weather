use super::space::{ease, smooth, Space};
use crate::canvas::{palette, shape, Canvas, Picture};
use crate::forecast::Weather;
use crate::icon;
use fontdue::{Font, FontSettings};

const FONT: &[u8] = include_bytes!("../../assets/font/Nunito-Bold-subset.ttf");
const TEXT_SIZE: f32 = 18.0;
const TOP: f32 = 130.0;
const HEIGHT: f32 = 44.0;
const BADGE: f32 = 30.0;
const PADDING: f32 = 9.0;
const MARGIN: f32 = 8.0;

pub struct Caption {
    font: Font,
    text: String,
    card: Option<Picture>,
    painted: Option<(u32, Picture)>,
    level: f32,
}

impl Caption {
    pub fn new() -> Self {
        let font = Font::from_bytes(FONT, FontSettings::default()).expect("the bundled font is readable");
        Self { font, text: String::new(), card: None, painted: None, level: 0.0 }
    }

    pub fn is_gone(&self) -> bool {
        self.level <= 0.0
    }

    pub fn step(&mut self, space: &Space, wanted: Option<&str>, weather: Weather, dt: f32) {
        let is_same = wanted.is_some_and(|text| text == self.text);
        ease(&mut self.level, if is_same { 1.0 } else { 0.0 }, 3.0, dt);
        if let Some(text) = wanted.filter(|text| *text != self.text && self.level <= 0.0) {
            self.text = text.into();
            self.card = Some(self.write(text, weather, space.scale));
            self.painted = None;
        }
    }

    fn write(&self, text: &str, weather: Weather, scale: f32) -> Picture {
        let size = TEXT_SIZE * scale;
        let letters: Vec<_> = text
            .chars()
            .map(|letter| if self.font.has_glyph(letter) { letter } else { '?' })
            .map(|letter| self.font.rasterize(letter, size))
            .collect();
        let length: f32 = letters.iter().map(|(metrics, _)| metrics.advance_width).sum();
        let (badge, padding) = (BADGE * scale, PADDING * scale);
        let text_left = padding + badge + padding;
        let (wide, tall) = (text_left + length + padding * 2.0, HEIGHT * scale);
        let margin = MARGIN * scale;
        let (width, height) = ((wide + margin * 2.0) as i32, (tall + margin * 2.0) as i32);
        Picture::draw(width, height, |canvas| {
            paint_card(canvas, (margin, margin), (wide, tall), scale);
            let icon = icon::picture(weather, badge as i32);
            canvas.stamp(&icon, (margin + padding) as i32, (margin + (tall - badge) / 2.0) as i32);
            let mut x = margin + text_left;
            for (metrics, cover) in &letters {
                let top = margin + tall / 2.0 + size * 0.34 - metrics.height as f32 - metrics.ymin as f32;
                for (index, cover) in cover.iter().enumerate().filter(|(_, cover)| **cover > 0) {
                    let (column, row) = (index % metrics.width, index / metrics.width);
                    let left = x as i32 + metrics.xmin + column as i32;
                    canvas.dot(left, top as i32 + row as i32, palette::INK, *cover as f32 / 255.0);
                }
                x += metrics.advance_width;
            }
        })
    }

    pub fn draw(&mut self, canvas: &mut Canvas, space: &Space) {
        let Some(card) = &self.card else { return };
        let shown = smooth(self.level);
        let look = (shown * 32.0) as u32;
        if look == 0 {
            return;
        }
        if self.painted.as_ref().is_none_or(|(painted, _)| *painted != look) {
            let copy = Picture { pixels: card.pixels.clone(), width: card.width, height: card.height };
            self.painted = Some((look, copy.faded(look as f32 / 32.0)));
        }
        let Some((_, picture)) = &self.painted else { return };
        let left = (space.width - picture.width as f32) / 2.0;
        let top = (TOP - MARGIN - 10.0 * (1.0 - shown)) * space.scale;
        canvas.stamp(picture, left as i32, top as i32);
    }
}

fn paint_card(canvas: &mut Canvas, (left, top): (f32, f32), (wide, tall): (f32, f32), scale: f32) {
    let middle = (left + wide / 2.0, top + tall / 2.0);
    let half = (wide / 2.0, tall / 2.0);
    let card = |point: shape::Point| shape::rounded_box(point, middle, half, 14.0 * scale);
    let bounds = (left, top, left + wide, top + tall);
    let below = (bounds.0, bounds.1, bounds.2, bounds.3 + 6.0 * scale);
    canvas.fill(below, palette::INK, 0.3, |(x, y)| card((x, y - 4.0 * scale)) - 2.0 * scale);
    canvas.inked(bounds, palette::MIST, palette::INK, 2.2 * scale, card);
}
