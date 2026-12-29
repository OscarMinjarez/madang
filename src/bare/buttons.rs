//! The buttons on the side of a device. Those of a keyboard or of headphones that do the same also count.
use super::input::{ask, paths, read, EV_KEY};
use crate::event::{Button, Event};
use std::collections::HashSet;
use std::fs::File;
use std::os::unix::fs::MetadataExt;
use std::path::PathBuf;
use std::sync::mpsc::SyncSender;
use std::thread;
use std::time::Duration;

const BUTTONS: [(u16, Button); 3] =
    [(114, Button::VolumeDown), (115, Button::VolumeUp), (116, Button::Power)];
/// Which keys it has, a bit for each one.
const KEYS_REQUEST: u8 = 0x20 + EV_KEY as u8;
const KEYS_BYTES: usize = 0x300 / 8;
/// Headphones and keyboards come and go.
const LOOK_AGAIN: Duration = Duration::from_secs(3);

const RELEASED: i32 = 0;
const PRESSED: i32 = 1;

/// Its name and its number: another device can get the same name later.
type Identity = (PathBuf, u64);

pub fn listen(events: SyncSender<Event>) {
    thread::spawn(move || {
        let mut seen = HashSet::new();
        loop {
            let now: HashSet<Identity> = paths().into_iter().filter_map(identify).collect();
            for (path, _) in now.difference(&seen) {
                if let Some(file) = File::open(path).ok().filter(has_buttons) {
                    listen_to(file, events.clone());
                }
            }
            seen = now;
            thread::sleep(LOOK_AGAIN);
        }
    });
}

fn identify(path: PathBuf) -> Option<Identity> {
    let number = path.metadata().ok()?.ino();
    Some((path, number))
}

fn has_buttons(file: &File) -> bool {
    let mut keys = [0u8; KEYS_BYTES];
    ask(file, KEYS_REQUEST, &mut keys);
    BUTTONS.iter().any(|(code, _)| keys[usize::from(code / 8)] >> (code % 8) & 1 != 0)
}

/// While it is there. A key that is held repeats itself, and that does not count.
fn listen_to(file: File, events: SyncSender<Event>) {
    thread::spawn(move || {
        read(&file, |event| {
            let button = BUTTONS.iter().find(|(code, _)| event.kind == EV_KEY && event.code == *code);
            if let (Some(&(_, button)), RELEASED | PRESSED) = (button, event.value) {
                events.send(Event::Button(button, event.value == PRESSED)).ok()?;
            }
            Some(())
        });
    });
}
