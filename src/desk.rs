use crate::canvas::Canvas;
use crate::culprit::Process;
use crate::director::Audience;
use crate::forecast::Readings;
use crate::ledges::Frame;
use crate::settings::Settings;
use std::time::Duration;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Screen {
    pub x: i32,
    pub y: i32,
    pub width: i32,
    pub height: i32,
    pub scale: f32,
}

impl Screen {
    pub fn is_same_place(&self, other: &Screen) -> bool {
        (self.x, self.y, self.width) == (other.x, other.y, other.width) && self.scale == other.scale
    }
}

pub trait Overlay {
    fn paint(&mut self, draw: &mut dyn FnMut(&mut Canvas));
    fn hide(&mut self);
    fn stay_on_top(&mut self);
    fn set_hidden_from_sharing(&mut self, is_hidden: bool);
}

pub trait Desk {
    type Overlay: Overlay;

    fn open_overlay(&mut self, screen: Screen) -> Option<Self::Overlay>;
    fn screens(&mut self) -> Vec<Screen>;
    fn front_to_back(&mut self) -> Vec<Frame>;
    fn cursor(&mut self) -> Option<(i32, i32)>;
    fn audience(&mut self) -> Audience;
    fn hour(&mut self) -> u32;
    fn read(&mut self, seconds: f32) -> Readings;
    fn processes(&mut self) -> Vec<Process>;
    fn save(&mut self, settings: &Settings);
    fn wait(&mut self, rest: Duration);
}
