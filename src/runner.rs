use crate::desk::{Desk, Overlay, Screen};
use crate::director::{Audience, Director};
use crate::ledges::{self, Frame};
use crate::order::Order;
use crate::shared::{Shared, Status};
use crate::sky::{Scene, Sky};
use std::time::{Duration, Instant};

const READ_EVERY: Duration = Duration::from_secs(1);
const FRAME: Duration = Duration::from_micros(33_333);
const CALM_FRAME: Duration = Duration::from_millis(50);
const NAP: Duration = Duration::from_millis(250);
const LOOK_FOR_WINDOWS_EVERY: Duration = Duration::from_millis(100);
const LONGEST_STEP: f32 = 0.1;
const HIGHEST_LEDGE: f32 = 40.0;
const TALLEST_PANEL: f32 = 60.0;

struct View<O> {
    screen: Screen,
    overlay: O,
    sky: Sky,
    is_painted_still: bool,
    is_taken: bool,
}

impl<O: Overlay> View<O> {
    fn open(screen: Screen, overlay: O) -> Self {
        let seed = std::time::UNIX_EPOCH.elapsed().map_or(1, |time| time.subsec_nanos()) ^ screen.x as u32;
        let sky = Sky::new(screen.width, screen.height, screen.scale, seed);
        Self { screen, overlay, sky, is_painted_still: false, is_taken: false }
    }

    fn show(&mut self) {
        if self.sky.is_clear() {
            self.hide();
            return;
        }
        let is_still = self.sky.is_still();
        if !(is_still && self.is_painted_still) {
            self.overlay.paint(&mut |canvas| self.sky.draw(canvas));
        }
        self.is_painted_still = is_still;
    }

    fn hide(&mut self) {
        self.overlay.hide();
        self.is_painted_still = false;
    }

    fn place_of(&self, (x, y): (i32, i32)) -> Option<(f32, f32)> {
        let (x, y) = (x - self.screen.x, y - self.screen.y);
        let panel = (TALLEST_PANEL * self.screen.scale) as i32;
        let is_near = (0..self.screen.width).contains(&x) && (-panel..self.screen.height).contains(&y);
        is_near.then_some((x as f32, y.max(0) as f32))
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

    fn here(&self, all: &[Frame]) -> Vec<Frame> {
        let Screen { x, y, .. } = self.screen;
        all.iter()
            .map(|frame| Frame {
                id: frame.id,
                left: frame.left - x,
                top: frame.top - y,
                right: frame.right - x,
                bottom: frame.bottom - y,
                is_fullscreen: frame.is_fullscreen,
            })
            .collect()
    }

    fn look_for_windows(&mut self, all: &[Frame]) -> bool {
        let Screen { width, height, scale, .. } = self.screen;
        self.sky.set_ledges(ledges::find(&self.here(all), width, height, (HIGHEST_LEDGE * scale) as i32))
    }
}

struct Runner<'a, D: Desk> {
    desk: &'a mut D,
    shared: &'a Shared,
    director: Director,
    views: Vec<View<D::Overlay>>,
    audience: Audience,
    is_paused: bool,
    windows_moved: bool,
    last_look: Instant,
}

pub fn run<D: Desk>(desk: &mut D, shared: &Shared) {
    if let Some(mut runner) = Runner::start(desk, shared) {
        runner.run();
    }
}

impl<'a, D: Desk> Runner<'a, D> {
    fn start(desk: &'a mut D, shared: &'a Shared) -> Option<Self> {
        let settings = shared.status().settings;
        let is_first_run = !settings.has_seen_tour;
        let mut runner = Self {
            shared,
            director: Director::new(settings, desk.hour()),
            views: Vec::new(),
            audience: desk.audience(),
            desk,
            is_paused: false,
            windows_moved: false,
            last_look: Instant::now(),
        };
        let first_orders = shared.take_orders();
        if first_orders.contains(&Order::Quit) {
            return None;
        }
        if is_first_run {
            runner.remember_tour();
            if first_orders.is_empty() {
                runner.director.start_tour();
            }
        }
        first_orders.into_iter().for_each(|order| runner.obey(order));
        runner.match_screens();
        Some(runner)
    }

    fn run(&mut self) {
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
                self.read(seconds);
            }
            let dt = last_step.elapsed().as_secs_f32().min(LONGEST_STEP);
            last_step = Instant::now();
            let rest = self.show(dt);
            self.desk.wait(rest);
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
                for view in &mut self.views {
                    view.overlay.set_hidden_from_sharing(settings.hides_from_sharing);
                }
                self.desk.save(&settings);
                self.director.settings = settings;
            }
            Order::Quit => {}
        }
        self.publish();
    }

    fn remember_tour(&mut self) {
        self.director.settings.has_seen_tour = true;
        self.desk.save(&self.director.settings);
    }

    fn publish(&self) {
        self.shared.publish(Status {
            headline: self.director.headline(),
            icon: self.director.icon(),
            is_night: self.director.is_night(),
            chosen: self.director.chosen,
            is_paused: self.is_paused,
            settings: self.director.settings.clone(),
        });
    }

    fn read(&mut self, seconds: f32) {
        self.audience = self.desk.audience();
        self.match_screens();
        let frames = self.desk.front_to_back();
        for view in &mut self.views {
            view.is_taken = ledges::is_taken(&view.here(&frames), view.screen.width, view.screen.height);
        }
        let is_seen = !self.is_paused && !self.views.iter().all(|view| view.is_taken);
        let attention = if self.audience == Audience::Watching && !is_seen { Audience::Busy } else { self.audience };
        self.director.hour = self.desk.hour();
        self.director.read(self.desk.read(seconds), attention, seconds);
        if self.director.wants_culprits() {
            self.director.blame(&self.desk.processes());
        }
        for view in &mut self.views {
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
        let cursor = self.desk.cursor();
        let speaker = self.views.iter().position(|view| !view.is_taken);
        for (index, view) in self.views.iter_mut().enumerate() {
            if snow > 0.0 {
                view.sky.let_snow_lie(snow);
            }
            if view.is_taken {
                view.hide();
                continue;
            }
            let cursor = cursor.and_then(|spot| view.place_of(spot));
            let caption = scene.caption.clone().filter(|_| Some(index) == speaker);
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
        let frames = self.desk.front_to_back();
        self.windows_moved = false;
        for view in &mut self.views {
            self.windows_moved |= view.look_for_windows(&frames);
        }
    }

    fn match_screens(&mut self) {
        let screens = self.desk.screens();
        if screens.is_empty() {
            return;
        }
        self.views.retain(|view| screens.iter().any(|screen| screen.is_same_place(&view.screen)));
        for screen in screens {
            let is_hidden = self.director.settings.hides_from_sharing;
            match self.views.iter_mut().find(|view| view.screen.is_same_place(&screen)) {
                Some(view) if view.screen.height != screen.height => {
                    if let Some(mut overlay) = self.desk.open_overlay(screen) {
                        overlay.set_hidden_from_sharing(is_hidden);
                        view.overlay = overlay;
                        view.screen = screen;
                        view.sky.set_floor(screen.height);
                        view.is_painted_still = false;
                    }
                }
                Some(_) => {}
                None => {
                    if let Some(mut overlay) = self.desk.open_overlay(screen) {
                        overlay.set_hidden_from_sharing(is_hidden);
                        self.views.push(View::open(screen, overlay));
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests;
