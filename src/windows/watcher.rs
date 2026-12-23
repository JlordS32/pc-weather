use super::overlay::Overlay;
use super::pacer::Pacer;
use super::sensors::{self, Screen, Sensors};
use super::shared::{Shared, Status};
use super::{frames, processes, store};
use pc_weather::director::{Audience, Director};
use pc_weather::ledges;
use pc_weather::order::Order;
use pc_weather::sky::{Scene, Sky};
use std::time::{Duration, Instant};

const READ_EVERY: Duration = Duration::from_secs(1);
const FRAME: Duration = Duration::from_micros(33_333);
const CALM_FRAME: Duration = Duration::from_millis(50);
const NAP: Duration = Duration::from_millis(250);
const LOOK_FOR_WINDOWS_EVERY: Duration = Duration::from_millis(100);
const LONGEST_STEP: f32 = 0.1;
const HIGHEST_LEDGE: f32 = 40.0;

struct View {
    overlay: Overlay,
    sky: Sky,
    is_painted_still: bool,
}

impl View {
    fn open(screen: Screen, is_hidden_from_sharing: bool) -> Option<Self> {
        let seed = std::time::UNIX_EPOCH.elapsed().map_or(1, |time| time.subsec_nanos()) ^ screen.x as u32;
        let sky = Sky::new(screen.width, screen.height, screen.scale, seed);
        let overlay = Overlay::new(screen)?;
        overlay.set_hidden_from_sharing(is_hidden_from_sharing);
        Some(Self { overlay, sky, is_painted_still: false })
    }

    fn show(&mut self) {
        if self.sky.is_clear() {
            self.hide();
            return;
        }
        let is_still = self.sky.is_still();
        if !(is_still && self.is_painted_still) {
            self.overlay.paint(|canvas| self.sky.draw(canvas));
        }
        self.is_painted_still = is_still;
    }

    fn hide(&mut self) {
        self.overlay.hide();
        self.is_painted_still = false;
    }

    fn rest_after_frame(&self) -> Duration {
        if self.sky.is_clear() || self.sky.is_still() {
            NAP
        } else if self.sky.is_calm() {
            CALM_FRAME
        } else {
            FRAME
        }
    }

    fn look_for_windows(&mut self, all: &[ledges::Frame]) -> bool {
        let Screen { x, y, width, height, scale } = self.overlay.screen;
        let here: Vec<ledges::Frame> = all
            .iter()
            .map(|frame| ledges::Frame {
                id: frame.id,
                left: frame.left - x,
                top: frame.top - y,
                right: frame.right - x,
                bottom: frame.bottom - y,
            })
            .collect();
        self.sky.set_ledges(ledges::find(&here, width, height, (HIGHEST_LEDGE * scale) as i32))
    }
}

struct Watcher<'a> {
    shared: &'a Shared,
    director: Director,
    views: Vec<View>,
    audience: Audience,
    is_paused: bool,
    windows_moved: bool,
    last_look: Instant,
}

pub fn watch(shared: &Shared) {
    let settings = shared.status().settings;
    let is_first_run = !settings.has_seen_tour;
    let mut watcher = Watcher {
        shared,
        director: Director::new(settings, sensors::hour()),
        views: Vec::new(),
        audience: sensors::audience(),
        is_paused: false,
        windows_moved: false,
        last_look: Instant::now(),
    };
    let first_orders = shared.take_orders();
    if first_orders.contains(&Order::Quit) {
        return;
    }
    if is_first_run {
        watcher.remember_tour();
        if first_orders.is_empty() {
            watcher.director.start_tour();
        }
    }
    first_orders.into_iter().for_each(|order| watcher.obey(order));
    watcher.match_screens();
    watcher.run();
}

