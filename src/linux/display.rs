use pc_weather::desk::Screen;
use std::error::Error;
use x11rb::connection::Connection;
use x11rb::protocol::randr::ConnectionExt as _;
use x11rb::protocol::xfixes::ConnectionExt as _;
use x11rb::protocol::xproto::{
    Atom, AtomEnum, ConnectionExt as _, GetGeometryReply, GetWindowAttributesReply, MapState, Screen as Root, Window,
    WindowClass,
};
use x11rb::resource_manager::new_from_default;
use x11rb::rust_connection::RustConnection;

x11rb::atom_manager! {
    pub Atoms: AtomsCookie {
        UTF8_STRING,
        _GTK_FRAME_EXTENTS,
        _NET_CLIENT_LIST_STACKING,
        _NET_CURRENT_DESKTOP,
        _NET_FRAME_EXTENTS,
        _NET_WM_BYPASS_COMPOSITOR,
        _NET_WM_DESKTOP,
        _NET_WM_NAME,
        _NET_WM_STATE,
        _NET_WM_STATE_FULLSCREEN,
        _NET_WM_STATE_HIDDEN,
        _NET_WM_WINDOW_TYPE,
        _NET_WM_WINDOW_TYPE_DESKTOP,
        _NET_WM_WINDOW_TYPE_DOCK,
        _NET_WM_WINDOW_TYPE_NOTIFICATION,
        _NET_WORKAREA,
    }
}

pub struct Display {
    pub link: RustConnection,
    pub root: Root,
    pub atoms: Atoms,
    compositor: Atom,
}

impl Display {
    pub fn open() -> Result<Self, Box<dyn Error>> {
        let (link, number) = x11rb::connect(None)?;
        let root = link.setup().roots[number].clone();
        let atoms = Atoms::new(&link)?.reply()?;
        let compositor = link.intern_atom(false, format!("_NET_WM_CM_S{number}").as_bytes())?.reply()?.atom;
        link.randr_query_version(1, 5)?.reply()?;
        link.xfixes_query_version(5, 0)?.reply()?;
        Ok(Self { link, root, atoms, compositor })
    }

    pub fn has_compositor(&self) -> bool {
        let owner = self.link.get_selection_owner(self.compositor).ok().and_then(|cookie| cookie.reply().ok());
        owner.is_some_and(|reply| reply.owner != x11rb::NONE)
    }

    pub fn is_locked(&self) -> bool {
        self.find_locker().unwrap_or(false)
    }

    fn find_locker(&self) -> Option<bool> {
        let screens = self.link.randr_get_monitors(self.root.root, true).ok()?.reply().ok()?.monitors;
        let windows = self.link.query_tree(self.root.root).ok()?.reply().ok()?.children;
        let asked: Vec<_> = windows
            .into_iter()
            .filter_map(|window| {
                Some((window, self.link.get_window_attributes(window).ok()?, self.link.get_geometry(window).ok()?))
            })
            .collect();
        let is_locker = |(window, look, shape): (Window, GetWindowAttributesReply, GetGeometryReply)| {
            let floats = look.override_redirect && look.map_state == MapState::VIEWABLE;
            let is_solid = look.class == WindowClass::INPUT_OUTPUT;
            let covers = screens.iter().any(|screen| {
                shape.x <= screen.x
                    && shape.y <= screen.y
                    && shape.x as i32 + shape.width as i32 >= screen.x as i32 + screen.width as i32
                    && shape.y as i32 + shape.height as i32 >= screen.y as i32 + screen.height as i32
            });
            floats && is_solid && covers && window != self.root.root
        };
        let answers = asked
            .into_iter()
            .filter_map(|(window, look, shape)| Some((window, look.reply().ok()?, shape.reply().ok()?)));
        Some(answers.into_iter().any(is_locker))
    }

    pub fn numbers(&self, window: Window, property: Atom) -> Vec<u32> {
        let cookie = self.link.get_property(false, window, property, AtomEnum::ANY, 0, 4096).ok();
        let reply = cookie.and_then(|cookie| cookie.reply().ok());
        reply.and_then(|reply| Some(reply.value32()?.collect())).unwrap_or_default()
    }

    pub fn cursor(&self) -> Option<(i32, i32)> {
        let reply = self.link.query_pointer(self.root.root).ok()?.reply().ok()?;
        reply.same_screen.then_some((reply.root_x as i32, reply.root_y as i32))
    }

    pub fn screens(&self) -> Vec<Screen> {
        let reply = self.link.randr_get_monitors(self.root.root, true).ok().and_then(|cookie| cookie.reply().ok());
        let mut monitors = reply.map(|reply| reply.monitors).unwrap_or_default();
        let work = self.work_area();
        let scale = self.scale();
        let place = |spot: (i32, i32, i32, i32)| free_part(spot, work, scale);
        monitors.sort_by_key(|monitor| !monitor.primary);
        monitors
            .iter()
            .filter_map(|spot| place((spot.x as i32, spot.y as i32, spot.width as i32, spot.height as i32)))
            .collect()
    }

    fn work_area(&self) -> Option<(i32, i32, i32, i32)> {
        let desktop = self.numbers(self.root.root, self.atoms._NET_CURRENT_DESKTOP).first().copied().unwrap_or(0);
        let areas = self.numbers(self.root.root, self.atoms._NET_WORKAREA);
        let area = areas.get(desktop as usize * 4..)?.first_chunk::<4>()?;
        Some(area.map(|side| side as i32).into())
    }

    fn scale(&self) -> f32 {
        let resources = new_from_default(&self.link).ok();
        let dpi = resources.and_then(|all| all.get_value::<f32>("Xft.dpi", "Xft.Dpi").ok().flatten());
        dpi.map_or(1.0, |dpi| (dpi / 96.0).clamp(1.0, 4.0))
    }
}

fn free_part(
    (x, y, width, height): (i32, i32, i32, i32),
    work: Option<(i32, i32, i32, i32)>,
    scale: f32,
) -> Option<Screen> {
    let (mut left, mut top, mut right, mut bottom) = (x, y, x + width, y + height - 1);
    if let Some((work_x, work_y, work_width, work_height)) = work {
        left = left.max(work_x);
        top = top.max(work_y);
        right = right.min(work_x + work_width);
        bottom = bottom.min(work_y + work_height);
    }
    (right > left && bottom > top).then(|| Screen { x: left, y: top, width: right - left, height: bottom - top, scale })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn panels_are_left_free_and_a_pixel_is_spared() {
        let monitor = (1920, 0, 1920, 1080);
        let whole = free_part(monitor, None, 1.0).unwrap();
        assert_eq!((whole.x, whole.y, whole.width, whole.height), (1920, 0, 1920, 1079));
        let below_panel = free_part(monitor, Some((0, 30, 3840, 1050)), 1.0).unwrap();
        assert_eq!((below_panel.y, below_panel.height), (30, 1049));
        assert_eq!(free_part(monitor, Some((0, 0, 1000, 1000)), 1.0), None);
    }
}
