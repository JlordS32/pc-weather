use crate::canvas::{premultiplied, Picture, Rgb};

pub struct Sprite {
    pub width: i32,
    pub height: i32,
    pub alpha: Vec<u8>,
    pub light: Vec<u8>,
}

impl Sprite {
    pub fn paint(&self, shade: Rgb, bright: Rgb, visible: f32) -> Picture {
        let tints: Vec<Rgb> = (0..256).map(|light| shade.mix(bright, light as f32 / 255.0)).collect();
        let strength = (visible * 256.0) as u32;
        let pixels = self
            .alpha
            .iter()
            .zip(&self.light)
            .map(|(alpha, light)| premultiplied(tints[*light as usize], (*alpha as u32 * strength) >> 8))
            .collect();
        Picture { pixels, width: self.width, height: self.height }
    }
}
