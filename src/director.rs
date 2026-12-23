use crate::culprit::{Culprits, Process};
use crate::forecast::{Forecaster, Readings, Weather};
use crate::settings::Settings;
use crate::sky::{can_write, Scene};

const CAPTION_SECONDS: f32 = 6.0;
const RAINBOW_SECONDS: f32 = 18.0;
const STORM_THAT_EARNS_A_RAINBOW: f32 = 30.0;

struct Stop {
    weather: Weather,
    seconds: f32,
    has_rainbow: bool,
    caption: &'static str,
}

const fn stop(weather: Weather, seconds: f32, caption: &'static str) -> Stop {
    Stop { weather, seconds, has_rainbow: false, caption }
}

const TOUR: [Stop; 8] = [
    stop(Weather::Sun, 7.0, "This is PC Weather. Sun means your PC is happy."),
    stop(Weather::Wind, 8.0, "Wind means a big download or upload."),
    stop(Weather::Fog, 8.0, "Fog means the disk is busy."),
    stop(Weather::Rain, 9.0, "Rain means memory is filling up."),
    stop(Weather::Storm, 11.0, "A storm means the processor is maxed out."),
    Stop { has_rainbow: true, ..stop(Weather::Sun, 8.0, "It passes when your PC calms down.") },
    stop(Weather::Snow, 14.0, "It snows when you step away. Sweep it up with your mouse."),
    stop(Weather::Sun, 7.0, "That's all. Click the weather icon by the clock to change things."),
];

const TOUR_SNOW_SPEED: f32 = 15.0;
const SHARE_TO_BLAME: f32 = 0.35;
const STORM_IS_NEAR: f32 = 0.4;
const SECONDS_BETWEEN_LOOKS: u32 = 15;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Audience {
    Watching,
    Busy,
    Away,
}

#[derive(Default)]
pub struct Director {
    forecaster: Forecaster,
    culprits: Culprits,
    pub settings: Settings,
    pub chosen: Option<Weather>,
    pub hour: u32,
    tour: Option<f32>,
    caption: Option<(String, f32)>,
    captioned: Option<Weather>,
    rainbow_left: f32,
    was: Option<Weather>,
    unseen_snow: f32,
    seconds: u32,
}

impl Director {
    pub fn new(settings: Settings, hour: u32) -> Self {
        Self { settings, hour, ..Default::default() }
    }

    pub fn read(&mut self, readings: Readings, audience: Audience, seconds: f32) {
        self.seconds = self.seconds.wrapping_add(1);
        self.forecaster.read(readings, seconds);
        let weather = self.forecaster.weather();
        if audience == Audience::Away && weather == Weather::Snow {
            self.unseen_snow += seconds;
        }
        if audience != Audience::Watching || self.is_overridden() {
            return;
        }
        let stormed = self.forecaster.seconds_shown(Weather::Storm) >= STORM_THAT_EARNS_A_RAINBOW;
        if self.was == Some(Weather::Storm) && weather != Weather::Storm && stormed {
            self.rainbow_left = RAINBOW_SECONDS;
        }
        if self.rainbow_left > 0.0 && weather == Weather::Sun {
            self.forecaster.start_over(Weather::Sun);
            self.rainbow_left -= seconds;
        } else if weather != Weather::Sun && self.was == Some(weather) {
            self.rainbow_left = 0.0;
        }
        self.was = Some(weather);
        self.forecaster.pass_time(seconds);
    }

    pub fn blame(&mut self, processes: &[Process]) {
        self.culprits.read(processes, std::time::Instant::now());
    }

    pub fn wants_culprits(&self) -> bool {
        let is_named = matches!(self.forecaster.weather(), Weather::Storm | Weather::Rain);
        let is_storm_near = self.forecaster.readings().cpu > STORM_IS_NEAR;
        is_storm_near
            || is_named && (self.forecaster.is_showing() || self.seconds.is_multiple_of(SECONDS_BETWEEN_LOOKS))
    }

    fn is_overridden(&self) -> bool {
        self.chosen.is_some() || self.tour.is_some()
    }

    pub fn start_tour(&mut self) {
        self.tour = Some(0.0);
        self.chosen = None;
    }

