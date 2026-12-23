mod caption;
mod clouds;
mod flakes;
mod fog;
mod gusts;
mod leaves;
mod lightning;
mod lights;
mod rain;
mod snow;
mod space;
mod sprite;

use crate::canvas::Canvas;
use crate::forecast::Weather;
use crate::icon::Face;
use crate::rng::Rng;
pub use caption::can_write;
use caption::Caption;
use clouds::{Clouds, Mood};
use fog::Fog;
use leaves::Leaves;
use lightning::Lightning;
use lights::Lights;
use rain::Rain;
use snow::{Broom, Snow};
use space::{ease, Space};

pub use space::Ledge;

const SECONDS_IN_A_DAY: f32 = 86_400.0;
const CLOUDS_THIN_OUT_AFTER: f32 = 14.0;

#[derive(Clone, Debug)]
pub struct Scene {
    pub weather: Weather,
    pub is_showing: bool,
    pub strength: f32,
    pub amount: f32,
    pub is_night: bool,
    pub has_rainbow: bool,
    pub caption: Option<String>,
}

impl Scene {
    pub fn of(weather: Weather) -> Self {
        Self {
            weather,
            is_showing: true,
            strength: 1.0,
            amount: 1.0,
            is_night: false,
            has_rainbow: false,
            caption: None,
        }
    }
}

#[derive(Default)]
struct Levels {
    sun: f32,
    rainbow: f32,
    cloud: f32,
    dark: f32,
    wind: f32,
    rain: f32,
    snow: f32,
    fog: f32,
    leaves: f32,
    thinning: f32,
    parting: f32,
}

pub struct Sky {
    space: Space,
    rng: Rng,
    time: f32,
    levels: Levels,
    is_night: bool,
    keeps_snow: bool,
    cloudy_for: f32,
    cursor: Option<(f32, f32)>,
    ledges: Vec<Ledge>,
    clouds: Clouds,
    lightning: Lightning,
    lights: Lights,
    rain: Rain,
    snow: Snow,
    leaves: Leaves,
    fog: Fog,
    caption: Caption,
}

impl Sky {
    pub fn new(width: i32, floor: i32, scale: f32, seed: u32) -> Self {
        let mut rng = Rng::new(seed);
        let space = Space { width: width as f32, floor: floor as f32, scale };
        Self {
            space,
            time: 0.0,
            levels: Levels::default(),
            is_night: false,
            keeps_snow: false,
            cloudy_for: 0.0,
            cursor: None,
            ledges: Vec::new(),
            clouds: Clouds::new(&space, &mut rng),
            lightning: Lightning::new(),
            lights: Lights::new(&space, &mut rng),
            rain: Rain::default(),
            snow: Snow::new(&space),
            leaves: Leaves::default(),
            fog: Fog::new(&mut rng),
            caption: Caption::new(),
            rng,
        }
    }

    fn has_empty_air(&self) -> bool {
        let levels = &self.levels;
        levels.sun <= 0.0
            && levels.rainbow <= 0.0
            && levels.cloud <= 0.0
            && levels.fog <= 0.0
            && self.rain.is_gone()
            && self.leaves.is_gone()
            && self.lightning.is_gone()
            && self.caption.is_gone()
            && !self.snow.is_falling()
    }

    pub fn is_clear(&self) -> bool {
        self.has_empty_air() && self.snow.is_bare()
    }

    pub fn is_still(&self) -> bool {
        self.has_empty_air() && self.keeps_snow
    }

    pub fn is_calm(&self) -> bool {
        self.levels.cloud <= 0.0 && self.rain.is_gone() && self.leaves.is_gone() && !self.snow.is_falling()
    }

    pub fn uses_ledges(&self) -> bool {
        self.levels.rain > 0.0 || self.levels.snow > 0.0 || !self.snow.is_bare()
    }

    pub fn windows_with_snow(&self) -> usize {
        self.snow.windows_with_snow()
    }

    pub fn snow_depth(&self) -> f32 {
        self.snow.average_on_floor()
    }

    pub fn set_ledges(&mut self, ledges: Vec<Ledge>) -> bool {
        if ledges == self.ledges {
            return false;
        }
        self.snow.set_ledges(&self.space, &mut self.rng, &ledges);
        self.ledges = ledges;
        true
    }

    pub fn set_floor(&mut self, floor: i32) {
        self.space.floor = floor as f32;
        self.snow.set_floor(floor);
    }

