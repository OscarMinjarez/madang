//! The side of the screen: gives its image to whoever looks at it, and takes their touches as its own.
use super::channel::{prepare, write_size, write_update, Request};
use super::Shared;
use crate::bare::Glass;
use crate::event::Event;
use ratatui::crossterm::event::{Event as Input, KeyModifiers, MouseButton, MouseEvent, MouseEventKind};
use std::io::{self, BufReader};
use std::os::unix::net::{UnixListener, UnixStream};
use std::sync::mpsc::SyncSender;
use std::sync::Arc;
use std::thread;

/// What each viewer needs.
#[derive(Clone)]
struct Host {
    shared: Arc<Shared>,
    glass: Glass,
    events: SyncSender<Event>,
}

/// Each viewer has its own thread: a slow one does not make the screen wait.
pub fn open(shared: Arc<Shared>, glass: Glass, events: SyncSender<Event>) -> io::Result<()> {
    let listener = UnixListener::bind(prepare()?)?;
    let host = Host { shared, glass, events };
    thread::spawn(move || {
        for viewer in listener.incoming().flatten() {
            let host = host.clone();
            thread::spawn(move || host.attend(&viewer));
        }
    });
    Ok(())
}

impl Host {
    fn attend(&self, viewer: &UnixStream) {
        let id = self.shared.add_viewer();
        let mut held = None;
        // it always ends like this: when the viewer leaves
        let _ = self.answer(viewer, id, &mut held);
        self.shared.remove_viewer(id);
        if let Some(place) = held {
            self.send(MouseEventKind::Up(MouseButton::Left), place);
        }
    }

    /// held: where its finger is, if it is on the screen.
    fn answer(&self, mut viewer: &UnixStream, id: u64, held: &mut Option<(u16, u16)>) -> io::Result<()> {
        let mut requests = BufReader::new(viewer);
        write_size(self.shared.size(), &mut viewer)?;
        loop {
            match Request::read(&mut requests)? {
                Request::Next => write_update(&self.shared.take(id), &mut viewer)?,
                Request::Touch(kind, (x, y)) => {
                    let place = self.glass.cell_at(usize::from(x), usize::from(y));
                    match kind {
                        MouseEventKind::Down(_) => *held = Some(place),
                        // still in the same cell
                        MouseEventKind::Drag(_) if held.replace(place) == Some(place) => continue,
                        MouseEventKind::Up(_) => *held = None,
                        _ => {}
                    }
                    self.send(kind, place);
                }
            }
        }
    }

    fn send(&self, kind: MouseEventKind, (column, row): (u16, u16)) {
        let mouse = MouseEvent { kind, column, row, modifiers: KeyModifiers::NONE };
        let _ = self.events.send(Event::Input(Input::Mouse(mouse)));
    }
}
