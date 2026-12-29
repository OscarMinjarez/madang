//! Where the person is, and where they come from.
use crate::program::Id;
use crate::radio::Kind;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum View {
    Home,
    Recents,
    Settings,
    /// What a radio has near.
    Radio(Kind),
    /// Where that of a network is written.
    Password,
    /// Whether to turn the device off.
    Power,
    Program(Id),
}

pub struct Navigation {
    current: View,
    before: Vec<View>,
    /// The programs, the last one used first.
    recent: Vec<Id>,
}

impl Navigation {
    pub fn new() -> Navigation {
        Navigation { current: View::Home, before: vec![], recent: vec![] }
    }

    pub fn current(&self) -> View {
        self.current
    }

    pub fn recent(&self) -> &[Id] {
        &self.recent
    }

    pub fn go(&mut self, view: View) {
        if view == self.current {
            return;
        }
        // these are only a way to other places
        if !matches!(self.current, View::Recents | View::Password | View::Power) {
            self.before.push(self.current);
        }
        if view == View::Home {
            self.before.clear();
        }
        self.enter(view);
    }

    pub fn back(&mut self) {
        let view = self.before.pop().unwrap_or(View::Home);
        self.enter(view);
    }

    /// A program that is no longer there.
    pub fn forget(&mut self, id: Id) {
        self.recent.retain(|&other| other != id);
        self.before.retain(|&view| view != View::Program(id));
        self.before.dedup();
        if self.current == View::Program(id) {
            self.back();
        }
    }

    fn enter(&mut self, view: View) {
        self.current = view;
        if let View::Program(id) = view {
            self.recent.retain(|&other| other != id);
            self.recent.insert(0, id);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn with(views: &[View]) -> Navigation {
        let mut navigation = Navigation::new();
        views.iter().for_each(|&view| navigation.go(view));
        navigation
    }

    #[test]
    fn going_back() {
        let mut navigation = with(&[View::Program(1), View::Recents, View::Program(2)]);
        assert_eq!(navigation.recent(), [2, 1]);
        navigation.back();
        assert_eq!(navigation.current(), View::Program(1));
        navigation.back();
        navigation.back();
        assert_eq!(navigation.current(), View::Home);
    }

    #[test]
    fn home_is_the_beginning() {
        let mut navigation = with(&[View::Program(1), View::Home, View::Recents]);
        navigation.back();
        assert_eq!(navigation.current(), View::Home);
    }

    #[test]
    fn closing() {
        let mut navigation = with(&[View::Program(1), View::Program(2), View::Program(1)]);
        navigation.forget(1);
        assert_eq!((navigation.current(), navigation.recent()), (View::Program(2), &[2][..]));
        navigation.forget(2);
        assert_eq!(navigation.current(), View::Home);
    }
}
