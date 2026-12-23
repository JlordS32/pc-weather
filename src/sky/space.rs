use crate::rng::Rng;
use std::f32::consts::TAU;

#[derive(Clone, Copy)]
pub struct Space {
    pub width: f32,
    pub floor: f32,
    pub scale: f32,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Ledge {
    pub id: u64,
    pub left: i32,
    pub right: i32,
    pub top: i32,
    pub open: Vec<(i32, i32)>,
}

impl Ledge {
    pub fn is_open_at(&self, x: f32) -> bool {
        self.open.iter().any(|(left, right)| x >= *left as f32 && x < *right as f32)
    }
}

const SHARE_FOR_WINDOWS: f32 = 0.6;

#[derive(Clone, Copy)]
pub struct Aim(f32);

impl Aim {
    pub fn new(rng: &mut Rng) -> Self {
        Self(rng.unit())
    }

    pub fn pick<T>(self, choices: impl Iterator<Item = T> + Clone) -> Option<T> {
        let place = self.0 / SHARE_FOR_WINDOWS;
        if place >= 1.0 {
            return None;
        }
        let count = choices.clone().count();
        choices.into_iter().nth((place * count as f32) as usize)
    }
}

pub fn ease(value: &mut f32, target: f32, per_second: f32, dt: f32) {
    *value += (target - *value).clamp(-per_second * dt, per_second * dt);
}

pub fn smooth(value: f32) -> f32 {
    value * value * (3.0 - 2.0 * value)
}

pub fn wave(time: f32, cycles_per_second: f32, offset: f32) -> f32 {
    ((time * cycles_per_second + offset) * TAU).sin()
}
