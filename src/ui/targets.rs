//! What can be touched, and where it is.
use crate::keyboard::Key;
use crate::program::Id;
use crate::shell::Setting;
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
    Brightness,
    Change(Setting),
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

    /// The last one added is above.
    pub fn at(&self, place: Position) -> Option<Target> {
        self.places.iter().rev().find(|(rect, _)| rect.contains(place)).map(|(_, target)| *target)
    }

    pub fn place_of(&self, target: Target) -> Option<Rect> {
        self.places.iter().rev().find(|(_, other)| *other == target).map(|(rect, _)| *rect)
    }
}
