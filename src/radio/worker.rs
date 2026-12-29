//! Attends to a radio, one order after another.
use super::{Entry, Kind, News, State};
use crate::event::Event;
use std::sync::mpsc::{channel, Receiver, RecvTimeoutError, Sender, SyncSender};
use std::thread;
use std::time::Duration;

/// While somebody is choosing, and the rest of the time.
const LOOK_EVERY: Duration = Duration::from_secs(3);
const REST: Duration = Duration::from_secs(60);

/// To ask a radio for something.
pub struct Radio {
    orders: Sender<Order>,
}

enum Order {
    /// Whether somebody is looking at what is near.
    Look(bool),
    Turn(bool),
    Connect(Entry, Option<String>),
    Disconnect(Entry),
    Forget(Entry),
}

/// What each system does in its own way.
pub trait Driver {
    /// None: there is no such radio.
    fn state(&mut self) -> Option<State>;

    /// Looks for what is near.
    fn search(&mut self);

    fn turn(&mut self, is_on: bool);

    /// say: for what has to be known in the meantime. Returns whether it is connected.
    fn connect(&mut self, entry: &Entry, password: Option<&str>, say: &mut dyn FnMut(News)) -> bool;

    fn disconnect(&mut self, entry: &Entry);

    fn forget(&mut self, entry: &Entry);
}

impl Radio {
    pub fn start(kind: Kind, events: SyncSender<Event>) -> Radio {
        let (orders, received) = channel();
        if let Some(driver) = driver(kind) {
            thread::spawn(move || attend(kind, driver, &received, &events));
        }
        Radio { orders }
    }

    fn ask(&self, order: Order) {
        // without a radio nobody listens
        let _ = self.orders.send(order);
    }

    pub fn look(&self, is_looking: bool) {
        self.ask(Order::Look(is_looking));
    }

    pub fn turn(&self, is_on: bool) {
        self.ask(Order::Turn(is_on));
    }

    pub fn connect(&self, entry: Entry, password: Option<String>) {
        self.ask(Order::Connect(entry, password));
    }

    pub fn disconnect(&self, entry: Entry) {
        self.ask(Order::Disconnect(entry));
    }

    pub fn forget(&self, entry: Entry) {
        self.ask(Order::Forget(entry));
    }
}

#[cfg(target_os = "linux")]
fn driver(kind: Kind) -> Option<Box<dyn Driver + Send>> {
    // a test does not touch the radios of anybody
    if cfg!(test) {
        return None;
    }
    match kind {
        Kind::Wifi => super::wifi::NetworkManager::find().map(|driver| Box::new(driver) as _),
        Kind::Bluetooth => super::bluetooth::Bluez::find().map(|driver| Box::new(driver) as _),
    }
}

/// Windows and macOS already have where to do it.
#[cfg(not(target_os = "linux"))]
fn driver(_: Kind) -> Option<Box<dyn Driver + Send>> {
    None
}

/// Until nobody listens.
fn attend(
    kind: Kind,
    mut driver: Box<dyn Driver + Send>,
    orders: &Receiver<Order>,
    events: &SyncSender<Event>,
) {
    let mut last = None;
    let mut is_looking = false;
    loop {
        if is_looking {
            driver.search();
        }
        let state = driver.state();
        if last.as_ref() != Some(&state) {
            last = Some(state.clone());
            if events.send(Event::Radio(kind, News::State(state))).is_err() {
                return;
            }
        }
        match orders.recv_timeout(if is_looking { LOOK_EVERY } else { REST }) {
            Ok(Order::Look(is_wanted)) => is_looking = is_wanted,
            Ok(Order::Turn(is_on)) => driver.turn(is_on),
            Ok(Order::Disconnect(entry)) => driver.disconnect(&entry),
            Ok(Order::Forget(entry)) => driver.forget(&entry),
            Ok(Order::Connect(entry, password)) => {
                let mut say = |news| drop(events.send(Event::Radio(kind, news)));
                let is_connected = driver.connect(&entry, password.as_deref(), &mut say);
                say(if is_connected { News::Connected(entry.name) } else { News::Failed(entry.name) });
            }
            Err(RecvTimeoutError::Timeout) => {}
            Err(RecvTimeoutError::Disconnected) => return,
        }
    }
}
