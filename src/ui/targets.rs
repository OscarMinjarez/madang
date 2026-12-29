//! What can be touched, and where it is.
use crate::device::Power;
use crate::keyboard::Key;
use crate::program::Id;
use crate::radio::Kind;
use crate::shell::{Level, Setting};
use ratatui::layout::{Position, Rect};

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Target {
    Back,
    Home,
    Recents,
    Settings,
    /// An app of the catalog.
    Launch(usize),
    Exit,
    /// A program that is open.
    Show(Id),
    Close(Id),
    /// The upper bar, that brings the panel.
    Panel,
    /// The panel, where there is nothing else.
    PanelBody,
    /// What is under the panel.
    Outside,
    /// The bar where it is chosen.
    Slider(Level),
    Change(Setting),
    Turn(Power),
    /// Turns a radio on and off.
    Switch(Kind),
    /// Something that a radio has near: its key.
    Entry(Kind, u64),
    /// Its ✕.
    Forget(Kind, u64),
    /// Where a password is written.
    Field,
    /// Whether that password can be read.
    See,
    Accept,
    Notification(usize),
    /// The ✕ of a notification.
    Dismiss(usize),
    ClearNotifications,
    /// One of the keyboard on the screen.
    Key(Key),
}

#[derive(Default)]
pub struct Targets {
    places: Vec<(Rect, Target)>,
}

impl Targets {
    pub fn add(&mut self, place: Rect, target: Target) {
        self.places.push((place, target));
    }

    /// Those of something that is above.
    pub fn append(&mut self, other: Targets) {
        self.places.extend(other.places);
    }

    /// Those of something that has been moved these rows, where it can be seen.
    pub fn moved(self, rows: i32, clip: Rect) -> Targets {
        let move_one = |(place, target): (Rect, Target)| {
            let edge =
                |row: u16| (i32::from(row) + rows).clamp(clip.top().into(), clip.bottom().into()) as u16;
            let (top, bottom) = (edge(place.top()), edge(place.bottom()));
            let place = Rect { y: top, height: bottom - top, ..place }.intersection(clip);
            (!place.is_empty()).then_some((place, target))
        };
        Targets { places: self.places.into_iter().filter_map(move_one).collect() }
    }

    /// The last one added is above.
    pub fn at(&self, place: Position) -> Option<Target> {
        self.places.iter().rev().find(|(rect, _)| rect.contains(place)).map(|(_, target)| *target)
    }

    pub fn place_of(&self, target: Target) -> Option<Rect> {
        self.places.iter().rev().find(|(_, other)| *other == target).map(|(rect, _)| *rect)
    }
}
