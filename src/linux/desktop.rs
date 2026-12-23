use super::display::Display;
use super::overlay::GlassWindow;
use super::sensors::{self, Sensors};
use super::{frames, processes, store};
use pc_weather::culprit::Process;
use pc_weather::desk::{Desk, Screen};
use pc_weather::director::Audience;
use pc_weather::forecast::Readings;
use pc_weather::ledges::Frame;
use pc_weather::settings::Settings;
use std::rc::Rc;
use std::time::{Duration, Instant};
use x11rb::connection::Connection;
use x11rb::protocol::screensaver::{ConnectionExt, State};

pub struct Desktop {
    display: Rc<Display>,
    sensors: Sensors,
    due: Instant,
    has_warned: bool,
}

impl Desktop {
    pub fn new(display: Rc<Display>) -> Self {
        Self { display, sensors: Sensors::new(), due: Instant::now(), has_warned: false }
    }

    fn rest(&self) -> (f32, bool) {
        let root = self.display.root.root;
        let reply = self.display.link.screensaver_query_info(root).ok().and_then(|cookie| cookie.reply().ok());
        reply.map_or((0.0, false), |reply| {
            (reply.ms_since_user_input as f32 / 1000.0, State::from(reply.state) == State::ON)
        })
    }

    fn has_fullscreen_app(&self) -> bool {
        let (display, atoms) = (&self.display, &self.display.atoms);
        let active = display.numbers(display.root.root, atoms._NET_ACTIVE_WINDOW).first().copied().unwrap_or(0);
        active != 0 && display.numbers(active, atoms._NET_WM_STATE).contains(&atoms._NET_WM_STATE_FULLSCREEN)
    }

    fn can_see_through(&mut self) -> bool {
        let has_compositor = self.display.has_compositor();
        if !has_compositor && !self.has_warned {
            self.has_warned = true;
            eprintln!("No compositor is running, so nothing can be see-through. The weather waits until one starts.");
        }
        has_compositor
    }
}

impl Desk for Desktop {
    type Overlay = GlassWindow;

    fn open_overlay(&mut self, screen: Screen) -> Option<GlassWindow> {
        GlassWindow::new(self.display.clone(), screen)
            .inspect_err(|trouble| eprintln!("No weather here: {trouble}"))
            .ok()
    }

    fn screens(&mut self) -> Vec<Screen> {
        self.display.screens()
    }

    fn front_to_back(&mut self) -> Vec<Frame> {
        frames::front_to_back(&self.display)
    }

    fn cursor(&mut self) -> Option<(i32, i32)> {
        self.display.cursor()
    }

    fn audience(&mut self) -> Audience {
        if !self.can_see_through() || self.has_fullscreen_app() {
            Audience::Busy
        } else if self.rest().1 {
            Audience::Away
        } else {
            Audience::Watching
        }
    }

    fn hour(&mut self) -> u32 {
        sensors::hour()
    }

    fn read(&mut self, seconds: f32) -> Readings {
        let (idle_seconds, _) = self.rest();
        self.sensors.read(seconds, idle_seconds)
    }

    fn processes(&mut self) -> Vec<Process> {
        processes::list()
    }

    fn save(&mut self, settings: &Settings) {
        store::save(settings);
    }

    fn wait(&mut self, rest: Duration) {
        loop {
            match self.display.link.poll_for_event() {
                Ok(Some(_)) => {}
                Ok(None) => break,
                Err(_) => std::process::exit(0),
            }
        }
        self.due = (self.due + rest).max(Instant::now());
        std::thread::sleep(self.due.saturating_duration_since(Instant::now()));
    }
}
