use super::space::{smooth, Space};
use super::sprite::{Puff, Row, Sprite, Tones};
use crate::canvas::{Canvas, Picture, Rgb};
use crate::rng::Rng;

const SPACING: f32 = 190.0;
const SPEED: f32 = 8.0;
const TUCKED_AWAY: f32 = 200.0;
const BAND: f32 = 180.0;
const CLOUD_WIDTH: f32 = 330.0;
const PUFFS: usize = 7;

const FAIR: Tones =
    Tones { ink: Rgb(88, 108, 170), deep: Rgb(166, 186, 232), shade: Rgb(208, 221, 248), face: Rgb(250, 252, 255) };
const WET: Tones =
    Tones { ink: Rgb(56, 70, 122), deep: Rgb(112, 134, 190), shade: Rgb(150, 172, 218), face: Rgb(200, 214, 242) };
const STORM: Tones =
    Tones { ink: Rgb(20, 22, 50), deep: Rgb(40, 45, 84), shade: Rgb(60, 68, 112), face: Rgb(90, 100, 150) };
const LIT: Tones =
    Tones { ink: Rgb(86, 70, 170), deep: Rgb(128, 112, 216), shade: Rgb(170, 156, 248), face: Rgb(218, 208, 255) };

struct Cloud {
    x: f32,
    y: f32,
}

pub struct Mood {
    pub level: f32,
    pub wet: f32,
    pub dark: f32,
    pub flash: f32,
    pub visible: f32,
}

pub struct Clouds {
    clouds: Vec<Cloud>,
    band: Sprite,
    drifted: f32,
    painted: Option<([u8; 4], Picture)>,
}

impl Clouds {
    pub fn new(space: &Space, rng: &mut Rng) -> Self {
        let scale = space.scale;
        let count = (space.width / (SPACING * scale)).ceil() as usize + 3;
        let lap = count as f32 * SPACING * scale;
        let mut band = Sprite::blank(lap as i32, (BAND * scale) as i32);
        let clouds: Vec<Cloud> = (0..count)
            .map(|index| Cloud {
                x: (index as f32 * SPACING + rng.range(-30.0, 30.0)) * scale,
                y: rng.range(-84.0, -56.0) * scale,
            })
            .collect();
        for (first, row, sink) in [(1, Row::Back, 20.0), (0, Row::Front, 0.0)] {
            for cloud in clouds.iter().skip(first).step_by(2) {
                band.add_cloud(&puffs(rng, scale, (cloud.x, cloud.y + sink * scale)), scale, row);
            }
            for cloud in clouds.iter().skip(1 - first).step_by(2) {
                let filler = (cloud.x + 40.0 * scale, cloud.y - (26.0 - sink) * scale);
                band.add_cloud(&puffs(rng, scale, filler), scale, row);
            }
        }
        Self { clouds, band, drifted: 0.0, painted: None }
    }

    pub fn drift(&mut self, space: &Space, wind: f32, dt: f32) {
        self.drifted = (self.drifted + SPEED * space.scale * (1.0 + wind * 5.0) * dt) % self.band.width as f32;
    }

    fn left_of(&self, space: &Space, x: f32) -> f32 {
        (x + self.drifted).rem_euclid(self.band.width as f32) - CLOUD_WIDTH * space.scale
    }

    pub fn under_one(&self, space: &Space, rng: &mut Rng) -> (f32, f32) {
        let on_screen = |left: &f32| *left > -100.0 * space.scale && *left < space.width - 230.0 * space.scale;
        let spots: Vec<(f32, f32)> = self
            .clouds
            .iter()
            .map(|cloud| (self.left_of(space, cloud.x), cloud.y))
            .filter(|(left, _)| on_screen(left))
            .collect();
        let (x, y) = spots.get((rng.unit() * spots.len() as f32) as usize).copied().unwrap_or((0.0, 0.0));
        (x + 165.0 * space.scale, y + 110.0 * space.scale)
    }

    pub fn draw(&mut self, canvas: &mut Canvas, space: &Space, mood: Mood) {
        if mood.level <= 0.0 {
            return;
        }
        let look = [mood.wet, mood.dark, mood.flash, mood.visible].map(|part| (part * 48.0) as u8);
        if self.painted.as_ref().is_none_or(|(painted, _)| *painted != look) {
            let tones = FAIR.mix(WET, mood.wet).mix(STORM, mood.dark).mix(LIT, mood.flash);
            self.painted = Some((look, self.band.paint(tones, mood.visible)));
        }
        let hidden = (1.0 - smooth(mood.level)) * TUCKED_AWAY * space.scale;
        let Some((_, picture)) = &self.painted else { return };
        let mut left = self.left_of(space, 0.0) as i32;
        left -= if left > 0 { picture.width } else { 0 };
        while left < space.width as i32 {
            canvas.stamp(picture, left, -hidden as i32);
            left += picture.width;
        }
    }
}

fn puffs(rng: &mut Rng, scale: f32, (left, top): (f32, f32)) -> Vec<Puff> {
    (0..PUFFS)
        .map(|index| {
            let along = index as f32 / (PUFFS - 1) as f32;
            let middle = 1.0 - (along * 2.0 - 1.0).powi(2);
            let radius = (28.0 + 28.0 * middle + rng.range(-7.0, 9.0)) * scale;
            let x = left + (46.0 + 238.0 * along) * scale;
            let y = top + (84.0 + 22.0 * middle + rng.range(-9.0, 9.0)) * scale;
            Puff { x, y, radius }
        })
        .collect()
}