    pub fn is_touring(&self) -> bool {
        self.tour.is_some()
    }

    pub fn stop_tour(&mut self) {
        self.tour = None;
    }

    pub fn take_unseen_snow(&mut self) -> f32 {
        std::mem::take(&mut self.unseen_snow)
    }

    pub fn scene(&mut self, dt: f32) -> Scene {
        let is_night = self.is_night();
        let amount = self.settings.amount.factor();
        if let Some(at) = &mut self.tour {
            *at += dt;
            match tour_stop(*at) {
                Some(stop) => {
                    if stop.weather == Weather::Snow {
                        self.unseen_snow += dt * TOUR_SNOW_SPEED;
                    }
                    let caption = Some(stop.caption.into());
                    return Scene { amount, caption, has_rainbow: stop.has_rainbow, ..Scene::of(stop.weather) };
                }
                None => self.tour = None,
            }
        }
        if let Some(weather) = self.chosen {
            self.captioned = None;
            return Scene { amount, is_night, ..Scene::of(weather) };
        }
        let weather = self.forecaster.weather();
        let is_showing = self.forecaster.is_showing() || self.settings.never_rests;
        Scene {
            weather,
            is_showing,
            strength: self.forecaster.strength(),
            amount,
            is_night,
            has_rainbow: self.rainbow_left > 0.0,
            caption: self.caption(weather, is_showing, dt),
        }
    }

    fn caption(&mut self, weather: Weather, is_showing: bool, dt: f32) -> Option<String> {
        if !is_showing {
            self.captioned = None;
            self.caption = None;
        } else if self.captioned != Some(weather) {
            self.captioned = Some(weather);
            let is_writable = |name: &&String| can_write(name);
            self.caption = self.reason(weather, is_writable).map(|reason| (reason, CAPTION_SECONDS));
        }
        let (text, left) = self.caption.as_mut()?;
        *left -= dt;
        (*left > 0.0 && self.settings.says_why).then(|| text.clone())
    }

    fn reason(&self, weather: Weather, is_nameable: impl Fn(&&String) -> bool) -> Option<String> {
        let now = self.forecaster.readings();
        match weather {
            Weather::Storm => Some(match &self.culprits.busiest {
                Some((name, share)) if *share > SHARE_TO_BLAME && is_nameable(&name) => {
                    format!("{name} is using {} of the processor", percent(*share))
                }
                _ => format!("The processor is {} busy", percent(now.cpu)),
            }),
            Weather::Rain => Some(match self.culprits.biggest.as_ref().filter(is_nameable) {
                Some(name) => format!("Memory is {} full, and {name} has the most", percent(now.memory)),
                None => format!("Memory is {} full", percent(now.memory)),
            }),
            Weather::Fog => Some("The disk is flat out".into()),
            Weather::Wind => Some(format!("{:.0} MB a second is flying by", now.traffic / 1.0e6)),
            Weather::Sun | Weather::Snow => None,
        }
    }

    pub fn is_night(&self) -> bool {
        !(6..19).contains(&self.hour)
    }

    pub fn icon(&self) -> Weather {
        let touring = self.tour.and_then(tour_stop).map(|stop| stop.weather);
        touring.or(self.chosen).unwrap_or(self.forecaster.weather())
    }

    pub fn headline(&self) -> String {
        if self.tour.is_some() {
            return "Showing you around".into();
        }
        if let Some(weather) = self.chosen {
            return format!("{}, because you picked it", weather.name());
        }
        let weather = self.forecaster.weather();
        let now = self.forecaster.readings();
        let calm = || format!("Processor {}, memory {}", percent(now.cpu), percent(now.memory));
        let reason = match weather {
            Weather::Snow => "you're away".into(),
            _ => self.reason(weather, |_| true).unwrap_or_else(calm),
        };
        format!("{}: {reason}", weather.name())
    }
}

fn percent(part: f32) -> String {
    format!("{:.0}%", part * 100.0)
}

