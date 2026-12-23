use super::{card, pointer, save};
use crate::desktop::Desktop;
use pc_weather::canvas::{palette, shape, Canvas, Picture, Rgb};
use pc_weather::forecast::Weather;
use pc_weather::icon::{self, Face};
use pc_weather::menu::{self, Abilities, Item};
use pc_weather::settings::Settings;
use pc_weather::shared::Status;

const WIDTH: i32 = 1100;
const HEIGHT: i32 = 640;
const SCALE: f32 = 1.5;
const ROW: f32 = 36.0;
const LINE_ROW: f32 = 14.0;
const PADDING: f32 = 10.0;
const INDENT: f32 = 38.0;
const TEXT: f32 = 12.0;
const HIGHLIGHT: Rgb = Rgb(214, 224, 250);
const FAINT: Rgb = Rgb(130, 140, 180);

fn height_of(item: &Item) -> f32 {
    match item {
        Item::Line => LINE_ROW,
        _ => ROW,
    }
}

fn height(items: &[Item]) -> f32 {
    items.iter().map(height_of).sum::<f32>() + PADDING * 2.0
}

fn paint_tick(canvas: &mut Canvas, (x, y): shape::Point) {
    canvas.fill((x - 8.0, y - 7.0, x + 9.0, y + 7.0), palette::RAIN, 1.0, |point| {
        let short = shape::capsule(point, (x - 6.0, y), (x - 2.0, y + 4.0), 1.6);
        short.min(shape::capsule(point, (x - 2.0, y + 4.0), (x + 6.0, y - 5.0), 1.6))
    });
}

fn arrow(canvas: &mut Canvas, (x, y): shape::Point) {
    canvas.fill((x - 6.0, y - 7.0, x + 6.0, y + 7.0), palette::INK, 1.0, |point| {
        let upper = shape::capsule(point, (x - 2.0, y - 5.0), (x + 3.0, y), 1.3);
        upper.min(shape::capsule(point, (x + 3.0, y), (x - 2.0, y + 5.0), 1.3))
    });
}

fn highlight(canvas: &mut Canvas, (left, top): shape::Point, wide: f32) {
    let middle = (left + wide / 2.0, top + ROW / 2.0);
    canvas.fill((left, top, left + wide, top + ROW), HIGHLIGHT, 1.0, |point| {
        shape::rounded_box(point, middle, (wide / 2.0 - 6.0, ROW / 2.0 - 1.0), 8.0)
    });
}

fn paint_menu(desktop: &Desktop, canvas: &mut Canvas, items: &[Item], (left, top): shape::Point, wide: f32) {
    card(canvas, (left, top), (wide, height(items)), 14.0);
    let mut y = top + PADDING;
    for item in items {
        let base = (left + INDENT, y + ROW / 2.0 + 6.0);
        match item {
            Item::Title(text) => desktop.write(canvas, text, (left + 16.0, base.1), TEXT, FAINT),
            Item::Line => {
                let middle = y + LINE_ROW / 2.0;
                let ends = ((left + 12.0, middle), (left + wide - 12.0, middle));
                canvas.fill((ends.0 .0, middle - 2.0, ends.1 .0, middle + 2.0), palette::FROST, 1.0, |point| {
                    shape::capsule(point, ends.0, ends.1, 0.8)
                });
            }
            Item::Button { text, tick, .. } => {
                desktop.write(canvas, text, base, TEXT, palette::INK);
                if *tick == Some(true) {
                    paint_tick(canvas, (left + 22.0, y + ROW / 2.0));
                }
            }
            Item::Group { text, .. } => {
                if *text == "Pick a weather" {
                    highlight(canvas, (left, y), wide);
                }
                desktop.write(canvas, text, base, TEXT, palette::INK);
                arrow(canvas, (left + wide - 20.0, y + ROW / 2.0));
            }
        }
        y += height_of(item);
    }
}

fn paint_faces(desktop: &Desktop, canvas: &mut Canvas) {
    let faces = [
        (Face::Weather(Weather::Sun), "Sun"),
        (Face::Moon, "Night"),
        (Face::Weather(Weather::Rain), "Rain"),
        (Face::Weather(Weather::Storm), "Storm"),
        (Face::Weather(Weather::Snow), "Snow"),
        (Face::Weather(Weather::Wind), "Wind"),
        (Face::Weather(Weather::Fog), "Fog"),
        (Face::Paused, "Paused"),
    ];
    let (left, top) = (44.0, 130.0);
    card(canvas, (left, top), (340.0, 300.0), 18.0);
    desktop.write(canvas, "The tray icon shows the sky", (left + 26.0, top + 44.0), 13.0, palette::INK);
    for (index, (face, name)) in faces.into_iter().enumerate() {
        let spot = (left + 30.0 + (index % 4) as f32 * 78.0, top + 80.0 + (index / 4) as f32 * 108.0);
        canvas.stamp(&icon::picture(face, 48), spot.0 as i32, spot.1 as i32);
        let wide = desktop.measure(name, 10.0);
        desktop.write(canvas, name, (spot.0 + 24.0 - wide / 2.0, spot.1 + 74.0), 10.0, FAINT);
    }
}

pub fn menu() {
    let mut desktop = Desktop::new(WIDTH, HEIGHT, SCALE);
    desktop.windows.clear();
    let floor = desktop.floor();
    let mut picture: Picture = desktop.show(Weather::Storm, &vec![0; (WIDTH * floor) as usize]);
    let status = Status {
        headline: "Storm: kite is using 71% of the processor".into(),
        icon: Weather::Storm,
        ..Status::new(Settings::default())
    };
    let items = menu::build(&status, &Abilities { can_hide_from_sharing: true, starts_at_login: true });
    let weathers = items.iter().find_map(|item| match item {
        Item::Group { text: "Pick a weather", items } => Some(items.clone()),
        _ => None,
    });
    let weathers = weathers.expect("the menu offers weathers");
    let wide = desktop.measure(&status.headline, TEXT) + 36.0;
    let (left, top) = (WIDTH as f32 - wide - 24.0, floor as f32 - height(&items) - 14.0);
    let mut canvas = Canvas::new(&mut picture.pixels, WIDTH, HEIGHT);
    paint_faces(&desktop, &mut canvas);
    paint_menu(&desktop, &mut canvas, &items, (left, top), wide);
    let beside_parent = top + PADDING + ROW + LINE_ROW + ROW;
    paint_menu(&desktop, &mut canvas, &weathers, (left - 172.0, beside_parent - PADDING), 180.0);
    pointer(&mut picture, (left + 190.0, beside_parent + 18.0));
    save("menu.png", &picture);
}
