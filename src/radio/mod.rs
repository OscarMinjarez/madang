//! Wi-Fi and Bluetooth: what is near, and how to connect to it. Each one works apart, because connecting
//! takes a while.
#[cfg(target_os = "linux")]
mod bluetooth;
#[cfg(target_os = "linux")]
mod command;
#[cfg(target_os = "linux")]
mod wifi;
mod worker;

pub use worker::Radio;

use std::hash::{DefaultHasher, Hash, Hasher};

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Kind {
    Wifi,
    Bluetooth,
}

impl Kind {
    pub const ALL: [Kind; 2] = [Kind::Wifi, Kind::Bluetooth];
}

/// How it is now.
#[derive(Clone, PartialEq, Debug, Default)]
pub struct State {
    pub is_on: bool,
    /// The most useful ones first.
    pub entries: Vec<Entry>,
}

/// A network, or another device.
#[derive(Clone, PartialEq, Debug, Default)]
pub struct Entry {
    /// What the system calls it.
    pub id: String,
    pub name: String,
    /// From 0 to 100, if it is known.
    pub signal: Option<u8>,
    /// It asks for a password.
    pub is_secure: bool,
    /// It has already been used, and can be forgotten.
    pub is_known: bool,
    pub is_connected: bool,
}

impl Entry {
    /// It is still the same one when the list changes.
    pub fn key(&self) -> u64 {
        let mut hasher = DefaultHasher::new();
        self.id.hash(&mut hasher);
        hasher.finish()
    }

    pub fn needs_password(&self) -> bool {
        self.is_secure && !self.is_known
    }
}

/// What a radio says.
pub enum News {
    /// None: this device does not have it.
    State(Option<State>),
    /// What the other device has to be given, to know that it is the right one.
    #[cfg_attr(not(target_os = "linux"), allow(dead_code))]
    Code(String),
    Connected(String),
    /// The name of what it could not connect to.
    Failed(String),
}

/// The connected one, those already used, and then the nearest ones.
#[cfg(target_os = "linux")]
fn sort(entries: &mut [Entry]) {
    entries.sort_by(|a, b| {
        let rank = |entry: &Entry| (entry.is_connected, entry.is_known, entry.signal);
        rank(b).cmp(&rank(a)).then_with(|| a.name.to_lowercase().cmp(&b.name.to_lowercase()))
    });
}