fn tour_stop(at: f32) -> Option<&'static Stop> {
    let mut starts = 0.0;
    TOUR.iter().find(|stop| {
        starts += stop.seconds;
        at < starts
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn live(director: &mut Director, readings: Readings, audience: Audience, seconds: u32) -> Vec<Scene> {
        (0..seconds)
            .map(|_| {
                director.read(readings, audience, 1.0);
                director.scene(1.0)
            })
            .collect()
    }

    fn day() -> Director {
        Director { hour: 12, ..Default::default() }
    }

    fn busy() -> Readings {
        Readings { cpu: 1.0, memory: 0.4, ..Default::default() }
    }

    fn calm() -> Readings {
        Readings { cpu: 0.1, memory: 0.4, ..Default::default() }
    }

    #[test]
    fn a_storm_names_the_app_behind_it_for_a_few_seconds() {
        let mut director = day();
        let hog = |cpu_seconds| [Process { pid: 1, name: "blender".into(), cpu_seconds, memory: 9 }];
        let start = std::time::Instant::now();
        let cores = std::thread::available_parallelism().unwrap().get() as f64;
        director.culprits.read(&hog(0.0), start);
        director.culprits.read(&hog(0.75 * cores), start + std::time::Duration::from_secs(1));
        let scenes = live(&mut director, busy(), Audience::Watching, 40);
        let captions: Vec<_> = scenes.iter().filter_map(|scene| scene.caption.clone()).collect();
        assert!((4..=7).contains(&captions.len()));
        assert_eq!(captions[0], "blender is using 75% of the processor");
        assert_eq!(director.headline(), "Storm: blender is using 75% of the processor");
    }

    #[test]
    fn a_bystander_is_not_blamed_for_a_storm() {
        let mut director = day();
        director.culprits.busiest = Some(("editor".into(), 0.12));
        live(&mut director, busy(), Audience::Watching, 40);
        assert_eq!(director.headline(), "Storm: The processor is 100% busy");
    }

    #[test]
    fn a_rainbow_follows_a_real_storm_only() {
        let mut director = day();
        live(&mut director, busy(), Audience::Watching, 60);
        let after = live(&mut director, calm(), Audience::Watching, 60);
        let rainbows = after.iter().filter(|scene| scene.has_rainbow && scene.is_showing).count();
        assert!((10..=20).contains(&rainbows), "{rainbows}");

        let mut director = day();
        live(&mut director, busy(), Audience::Watching, 14);
        assert!(live(&mut director, calm(), Audience::Watching, 60).iter().all(|scene| !scene.has_rainbow));
    }

    #[test]
    fn time_behind_a_game_or_a_choice_does_not_use_up_the_weather() {
        let mut director = day();
        live(&mut director, busy(), Audience::Busy, 600);
        assert!(live(&mut director, busy(), Audience::Watching, 1)[0].is_showing);
        director.chosen = Some(Weather::Fog);
        assert_eq!(live(&mut director, busy(), Audience::Watching, 600)[599].weather, Weather::Fog);
        director.chosen = None;
        assert!(live(&mut director, busy(), Audience::Watching, 1)[0].is_showing);
    }

    #[test]
    fn snow_is_owed_for_time_spent_locked() {
        let mut director = day();
        let gone = Readings { idle_seconds: 900.0, ..calm() };
        live(&mut director, gone, Audience::Away, 200);
        assert!(director.take_unseen_snow() > 150.0);
        assert_eq!(director.take_unseen_snow(), 0.0);
    }

    #[test]
    fn the_tour_shows_everything_once_then_ends() {
        let mut director = day();
        director.start_tour();
        let scenes = live(&mut director, calm(), Audience::Watching, 100);
        for weather in Weather::ALL {
            assert!(scenes.iter().any(|scene| scene.weather == weather && scene.caption.is_some()));
        }
        assert!(!director.is_touring());
    }

    #[test]
    fn nights_have_a_moon() {
        let mut director = Director { hour: 23, ..Default::default() };
        assert!(director.scene(0.1).is_night);
        director.hour = 9;
        assert!(!director.scene(0.1).is_night);
    }

    #[test]
    fn captions_can_be_switched_off() {
        let mut director = day();
        director.settings.says_why = false;
        assert!(live(&mut director, busy(), Audience::Watching, 30).iter().all(|scene| scene.caption.is_none()));
    }
}
