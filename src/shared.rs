use crate::forecast::Weather;
use crate::order::Order;
use crate::settings::Settings;
use std::sync::Mutex;

#[derive(Clone, Debug, PartialEq)]
pub struct Status {
    pub headline: String,
    pub icon: Weather,
    pub is_night: bool,
    pub chosen: Option<Weather>,
    pub is_paused: bool,
    pub settings: Settings,
}

impl Status {
    pub fn new(settings: Settings) -> Self {
        Self {
            headline: "PC Weather".into(),
            icon: Weather::Sun,
            is_night: false,
            chosen: None,
            is_paused: false,
            settings,
        }
    }
}

pub struct Shared {
    status: Mutex<Status>,
    orders: Mutex<Vec<Order>>,
}

impl Shared {
    pub fn new(settings: Settings, first: Option<Order>) -> Self {
        Self { status: Mutex::new(Status::new(settings)), orders: Mutex::new(first.into_iter().collect()) }
    }

    pub fn status(&self) -> Status {
        self.status.lock().unwrap().clone()
    }

    pub fn publish(&self, status: Status) {
        *self.status.lock().unwrap() = status;
    }

    pub fn give(&self, order: Order) {
        self.orders.lock().unwrap().push(order);
    }

    pub fn take_orders(&self) -> Vec<Order> {
        std::mem::take(&mut self.orders.lock().unwrap())
    }
}
