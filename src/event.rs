//! Everything that can happen, in one queue.
use crate::device::Status;
use crate::program::Id;
use crate::radio::{Kind, News};
use ratatui::crossterm::event::{self, Event as Input};
use std::sync::mpsc::{sync_channel, Receiver, SyncSender};
use std::thread;

/// A program that writes faster than it can be drawn has to wait.
const WAITING: usize = 64;

pub enum Event {
    /// From the person: keys, touches, or another size.
    Input(Input),
    /// In which row a finger is, more exactly than by its cell. None: it is not there any more.
    #[cfg_attr(not(target_os = "linux"), allow(dead_code))]
    Finger(Option<f32>),
    /// What a program has written.
    Output(Id, Vec<u8>),
    /// How the device is now.
    Device(Status),
    /// The system does not let it be turned off.
    Refused,
    /// Wi-Fi or Bluetooth.
    Radio(Kind, News),
    /// One of the side of the device, and whether it is pressed or released.
    #[cfg_attr(not(target_os = "linux"), allow(dead_code))]
    Button(Button, bool),
}

#[derive(Clone, Copy, PartialEq, Debug)]
#[cfg_attr(not(target_os = "linux"), allow(dead_code))]
pub enum Button {
    Power,
    VolumeUp,
    VolumeDown,
}

pub fn queue() -> (SyncSender<Event>, Receiver<Event>) {
    sync_channel(WAITING)
}

pub fn listen_to_person(events: SyncSender<Event>) {
    thread::spawn(move || {
        while let Ok(input) = event::read() {
            if events.send(Event::Input(input)).is_err() {
                break;
            }
        }
    });
}
