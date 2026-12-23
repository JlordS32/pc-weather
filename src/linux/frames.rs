use super::display::Display;
use pc_weather::ledges::Frame;
use x11rb::connection::Connection;
use x11rb::cookie::Cookie;
use x11rb::errors::ConnectionError;
use x11rb::protocol::xproto::{
    Atom, AtomEnum, ConnectionExt, GetGeometryReply, GetPropertyReply, TranslateCoordinatesReply, Window,
};
use x11rb::rust_connection::RustConnection;

const SMALLEST: (i32, i32) = (120, 60);
const EVERY_DESKTOP: u32 = u32::MAX;

type Asked<'a, Reply> = Cookie<'a, RustConnection, Reply>;

struct Question<'a> {
    window: Window,
    shape: Asked<'a, GetGeometryReply>,
    place: Asked<'a, TranslateCoordinatesReply>,
    kind: Asked<'a, GetPropertyReply>,
    state: Asked<'a, GetPropertyReply>,
    desktop: Asked<'a, GetPropertyReply>,
    frame: Asked<'a, GetPropertyReply>,
    shadow: Asked<'a, GetPropertyReply>,
}

pub fn front_to_back(display: &Display) -> Vec<Frame> {
    let root = display.root.root;
    let current = display.numbers(root, display.atoms._NET_CURRENT_DESKTOP).first().copied().unwrap_or(0);
    let windows = display.numbers(root, display.atoms._NET_CLIENT_LIST_STACKING);
    let asked: Vec<_> = windows.iter().rev().filter_map(|window| ask(display, *window).ok()).collect();
    display.link.flush().ok();
    asked.into_iter().filter_map(|question| answer(display, question, current)).collect()
}

fn ask(display: &Display, window: Window) -> Result<Question<'_>, ConnectionError> {
    let (link, atoms) = (&display.link, &display.atoms);
    let look_up = |property: Atom| link.get_property(false, window, property, AtomEnum::ANY, 0, 64);
    Ok(Question {
        window,
        shape: link.get_geometry(window)?,
        place: link.translate_coordinates(window, display.root.root, 0, 0)?,
        kind: look_up(atoms._NET_WM_WINDOW_TYPE)?,
        state: look_up(atoms._NET_WM_STATE)?,
        desktop: look_up(atoms._NET_WM_DESKTOP)?,
        frame: look_up(atoms._NET_FRAME_EXTENTS)?,
        shadow: look_up(atoms._GTK_FRAME_EXTENTS)?,
    })
}

fn answer(display: &Display, question: Question, current: u32) -> Option<Frame> {
    let atoms = &display.atoms;
    let numbers = |asked: Asked<GetPropertyReply>| -> Vec<u32> {
        asked.reply().ok().and_then(|reply| Some(reply.value32()?.collect())).unwrap_or_default()
    };
    let (shape, place) = (question.shape.reply(), question.place.reply());
    let (kind, state, desktop) = (numbers(question.kind), numbers(question.state), numbers(question.desktop));
    let (frame, shadow) = (sides(&numbers(question.frame)), sides(&numbers(question.shadow)));
    let (shape, place) = (shape.ok()?, place.ok()?);

    let is_furniture =
        kind.contains(&atoms._NET_WM_WINDOW_TYPE_DOCK) || kind.contains(&atoms._NET_WM_WINDOW_TYPE_DESKTOP);
    let is_elsewhere = desktop.first().is_some_and(|desktop| *desktop != current && *desktop != EVERY_DESKTOP);
    if is_furniture || is_elsewhere || state.contains(&atoms._NET_WM_STATE_HIDDEN) {
        return None;
    }
    let (left, top) = (place.dst_x as i32, place.dst_y as i32);
    let edge = |side: usize| frame[side] - shadow[side];
    let bounds = Frame {
        id: question.window as u64,
        left: left - edge(0),
        right: left + shape.width as i32 + edge(1),
        top: top - edge(2),
        bottom: top + shape.height as i32 + edge(3),
        is_fullscreen: state.contains(&atoms._NET_WM_STATE_FULLSCREEN),
    };
    let is_big = bounds.right - bounds.left >= SMALLEST.0 && bounds.bottom - bounds.top >= SMALLEST.1;
    is_big.then_some(bounds)
}

fn sides(numbers: &[u32]) -> [i32; 4] {
    match numbers {
        [left, right, top, bottom, ..] => [*left as i32, *right as i32, *top as i32, *bottom as i32],
        _ => [0; 4],
    }
}
