//! The device itself: the light of its screen, its volume and its battery. Apart, because some monitors take
//! a while to answer.
mod battery;
mod brightness;
mod power;
mod sound;

pub use power::Power;

use crate::event::Event;
use std::sync::mpsc::{channel, Receiver, RecvTimeoutError, Sender, SyncSender};
use std::thread;
use std::time::Duration;

const LOOK_EVERY: Duration = Duration::from_secs(30);
/// A dark screen could not be touched to turn it on again.
const DARKEST: u8 = 5;
/// How much is left of the light when it is dimmed.
const DIMMED: u8 = 4;

/// None: this device does not have it, or does not let it be known.
#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub struct Status {
    /// From 1 to 100.
    pub brightness: Option<u8>,
    /// From 0 to 100.
    pub volume: Option<u8>,
    pub battery: Option<Battery>,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Battery {
    pub percent: u8,
    pub is_charging: bool,
}

/// To ask the device for something.
pub struct Device {
    orders: Sender<Order>,
}

enum Order {
    /// Something may have changed.
    Look,
    Brightness(u8),
    Volume(u8),
    /// Less light, the screen off, and as it was before.
    Dim,
    Dark,
    Light,
    Turn(Power),
}

impl Device {
    pub fn start(events: SyncSender<Event>) -> Device {
        let (orders, received) = channel();
        thread::spawn(move || watch(&received, &events));
        Device { orders }
    }

    /// One that does nothing.
    #[cfg(test)]
    pub fn absent() -> Device {
        Device { orders: channel().0 }
    }

    pub fn look(&self) {
        let _ = self.orders.send(Order::Look);
    }

    /// Returns the one that it will have.
    pub fn set_brightness(&self, percent: u8) -> u8 {
        let percent = percent.clamp(DARKEST, 100);
        let _ = self.orders.send(Order::Brightness(percent));
        percent
    }

    pub fn set_volume(&self, percent: u8) {
        let _ = self.orders.send(Order::Volume(percent));
    }

    pub fn turn(&self, power: Power) {
        let _ = self.orders.send(Order::Turn(power));
    }

    pub fn dim(&self) {
        let _ = self.orders.send(Order::Dim);
    }

    pub fn dark(&self) {
        let _ = self.orders.send(Order::Dark);
    }

    pub fn light(&self) {
        let _ = self.orders.send(Order::Light);
    }
}

/// It can still be read, and never has more light than before.
fn dimmed(percent: u8) -> u8 {
    (percent / DIMMED).max(DARKEST).min(percent)
}

fn watch(orders: &Receiver<Order>, events: &SyncSender<Event>) {
    let mut last = None;
    // the one it had before being dimmed or turned off
    let mut before = None;
    loop {
        let status = Status {
            brightness: before.or_else(brightness::get),
            volume: sound::get(),
            battery: battery::get(),
        };
        if last != Some(status) {
            last = Some(status);
            if events.send(Event::Device(status)).is_err() {
                return;
            }
        }
        match orders.recv_timeout(LOOK_EVERY) {
            Ok(order) => {
                // a finger asks for many levels: only the last one matters
                let mut wanted = None;
                let mut volume = None;
                for order in std::iter::once(order).chain(orders.try_iter()) {
                    match order {
                        Order::Look => {}
                        Order::Brightness(percent) => wanted = Some(percent),
                        Order::Volume(percent) => volume = Some(percent),
                        Order::Turn(power) => {
                            if !power::ask(power) && events.send(Event::Refused).is_err() {
                                return;
                            }
                        }
                        Order::Dim => {
                            before = before.or_else(brightness::get);
                            wanted = before.map(dimmed);
                        }
                        Order::Dark => {
                            before = before.or_else(brightness::get);
                            wanted = Some(0);
                        }
                        Order::Light => wanted = before.take(),
                    }
                }
                wanted.into_iter().for_each(brightness::set);
                volume.into_iter().for_each(sound::set);
                last = None;
            }
            Err(RecvTimeoutError::Timeout) => {}
            Err(RecvTimeoutError::Disconnected) => return,
        }
    }
}

#[test]
fn dimmer() {
    assert_eq!([100, 45, 12, 3].map(dimmed), [25, 11, 5, 3]);
}
