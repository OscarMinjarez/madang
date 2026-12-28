//! What the programs have said while the person was not looking at them.
use crate::program::Id;
use ratatui::style::Color;
use std::time::Instant;

const MOST: usize = 50;

pub struct Notification {
    pub id: usize,
    /// None if it is no longer open.
    pub program: Option<Id>,
    pub name: String,
    pub icon: &'static str,
    pub color: Color,
    pub text: String,
    pub at: Instant,
    is_seen: bool,
}

/// Who says it.
pub struct Source {
    pub program: Option<Id>,
    pub name: String,
    pub icon: &'static str,
    pub color: Color,
}

#[derive(Default)]
pub struct Notifications {
    /// The latest one first.
    list: Vec<Notification>,
    next_id: usize,
}

impl Notifications {
    pub fn list(&self) -> &[Notification] {
        &self.list
    }

    /// The same one again only becomes the latest one.
    pub fn add(&mut self, source: Source, text: String) {
        self.list.retain(|other| (&other.name, &other.text) != (&source.name, &text));
        let Source { program, name, icon, color } = source;
        let id = self.next_id;
        self.next_id += 1;
        let notification =
            Notification { id, program, name, icon, color, text, at: Instant::now(), is_seen: false };
        self.list.insert(0, notification);
        self.list.truncate(MOST);
    }

    pub fn unseen(&self) -> usize {
        self.list.iter().filter(|notification| !notification.is_seen).count()
    }

    pub fn see_all(&mut self) {
        self.list.iter_mut().for_each(|notification| notification.is_seen = true);
    }

    pub fn remove(&mut self, id: usize) -> Option<Notification> {
        let i = self.list.iter().position(|notification| notification.id == id)?;
        Some(self.list.remove(i))
    }

    pub fn clear(&mut self) {
        self.list.clear();
    }

    /// Whoever looks at the program already knows.
    pub fn remove_from(&mut self, program: Id) {
        self.list.retain(|notification| notification.program != Some(program));
    }

    /// It can no longer be opened.
    pub fn program_closed(&mut self, program: Id) {
        for notification in self.list.iter_mut().filter(|other| other.program == Some(program)) {
            notification.program = None;
        }
    }
}

#[test]
fn a_repeated_one_is_only_one() {
    let mut all = Notifications::default();
    let source = |name: &str| Source { program: Some(1), name: name.into(), icon: "", color: Color::Reset };
    all.add(source("a"), "one".into());
    all.add(source("a"), "two".into());
    all.see_all();
    all.add(source("a"), "one".into());
    assert_eq!((all.list().len(), all.unseen(), all.list()[0].text.as_str()), (2, 1, "one"));
    all.remove_from(1);
    assert!(all.list().is_empty());
}
