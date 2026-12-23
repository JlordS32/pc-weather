use super::overlay::Overlay;
use super::pacer::Pacer;
use super::sensors::{self, Audience, Screen, Sensors};
use super::shared::Shared;
use pc_weather::forecast::{Forecaster, Weather};
use pc_weather::sky::Sky;
use std::time::{Duration, Instant};

const READ_EVERY: Duration = Duration::from_secs(1);
const FRAME: Duration = Duration::from_micros(33_333);
const NAP: Duration = Duration::from_millis(250);
const LONGEST_STEP: f32 = 0.1;

struct View {
    overlay: Overlay,
    sky: Sky,
    is_painted_still: bool,
}

impl View {
    fn open(screen: Screen) -> Option<Self> {
        let seed = std::time::UNIX_EPOCH.elapsed().map_or(1, |time| time.subsec_nanos()) ^ screen.x as u32;
        let sky = Sky::new(screen.width, screen.height, screen.floor, screen.scale, seed);
        Some(Self { overlay: Overlay::new(screen)?, sky, is_painted_still: false })
    }

    fn show(&mut self) -> bool {
        if self.sky.is_clear() {
            self.overlay.hide();
            self.is_painted_still = false;
            return false;
        }
        let is_still = self.sky.is_still();
        if !(is_still && self.is_painted_still) {
            self.overlay.paint(|canvas| self.sky.draw(canvas));
        }
        self.is_painted_still = is_still;
        !is_still
    }

    fn hide(&mut self) {
        self.overlay.hide();
        self.is_painted_still = false;
    }
}

pub fn watch(shared: &Shared) {
    let mut sensors = Sensors::new();
    let mut forecaster = Forecaster::default();
    let mut pacer = Pacer::new();
    let mut views = Vec::new();
    match_screens(&mut views);
    let mut audience = sensors::audience();
    let mut unseen_snow = 0.0;
    let mut last_read = Instant::now();
    let mut last_step = Instant::now();

    loop {
        let state = shared.read();
        if state.quitting {
            return;
        }
        forecaster.chosen = state.chosen;
        if last_read.elapsed() >= READ_EVERY {
            let seconds = last_read.elapsed().as_secs_f32();
            last_read = Instant::now();
            forecaster.read(sensors.read(), seconds);
            audience = sensors::audience();
            match audience {
                Audience::Watching => forecaster.pass_time(seconds),
                Audience::Away if forecaster.weather() == Weather::Snow => unseen_snow += seconds,
                _ => {}
            }
            match_screens(&mut views);
            for view in &views {
                view.overlay.stay_on_top();
            }
            shared.change(|state| state.headline = forecaster.headline());
        }
        shared.change(|state| state.weather = forecaster.weather());

        let dt = last_step.elapsed().as_secs_f32().min(LONGEST_STEP);
        last_step = Instant::now();
        let mut is_moving = false;
        for view in &mut views {
            if state.paused || audience != Audience::Watching {
                view.hide();
                continue;
            }
            if unseen_snow > 0.0 {
                view.sky.let_snow_lie(unseen_snow);
            }
            view.sky.step(dt, forecaster.outlook(), sensors::cursor_y(&view.overlay.screen));
            is_moving |= view.show();
        }
        if audience == Audience::Watching {
            unseen_snow = 0.0;
        }
        pacer.wait(if is_moving { FRAME } else { NAP });
    }
}

fn match_screens(views: &mut Vec<View>) {
    let screens = sensors::screens();
    if screens.is_empty() {
        return;
    }
    views.retain(|view| screens.iter().any(|screen| screen.has_same_shape(&view.overlay.screen)));
    for screen in screens {
        match views.iter_mut().find(|view| view.overlay.screen.has_same_shape(&screen)) {
            Some(view) if view.overlay.screen.floor != screen.floor => {
                if let Some(overlay) = Overlay::new(screen) {
                    view.overlay = overlay;
                    view.sky.set_floor(screen.floor);
                    view.is_painted_still = false;
                }
            }
            Some(_) => {}
            None => views.extend(View::open(screen)),
        }
    }
}