impl Watcher<'_> {
    fn run(&mut self) {
        let mut sensors = Sensors::new();
        let mut pacer = Pacer::new();
        let mut last_read = Instant::now();
        let mut last_step = Instant::now();
        loop {
            for order in self.shared.take_orders() {
                if order == Order::Quit {
                    return;
                }
                self.obey(order);
            }
            if last_read.elapsed() >= READ_EVERY {
                let seconds = last_read.elapsed().as_secs_f32();
                last_read = Instant::now();
                self.read(&mut sensors, seconds);
            }
            let dt = last_step.elapsed().as_secs_f32().min(LONGEST_STEP);
            last_step = Instant::now();
            let rest = self.show(dt);
            pacer.wait(rest);
        }
    }

    fn obey(&mut self, order: Order) {
        match order {
            Order::Follow | Order::Choose(_) | Order::Tour => {
                self.is_paused = false;
                self.director.stop_tour();
                self.director.chosen = if let Order::Choose(weather) = order { Some(weather) } else { None };
                if order == Order::Tour {
                    self.director.start_tour();
                }
            }
            Order::Pause => self.is_paused = true,
            Order::Resume => self.is_paused = false,
            Order::Change(settings) => {
                for view in &self.views {
                    view.overlay.set_hidden_from_sharing(settings.hides_from_sharing);
                }
                store::save(&settings);
                self.director.settings = settings;
            }
            Order::Quit => {}
        }
        self.publish();
    }

    fn remember_tour(&mut self) {
        self.director.settings.has_seen_tour = true;
        store::save(&self.director.settings);
    }

    fn publish(&self) {
        self.shared.publish(Status {
            headline: self.director.headline(),
            icon: self.director.icon(),
            chosen: self.director.chosen,
            is_paused: self.is_paused,
            settings: self.director.settings.clone(),
        });
    }

    fn read(&mut self, sensors: &mut Sensors, seconds: f32) {
        self.audience = sensors::audience();
        let attention = if self.is_paused { Audience::Busy } else { self.audience };
        if self.director.wants_culprits() {
            self.director.blame(&processes::list());
        }
        self.director.hour = sensors::hour();
        self.director.read(sensors.read(seconds), attention, seconds);
        self.match_screens();
        for view in &self.views {
            view.overlay.stay_on_top();
        }
        self.publish();
    }

    fn show(&mut self, dt: f32) -> Duration {
        if self.is_paused || self.audience != Audience::Watching {
            self.views.iter_mut().for_each(View::hide);
            return NAP;
        }
        self.look_for_windows();
        let snow = self.director.take_unseen_snow();
        let scene = self.director.scene(dt);
        for (index, view) in self.views.iter_mut().enumerate() {
            if snow > 0.0 {
                view.sky.let_snow_lie(snow);
            }
            let cursor = sensors::cursor(&view.overlay.screen);
            let caption = scene.caption.clone().filter(|_| index == 0);
            view.sky.step(dt, &Scene { caption, ..scene.clone() }, cursor);
            view.show();
        }
        self.views.iter().map(View::rest_after_frame).min().unwrap_or(NAP)
    }

    fn look_for_windows(&mut self) {
        let is_due = self.windows_moved || self.last_look.elapsed() >= LOOK_FOR_WINDOWS_EVERY;
        if !is_due || !self.views.iter().any(|view| view.sky.uses_ledges()) {
            return;
        }
        self.last_look = Instant::now();
        let frames = frames::front_to_back();
        self.windows_moved = self.views.iter_mut().fold(false, |moved, view| view.look_for_windows(&frames) || moved);
    }

    fn match_screens(&mut self) {
        let screens = sensors::screens();
        if screens.is_empty() {
            return;
        }
        self.views.retain(|view| screens.iter().any(|screen| screen.is_same_place(&view.overlay.screen)));
        for screen in screens {
            let is_hidden = self.director.settings.hides_from_sharing;
            match self.views.iter_mut().find(|view| view.overlay.screen.is_same_place(&screen)) {
                Some(view) if view.overlay.screen.height != screen.height => {
                    if let Some(overlay) = Overlay::new(screen) {
                        overlay.set_hidden_from_sharing(is_hidden);
                        view.overlay = overlay;
                        view.sky.set_floor(screen.height);
                        view.is_painted_still = false;
                    }
                }
                Some(_) => {}
                None => self.views.extend(View::open(screen, is_hidden)),
            }
        }
    }
}
