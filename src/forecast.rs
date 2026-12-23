#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Weather {
    Sun,
    Wind,
    Fog,
    Rain,
    Storm,
    Snow,
}

impl Weather {
    pub const ALL: [Weather; 6] =
        [Weather::Sun, Weather::Wind, Weather::Fog, Weather::Rain, Weather::Storm, Weather::Snow];

    pub fn from_name(name: &str) -> Option<Weather> {
        Weather::ALL.into_iter().find(|weather| weather.name().eq_ignore_ascii_case(name))
    }

    pub fn name(self) -> &'static str {
        match self {
            Weather::Sun => "Sun",
            Weather::Wind => "Wind",
            Weather::Fog => "Fog",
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
    pub disk: f32,
    pub traffic: f32,
    pub idle_seconds: f32,
}

const SMOOTHING_SECONDS: f32 = 5.0;
const STORM_STARTS: f32 = 0.85;
const STORM_ENDS: f32 = 0.65;
const RAIN_STARTS: f32 = 0.80;
const RAIN_ENDS: f32 = 0.76;
const FOG_STARTS: f32 = 0.90;
const FOG_ENDS: f32 = 0.60;
const WIND_STARTS: f32 = 3.0e6;
const WIND_ENDS: f32 = 1.5e6;
const STRONGEST_WIND: f32 = 20.0e6;
const SNOW_AFTER_IDLE_SECONDS: f32 = 300.0;
const SNOW_STARTS_BELOW_CPU: f32 = 0.25;
const SNOW_ENDS_ABOVE_CPU: f32 = 0.40;
const MEMORY_CLIMB_THAT_ENDS_REST: f32 = 0.05;

struct Spell {
    lasts: f32,
    rests: f32,
    shown: f32,
    rest_left: f32,
}

impl Spell {
    fn of(weather: Weather) -> Self {
        let (lasts, rests) = match weather {
            Weather::Sun => (20.0, 3600.0),
            Weather::Wind => (90.0, 900.0),
            Weather::Fog => (90.0, 1200.0),
            Weather::Rain => (180.0, 1200.0),
            Weather::Storm => (180.0, 600.0),
            Weather::Snow => (300.0, 0.0),
        };
        Self { lasts, rests, shown: 0.0, rest_left: 0.0 }
    }

    fn is_showing(&self) -> bool {
        self.rest_left <= 0.0 && self.shown < self.lasts
    }

    fn pass(&mut self, is_current: bool, seconds: f32) {
        if is_current && self.is_showing() {
            self.shown += seconds;
            if self.shown >= self.lasts {
                self.rest_left = self.rests;
            }
            return;
        }
        if !is_current && self.shown > 0.0 && self.rest_left <= 0.0 {
            self.rest_left = self.rests * (self.shown / self.lasts).min(1.0);
        }
        self.rest_left -= seconds;
        if self.rest_left <= 0.0 && (self.rests > 0.0 || !is_current) {
            self.shown = 0.0;
        }
    }
}

pub struct Forecaster {
    spells: [Spell; 6],
    memory_at_rest: f32,
    now: Readings,
    weather: Weather,
}

impl Default for Forecaster {
    fn default() -> Self {
        Self {
            spells: Weather::ALL.map(Spell::of),
            memory_at_rest: 1.0,
            now: Readings::default(),
            weather: Weather::Sun,
        }
    }
}

impl Forecaster {
    pub fn read(&mut self, fresh: Readings, seconds: f32) {
        let blend = 1.0 - (-seconds / SMOOTHING_SECONDS).exp();
        let smooth = |old: f32, new: f32| old + (new - old) * blend;
        self.now = Readings {
            cpu: smooth(self.now.cpu, fresh.cpu),
            disk: smooth(self.now.disk, fresh.disk),
            traffic: smooth(self.now.traffic, fresh.traffic),
            ..fresh
        };

        let was = self.weather;
        let past = |starts: f32, ends: f32, kind| if was == kind { ends } else { starts };
        let snow_limit = past(SNOW_STARTS_BELOW_CPU, SNOW_ENDS_ABOVE_CPU, Weather::Snow);

        self.weather = if self.now.cpu >= past(STORM_STARTS, STORM_ENDS, Weather::Storm) {
            Weather::Storm
        } else if self.now.idle_seconds >= SNOW_AFTER_IDLE_SECONDS && self.now.cpu < snow_limit {
            Weather::Snow
        } else if self.now.memory >= past(RAIN_STARTS, RAIN_ENDS, Weather::Rain) {
            Weather::Rain
        } else if self.now.disk >= past(FOG_STARTS, FOG_ENDS, Weather::Fog) {
            Weather::Fog
        } else if self.now.traffic >= past(WIND_STARTS, WIND_ENDS, Weather::Wind) {
            Weather::Wind
        } else {
            Weather::Sun
        };
    }

    pub fn pass_time(&mut self, seconds: f32) {
        for (weather, spell) in Weather::ALL.into_iter().zip(&mut self.spells) {
            spell.pass(weather == self.weather, seconds);
        }
        if self.weather != Weather::Rain {
            return;
        }
        if self.is_showing() {
            self.memory_at_rest = self.now.memory;
        } else if self.now.memory > self.memory_at_rest + MEMORY_CLIMB_THAT_ENDS_REST {
            self.start_over(Weather::Rain);
        }
    }

