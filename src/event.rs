//! Everything that can happen, in one queue.
use crate::device::Status;
use crate::program::Id;
use ratatui::crossterm::event::{self, Event as Input};
use std::sync::mpsc::{sync_channel, Receiver, SyncSender};
use std::thread;

/// A program that writes faster than it can be drawn has to wait.
const WAITING: usize = 64;

pub enum Event {
    /// From the person: keys, touches, or another size.
    Input(Input),
    /// What a program has written.
    Output(Id, Vec<u8>),
    /// How the device is now.
    Device(Status),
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
