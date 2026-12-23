use super::*;
use crate::canvas::Canvas;
use crate::culprit::Process;
use crate::forecast::{Readings, Weather};
use crate::settings::Settings;
use std::cell::RefCell;
use std::rc::Rc;

#[derive(Default)]
struct Seen {
    paints: usize,
    is_shown: bool,
    is_private: bool,
}

struct FakeOverlay(Rc<RefCell<Seen>>, Screen);

impl Overlay for FakeOverlay {
    fn paint(&mut self, draw: &mut dyn FnMut(&mut Canvas)) {
        let mut pixels = vec![0; (self.1.width * self.1.height) as usize];
        draw(&mut Canvas::new(&mut pixels, self.1.width, self.1.height));
        let mut seen = self.0.borrow_mut();
        seen.paints += 1;
        seen.is_shown = true;
    }

    fn hide(&mut self) {
        self.0.borrow_mut().is_shown = false;
    }

    fn stay_on_top(&mut self) {}

    fn set_hidden_from_sharing(&mut self, is_hidden: bool) {
        self.0.borrow_mut().is_private = is_hidden;
    }
}

struct FakeDesk {
    seen: Rc<RefCell<Seen>>,
    screens: Vec<Screen>,
    audience: Audience,
    saved: Vec<Settings>,
    has_film: bool,
    memory: f32,
    hoarder: &'static str,
}

const SCREEN: Screen = Screen { x: 0, y: 0, width: 400, height: 240, scale: 1.0 };

impl FakeDesk {
    fn new() -> Self {
        Self {
            seen: Rc::default(),
            screens: vec![SCREEN],
            audience: Audience::Watching,
            saved: Vec::new(),
            has_film: false,
            memory: 0.3,
            hoarder: "blender",
        }
    }
}

impl Desk for FakeDesk {
    type Overlay = FakeOverlay;

    fn open_overlay(&mut self, screen: Screen) -> Option<FakeOverlay> {
        Some(FakeOverlay(self.seen.clone(), screen))
    }
    fn screens(&mut self) -> Vec<Screen> {
        self.screens.clone()
    }
    fn front_to_back(&mut self) -> Vec<Frame> {
        let film = Frame { id: 2, left: 0, top: 0, right: 400, bottom: 241, is_fullscreen: true };
        let note = Frame { id: 1, left: 50, top: 100, right: 300, bottom: 200, is_fullscreen: false };
        self.has_film.then_some(film).into_iter().chain([note]).collect()
    }
    fn cursor(&mut self) -> Option<(i32, i32)> {
        Some((200, 200))
    }
    fn audience(&mut self) -> Audience {
        self.audience
    }
    fn hour(&mut self) -> u32 {
        12
    }
    fn read(&mut self, _: f32) -> Readings {
        Readings { cpu: 0.1, memory: self.memory, ..Default::default() }
    }
    fn processes(&mut self) -> Vec<Process> {
        vec![Process { pid: 1, name: self.hoarder.into(), cpu_seconds: 0.0, memory: 9 }]
    }
    fn save(&mut self, settings: &Settings) {
        self.saved.push(settings.clone());
    }
    fn wait(&mut self, _: Duration) {}
}

fn toured() -> Settings {
    Settings { has_seen_tour: true, ..Default::default() }
}

fn show(runner: &mut Runner<FakeDesk>, seconds: f32) -> Duration {
    (0..(seconds * 30.0) as i32).map(|_| runner.show(1.0 / 30.0)).last().unwrap()
}

#[test]
fn the_first_run_gives_a_tour_and_remembers_it() {
    let (mut desk, shared) = (FakeDesk::new(), Shared::new(Settings::default(), None));
    let runner = Runner::start(&mut desk, &shared).unwrap();
    assert!(runner.director.is_touring());
    assert!(desk.saved[0].has_seen_tour);
}

#[test]
fn a_command_on_the_first_run_skips_the_tour() {
    let (mut desk, shared) = (FakeDesk::new(), Shared::new(Settings::default(), Some(Order::Choose(Weather::Fog))));
    let runner = Runner::start(&mut desk, &shared).unwrap();
    assert!(!runner.director.is_touring());
    assert_eq!(shared.status().chosen, Some(Weather::Fog));
}

