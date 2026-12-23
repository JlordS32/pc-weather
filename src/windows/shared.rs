use pc_weather::forecast::Weather;
use pc_weather::order::Order;
use pc_weather::settings::Settings;
use std::sync::Mutex;

#[derive(Clone, PartialEq)]
pub struct Status {
    pub headline: String,
    pub icon: Weather,
    pub chosen: Option<Weather>,
    pub is_paused: bool,
    pub settings: Settings,
}

pub struct Shared {
    status: Mutex<Status>,
    orders: Mutex<Vec<Order>>,
}

impl Shared {
    pub fn new(settings: Settings, first: Option<Order>) -> Self {
        let status =
            Status { headline: "PC Weather".into(), icon: Weather::Sun, chosen: None, is_paused: false, settings };
        Self { status: Mutex::new(status), orders: Mutex::new(first.into_iter().collect()) }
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