    pub fn start_over(&mut self, weather: Weather) {
        self.spells[weather as usize] = Spell::of(weather);
    }

    pub fn is_showing(&self) -> bool {
        self.spells[self.weather as usize].is_showing()
    }

    pub fn seconds_shown(&self, weather: Weather) -> f32 {
        self.spells[weather as usize].shown
    }

    pub fn weather(&self) -> Weather {
        self.weather
    }

    pub fn readings(&self) -> &Readings {
        &self.now
    }

    pub fn strength(&self) -> f32 {
        match self.weather {
            Weather::Rain => ((self.now.memory - RAIN_ENDS) / (0.95 - RAIN_ENDS)).clamp(0.2, 1.0),
            Weather::Wind => (self.now.traffic / STRONGEST_WIND).clamp(0.2, 1.0),
            _ => 1.0,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn after(forecaster: &mut Forecaster, cpu: f32, memory: f32, idle: f32, seconds: u32) -> Weather {
        for _ in 0..seconds {
            let now = Readings { cpu, memory, idle_seconds: idle, ..Default::default() };
            forecaster.read(now, 1.0);
            forecaster.pass_time(1.0);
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
        assert_eq!(after(&mut forecaster, 0.05, 0.9, 299.0, 1), Weather::Rain);
        assert_eq!(after(&mut forecaster, 0.05, 0.9, 301.0, 1), Weather::Snow);
        assert_eq!(after(&mut forecaster, 0.05, 0.5, 0.0, 1), Weather::Sun);
    }

    fn seconds_showing(forecaster: &mut Forecaster, seconds: u32, now: impl Fn(u32) -> (f32, f32)) -> u32 {
        (0..seconds)
            .filter(|second| {
                let (cpu, memory) = now(*second);
                after(forecaster, cpu, memory, 0.0, 1);
                forecaster.is_showing()
            })
            .count() as u32
    }

    #[test]
    fn long_rain_takes_breaks_and_comes_back_when_memory_climbs() {
        let mut forecaster = Forecaster::default();
        after(&mut forecaster, 0.2, 0.85, 0.0, 100);
        assert!(forecaster.is_showing());
        after(&mut forecaster, 0.2, 0.85, 0.0, 100);
        assert!(!forecaster.is_showing());
        after(&mut forecaster, 0.2, 0.92, 0.0, 1);
        assert!(forecaster.is_showing());
        after(&mut forecaster, 0.2, 0.92, 0.0, 300);
        assert!(!forecaster.is_showing());
        after(&mut forecaster, 0.2, 0.92, 0.0, 1200);
        assert!(forecaster.is_showing());
    }

    #[test]
    fn a_struggling_pc_still_gets_a_mostly_clear_screen() {
        let hours = 8 * 3600;
        let compiling = |second: u32| if second % 180 < 25 { (1.0, 0.9) } else { (0.2, 0.9) };
        let wobbling = |second: u32| if second % 240 < 120 { (0.2, 0.81) } else { (0.2, 0.75) };
        assert!(seconds_showing(&mut Forecaster::default(), hours, compiling) < hours * 35 / 100);
        assert!(seconds_showing(&mut Forecaster::default(), hours, wobbling) < hours * 20 / 100);
    }

    #[test]
    fn the_sun_shows_briefly() {
        let mut forecaster = Forecaster::default();
        assert!((15..=20).contains(&seconds_showing(&mut forecaster, 3000, |_| (0.2, 0.5))));
    }

    #[test]
    fn snow_falls_every_time_you_leave() {
        let mut forecaster = Forecaster::default();
        for _ in 0..3 {
            after(&mut forecaster, 0.05, 0.5, 400.0, 10);
            assert!(forecaster.is_showing());
            after(&mut forecaster, 0.05, 0.5, 400.0, 400);
            assert!(!forecaster.is_showing());
            after(&mut forecaster, 0.05, 0.5, 0.0, 10);
        }
    }

    #[test]
    fn a_dip_in_memory_does_not_cancel_the_rest() {
        let mut forecaster = Forecaster::default();
        after(&mut forecaster, 0.2, 0.90, 0.0, 200);
        assert!(!forecaster.is_showing());
        after(&mut forecaster, 0.2, 0.75, 0.0, 5);
        assert_eq!(after(&mut forecaster, 0.2, 0.81, 0.0, 5), Weather::Rain);
        assert!(!forecaster.is_showing());
    }

    #[test]
    fn busy_disks_bring_fog_and_big_downloads_bring_wind() {
        let mut forecaster = Forecaster::default();
        for _ in 0..40 {
            forecaster.read(Readings { disk: 1.0, traffic: 9.0e6, ..Default::default() }, 1.0);
        }
        assert_eq!(forecaster.weather(), Weather::Fog);
        for _ in 0..40 {
            forecaster.read(Readings { traffic: 9.0e6, ..Default::default() }, 1.0);
        }
        assert_eq!(forecaster.weather(), Weather::Wind);
    }
}