#[test]
fn nothing_is_painted_while_the_sky_is_clear_or_the_pile_lies_still() {
    let (mut desk, shared) = (FakeDesk::new(), Shared::new(toured(), None));
    let seen = desk.seen.clone();
    let mut runner = Runner::start(&mut desk, &shared).unwrap();
    show(&mut runner, 2.0);
    assert!(seen.borrow().is_shown);
    (0..40).for_each(|_| runner.read(1.0));
    assert_eq!(show(&mut runner, 5.0), NAP);
    assert!(!seen.borrow().is_shown);
    let paints = seen.borrow().paints;
    show(&mut runner, 5.0);
    assert_eq!(seen.borrow().paints, paints);
}

#[test]
fn games_and_pausing_hide_the_weather() {
    let (mut desk, shared) = (FakeDesk::new(), Shared::new(toured(), Some(Order::Choose(Weather::Rain))));
    let seen = desk.seen.clone();
    let mut runner = Runner::start(&mut desk, &shared).unwrap();
    show(&mut runner, 1.0);
    assert!(seen.borrow().is_shown);
    runner.desk.audience = Audience::Busy;
    runner.read(1.0);
    show(&mut runner, 0.1);
    assert!(!seen.borrow().is_shown);
    runner.desk.audience = Audience::Watching;
    runner.read(1.0);
    show(&mut runner, 0.1);
    assert!(seen.borrow().is_shown);
    runner.obey(Order::Pause);
    show(&mut runner, 0.1);
    assert!(!seen.borrow().is_shown && shared.status().is_paused);
    runner.obey(Order::Resume);
    show(&mut runner, 0.1);
    assert!(seen.borrow().is_shown);
}

#[test]
fn screens_can_come_go_and_change_while_it_runs() {
    let (mut desk, shared) = (FakeDesk::new(), Shared::new(toured(), Some(Order::Choose(Weather::Snow))));
    let mut runner = Runner::start(&mut desk, &shared).unwrap();
    show(&mut runner, 60.0);
    let depth = runner.views[0].sky.snow_depth();
    assert!(depth > 0.5);
    runner.desk.screens = vec![Screen { height: 200, ..SCREEN }, Screen { x: 400, ..SCREEN }];
    runner.read(1.0);
    assert_eq!(runner.views.len(), 2);
    assert!(runner.views[0].sky.snow_depth() >= depth);
    show(&mut runner, 1.0);
    runner.desk.screens.clear();
    runner.read(1.0);
    assert_eq!(runner.views.len(), 2);
}

#[test]
fn settings_are_saved_and_applied() {
    let (mut desk, shared) = (FakeDesk::new(), Shared::new(toured(), None));
    let seen = desk.seen.clone();
    let mut runner = Runner::start(&mut desk, &shared).unwrap();
    let settings = Settings { hides_from_sharing: true, ..toured() };
    runner.obey(Order::Change(settings.clone()));
    assert!(seen.borrow().is_private);
    assert_eq!(shared.status().settings, settings);
    assert_eq!(desk.saved, vec![settings]);
}

#[test]
fn a_film_on_one_screen_leaves_the_other_its_weather() {
    let (mut desk, shared) = (FakeDesk::new(), Shared::new(toured(), Some(Order::Choose(Weather::Rain))));
    desk.screens.push(Screen { x: 400, ..SCREEN });
    desk.has_film = true;
    let mut runner = Runner::start(&mut desk, &shared).unwrap();
    runner.read(1.0);
    assert_eq!(runner.views.iter().map(|view| view.is_taken).collect::<Vec<_>>(), [true, false]);
    show(&mut runner, 1.0);
    assert!(runner.views[0].sky.is_clear() && !runner.views[1].sky.is_clear());
}

fn rain_card(hoarder: &'static str) -> String {
    let (mut desk, shared) = (FakeDesk::new(), Shared::new(toured(), None));
    (desk.memory, desk.hoarder) = (0.86, hoarder);
    let mut runner = Runner::start(&mut desk, &shared).unwrap();
    runner.read(1.0);
    runner.director.scene(0.1).caption.unwrap()
}

#[test]
fn the_first_rain_card_already_names_the_app() {
    assert_eq!(rain_card("blender"), "Memory is 86% full, and blender has the most");
}

#[test]
fn a_name_the_card_cannot_write_is_left_out() {
    assert_eq!(rain_card("プレーヤー"), "Memory is 86% full");
}
