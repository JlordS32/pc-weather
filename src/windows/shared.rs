use pc_weather::forecast::Weather;
use std::sync::Mutex;

#[derive(Clone, PartialEq)]
pub struct State {
    pub headline: String,
    pub weather: Weather,
    pub chosen: Option<Weather>,
    pub paused: bool,
    pub quitting: bool,
}

pub struct Shared(Mutex<State>);

impl Default for Shared {
    fn default() -> Self {
        Self(Mutex::new(State {
            headline: "PC Weather".into(),
            weather: Weather::Sun,
            chosen: None,
            paused: false,
            quitting: false,
        }))
    }
}

impl Shared {
    pub fn read(&self) -> State {
        self.0.lock().unwrap().clone()
    }

    pub fn change(&self, edit: impl FnOnce(&mut State)) {
        edit(&mut self.0.lock().unwrap());
    }
}
