use super::overlay::LayeredWindow;
use super::pacer::Pacer;
use super::sensors::{self, Sensors};
use super::{frames, processes, store};
use pc_weather::culprit::Process;
use pc_weather::desk::{Desk, Screen};
use pc_weather::director::Audience;
use pc_weather::forecast::Readings;
use pc_weather::ledges::Frame;
use pc_weather::settings::Settings;
use std::time::Duration;

pub struct Desktop {
    sensors: Sensors,
    pacer: Pacer,
}

impl Desktop {
    pub fn new() -> Self {
        Self { sensors: Sensors::new(), pacer: Pacer::new() }
    }
}

impl Desk for Desktop {
    type Overlay = LayeredWindow;

    fn open_overlay(&mut self, screen: Screen) -> Option<LayeredWindow> {
        LayeredWindow::new(screen)
    }

    fn screens(&mut self) -> Vec<Screen> {
        sensors::screens()
    }

    fn front_to_back(&mut self) -> Vec<Frame> {
        frames::front_to_back()
    }

    fn cursor(&mut self) -> Option<(i32, i32)> {
        sensors::cursor()
    }

    fn audience(&mut self) -> Audience {
        match sensors::audience() {
            Audience::Busy if frames::front_to_back().iter().any(|frame| frame.is_fullscreen) => Audience::Watching,
            audience => audience,
        }
    }

    fn hour(&mut self) -> u32 {
        sensors::hour()
    }

    fn read(&mut self, seconds: f32) -> Readings {
        self.sensors.read(seconds)
    }

    fn processes(&mut self) -> Vec<Process> {
        processes::list()
    }

    fn save(&mut self, settings: &Settings) {
        store::save(settings);
    }

    fn wait(&mut self, rest: Duration) {
        self.pacer.wait(rest);
    }
}
