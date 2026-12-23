use super::snow::DEEPEST_ON_FLOOR;
use super::*;

const FRAME: f32 = 1.0 / 30.0;

fn sky() -> Sky {
    Sky::new(800, 420, 1.0, 7)
}

fn run_scene(sky: &mut Sky, scene: &Scene, seconds: f32) {
    for _ in 0..(seconds * 30.0) as i32 {
        sky.step(FRAME, scene, None);
    }
}

fn run(sky: &mut Sky, weather: Weather, seconds: f32) {
    run_scene(sky, &Scene::of(weather), seconds);
}

fn rest(sky: &mut Sky, weather: Weather, seconds: f32) {
    run_scene(sky, &Scene { is_showing: false, ..Scene::of(weather) }, seconds);
}

fn window(left: i32, top: i32) -> Ledge {
    Ledge { id: 5, left, right: left + 300, top, open: vec![(left, left + 300)] }
}

#[test]
fn every_weather_shows_then_clears_up_quickly() {
    for weather in Weather::ALL {
        let mut sky = sky();
        run(&mut sky, weather, 20.0);
        assert!(!sky.is_clear(), "{weather:?}");
        rest(&mut sky, Weather::Sun, 14.0);
        assert!(sky.is_clear(), "{weather:?}");
    }
}

#[test]
fn snow_piles_up_to_a_limit_then_melts_soon_after_you_return() {
    let mut sky = sky();
    run(&mut sky, Weather::Snow, 600.0);
    let deepest = sky.snow_depth();
    assert!(deepest > 10.0 && deepest <= DEEPEST_ON_FLOOR, "{deepest}");
    rest(&mut sky, Weather::Snow, 40.0);
    assert!(sky.is_still() && !sky.is_clear());
    rest(&mut sky, Weather::Sun, 8.0);
    assert!(!sky.is_clear());
    rest(&mut sky, Weather::Sun, 20.0);
    assert!(sky.is_clear());
}

#[test]
fn snow_that_fell_unseen_is_there_on_return() {
    let mut sky = sky();
    sky.let_snow_lie(900.0);
    assert!(sky.snow_depth() > 10.0);
}

#[test]
fn snow_settles_on_a_window_and_falls_off_when_it_moves() {
    let mut sky = sky();
    sky.set_ledges(vec![window(200, 200)]);
    run(&mut sky, Weather::Snow, 120.0);
    assert_eq!(sky.windows_with_snow(), 1);
    for step in 1..20 {
        sky.set_ledges(vec![window(200 + step * 15, 200)]);
        sky.step(FRAME, &Scene::of(Weather::Snow), None);
    }
    let crumbs_fall = sky.snow.is_falling();
    sky.set_ledges(Vec::new());
    assert!(crumbs_fall);
    assert_eq!(sky.windows_with_snow(), 0);
}

#[test]
fn a_window_higher_up_does_not_shelter_the_one_in_front() {
    let mut sky = sky();
    let behind = Ledge { id: 6, ..window(200, 200) };
    sky.set_ledges(vec![window(200, 300), behind]);
    run(&mut sky, Weather::Snow, 60.0);
    assert_eq!(sky.windows_with_snow(), 2);
}

#[test]
fn a_resized_window_keeps_its_snow() {
    let mut sky = sky();
    sky.set_ledges(vec![window(200, 200)]);
    sky.let_snow_lie(300.0);
    for right in [900, 201, 350, 200] {
        sky.set_ledges(vec![Ledge { right, open: vec![(150, 1000)], ..window(200, 200) }]);
        let mut pixels = vec![0; 800 * 420];
        sky.draw(&mut Canvas::new(&mut pixels, 800, 420));
    }
}

#[test]
fn the_mouse_sweeps_snow_away() {
    let mut sky = sky();
    sky.let_snow_lie(900.0);
    let before = sky.snow_depth();
    let scene = Scene { is_showing: false, ..Scene::of(Weather::Snow) };
    for step in 0..80 {
        sky.step(FRAME, &scene, Some((step as f32 * 10.0, 405.0)));
    }
    assert!(sky.snow_depth() < before * 0.35, "{before} to {}", sky.snow_depth());
}

#[test]
fn everything_drawn_is_inside_the_touched_area() {
    for weather in Weather::ALL {
        for is_night in [false, true] {
            let mut sky = sky();
            sky.set_ledges(vec![window(-40, 200)]);
            let caption = Some("chrome is using 71% of the processor".into());
            let scene = Scene { is_night, has_rainbow: true, caption, ..Scene::of(weather) };
            for _ in 0..30 {
                run_scene(&mut sky, &scene, 0.5);
                let mut pixels = vec![0; 800 * 420];
                let mut canvas = Canvas::new(&mut pixels, 800, 420);
                sky.draw(&mut canvas);
                let touched = canvas.touched;
                canvas.clear(touched);
                assert!(pixels.iter().all(|pixel| *pixel == 0), "{weather:?}");
            }
        }
    }
}

#[test]
fn drawing_works_on_a_tiny_screen() {
    for weather in Weather::ALL {
        let mut sky = Sky::new(120, 60, 2.5, 3);
        run(&mut sky, weather, 30.0);
        let mut pixels = vec![0; 120 * 60];
        sky.draw(&mut Canvas::new(&mut pixels, 120, 60));
    }
}