    pub fn let_snow_lie(&mut self, seconds: f32) {
        self.snow.lie(&self.space, &mut self.rng, seconds);
    }

    pub fn step(&mut self, dt: f32, scene: &Scene, cursor: Option<(f32, f32)>) {
        self.time = if self.is_clear() { 0.0 } else { (self.time + dt) % SECONDS_IN_A_DAY };
        self.is_night = scene.is_night;
        self.keeps_snow = scene.weather == Weather::Snow;
        self.step_levels(dt, scene, cursor);

        let Self { space, rng, levels, ledges, time, .. } = self;
        self.clouds.drift(space, levels.wind, dt);
        let has_clouds = levels.cloud > 0.6;
        let rain = if has_clouds { levels.rain * scene.amount } else { 0.0 };
        self.rain.step(space, rng, ledges, rain, levels.wind, dt);
        let snow = if has_clouds { levels.snow * scene.amount } else { 0.0 };
        self.snow.step(space, rng, snow, levels.wind * 0.4, *time, dt);
        if !self.keeps_snow {
            self.snow.melt(space, levels.rain, dt);
        }
        if let (Some(from), Some(to)) = (self.cursor, cursor) {
            self.snow.sweep(space, rng, &Broom { from, to }, dt);
        }
        self.leaves.step(space, rng, levels.leaves * scene.amount, *time, dt);
        self.lightning.step(space, rng, &self.clouds, levels.dark > 0.9, dt);
        self.caption.step(space, scene.caption.as_deref(), Face::at(scene.weather, scene.is_night), dt);
        self.cursor = cursor;
    }

    fn step_levels(&mut self, dt: f32, scene: &Scene, cursor: Option<(f32, f32)>) {
        let shows = |weather: Weather| if scene.is_showing && scene.weather == weather { 1.0 } else { 0.0 };
        let is_cloudy = shows(Weather::Rain) + shows(Weather::Storm) + shows(Weather::Snow);
        self.cloudy_for = if is_cloudy > 0.0 { self.cloudy_for + dt } else { 0.0 };
        let is_thin = self.cloudy_for > CLOUDS_THIN_OUT_AFTER;
        let near_clouds = cursor.is_some_and(|(_, y)| y < 130.0 * self.space.scale);
        let pouring = shows(Weather::Storm) + shows(Weather::Rain) * (0.3 + scene.strength * 0.4);

        let levels = &mut self.levels;
        ease(&mut levels.sun, shows(Weather::Sun), 0.7, dt);
        ease(&mut levels.rainbow, if scene.has_rainbow { shows(Weather::Sun) } else { 0.0 }, 0.35, dt);
        ease(&mut levels.cloud, is_cloudy, 0.6, dt);
        ease(&mut levels.dark, shows(Weather::Storm), 0.7, dt);
        ease(&mut levels.wind, shows(Weather::Storm).max(shows(Weather::Wind)), 0.5, dt);
        ease(&mut levels.rain, pouring, 0.4, dt);
        ease(&mut levels.snow, shows(Weather::Snow), 0.4, dt);
        ease(&mut levels.fog, shows(Weather::Fog), 0.35, dt);
        ease(&mut levels.leaves, shows(Weather::Wind) * (0.4 + 0.6 * scene.strength), 0.5, dt);
        ease(&mut levels.thinning, if is_thin { 1.0 } else { 0.0 }, 0.25, dt);
        ease(&mut levels.parting, if near_clouds { 1.0 } else { 0.0 }, 4.0, dt);
    }

    pub fn draw(&mut self, canvas: &mut Canvas) {
        let Self { space, levels, time, .. } = self;
        let unparted = 1.0 - 0.75 * levels.parting;
        self.lights.draw_rainbow(canvas, space, levels.rainbow);
        self.lights.draw_sun_or_moon(canvas, space, *time, levels.sun, self.is_night, unparted);
        self.lightning.draw(canvas);
        self.rain.draw(canvas, space, levels.wind);
        self.leaves.draw(canvas, space, *time);
        self.snow.draw(canvas, space);
        self.fog.draw(canvas, space, *time, levels.fog);
        let mood = Mood {
            level: levels.cloud,
            wet: levels.rain.min(1.0),
            dark: levels.dark,
            flash: self.lightning.glow() * 0.6,
            visible: (0.92 - 0.37 * levels.thinning) * unparted,
        };
        self.clouds.draw(canvas, space, mood);
        self.caption.draw(canvas, space);
    }
}

#[cfg(test)]
mod tests;
