#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Weather {
    Sun,
    Rain,
    Storm,
    Snow,
}

impl Weather {
    pub const ALL: [Weather; 4] = [Weather::Sun, Weather::Rain, Weather::Storm, Weather::Snow];

    pub fn name(self) -> &'static str {
        match self {
            Weather::Sun => "Sunny",
            Weather::Rain => "Rain",
            Weather::Storm => "Storm",
            Weather::Snow => "Snow",
        }
    }
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Readings {
    pub cpu: f32,
    pub memory: f32,
    pub idle_seconds: f32,
}

const CPU_SMOOTHING_SECONDS: f32 = 5.0;
const STORM_STARTS: f32 = 0.85;
const STORM_ENDS: f32 = 0.65;
const RAIN_STARTS: f32 = 0.80;
const RAIN_ENDS: f32 = 0.76;
const SNOW_AFTER_IDLE_SECONDS: f32 = 120.0;
const SNOW_STARTS_BELOW_CPU: f32 = 0.25;
const SNOW_ENDS_ABOVE_CPU: f32 = 0.40;

pub struct Forecaster {
    cpu: f32,
    memory: f32,
    weather: Weather,
    pub chosen: Option<Weather>,
}

impl Default for Forecaster {
    fn default() -> Self {
        Self { cpu: 0.0, memory: 0.0, weather: Weather::Sun, chosen: None }
    }
}

impl Forecaster {
    pub fn read(&mut self, now: Readings, seconds: f32) {
        let blend = 1.0 - (-seconds / CPU_SMOOTHING_SECONDS).exp();
        self.cpu += (now.cpu - self.cpu) * blend;
        self.memory = now.memory;

        let was = self.weather;
        let past = |starts: f32, ends: f32, kind| if was == kind { ends } else { starts };
        let snow_limit = past(SNOW_STARTS_BELOW_CPU, SNOW_ENDS_ABOVE_CPU, Weather::Snow);

        self.weather = if self.cpu >= past(STORM_STARTS, STORM_ENDS, Weather::Storm) {
            Weather::Storm
        } else if now.idle_seconds >= SNOW_AFTER_IDLE_SECONDS && self.cpu < snow_limit {
            Weather::Snow
        } else if self.memory >= past(RAIN_STARTS, RAIN_ENDS, Weather::Rain) {
            Weather::Rain
        } else {
            Weather::Sun
        };
    }

    pub fn weather(&self) -> Weather {
        self.chosen.unwrap_or(self.weather)
    }

    pub fn strength(&self) -> f32 {
        if self.chosen.is_some() || self.weather != Weather::Rain {
            return 1.0;
        }
        ((self.memory - RAIN_ENDS) / (0.95 - RAIN_ENDS)).clamp(0.2, 1.0)
    }

    pub fn headline(&self) -> String {
        format!("{}: CPU {:.0}%, memory {:.0}%", self.weather().name(), self.cpu * 100.0, self.memory * 100.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn after(forecaster: &mut Forecaster, cpu: f32, memory: f32, idle: f32, seconds: u32) -> Weather {
        for _ in 0..seconds {
            let now = Readings { cpu, memory, idle_seconds: idle };
            forecaster.read(now, 1.0);
        }
        forecaster.weather()
    }

    #[test]
    fn a_calm_pc_is_sunny() {
        assert_eq!(after(&mut Forecaster::default(), 0.2, 0.5, 0.0, 60), Weather::Sun);
    }

    #[test]
    fn a_short_spike_is_not_a_storm_but_a_busy_spell_is() {
        let mut forecaster = Forecaster::default();
        assert_eq!(after(&mut forecaster, 1.0, 0.5, 0.0, 3), Weather::Sun);
        assert_eq!(after(&mut forecaster, 1.0, 0.5, 0.0, 12), Weather::Storm);
        assert_eq!(after(&mut forecaster, 0.75, 0.5, 0.0, 60), Weather::Storm);
        assert_eq!(after(&mut forecaster, 0.1, 0.5, 0.0, 10), Weather::Sun);
    }

    #[test]
    fn full_memory_rains_harder_and_does_not_flicker() {
        let mut forecaster = Forecaster::default();
        assert_eq!(after(&mut forecaster, 0.2, 0.81, 0.0, 1), Weather::Rain);
        let drizzle = forecaster.strength();
        assert_eq!(after(&mut forecaster, 0.2, 0.94, 0.0, 1), Weather::Rain);
        assert!(forecaster.strength() > drizzle);
        assert_eq!(after(&mut forecaster, 0.2, 0.78, 0.0, 1), Weather::Rain);
        assert_eq!(after(&mut forecaster, 0.2, 0.70, 0.0, 1), Weather::Sun);
    }

    #[test]
    fn it_snows_once_nobody_is_there_and_stops_when_they_return() {
        let mut forecaster = Forecaster::default();
        assert_eq!(after(&mut forecaster, 0.05, 0.9, 119.0, 1), Weather::Rain);
        assert_eq!(after(&mut forecaster, 0.05, 0.9, 121.0, 1), Weather::Snow);
        assert_eq!(after(&mut forecaster, 0.05, 0.5, 0.0, 1), Weather::Sun);
    }

    #[test]
    fn a_chosen_weather_wins() {
        let mut forecaster = Forecaster { chosen: Some(Weather::Snow), ..Default::default() };
        assert_eq!(after(&mut forecaster, 1.0, 0.95, 0.0, 30), Weather::Snow);
        forecaster.chosen = None;
        assert_eq!(forecaster.weather(), Weather::Storm);
    }
}
