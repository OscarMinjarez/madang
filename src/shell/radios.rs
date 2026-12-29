//! Wi-Fi and Bluetooth, as the person uses them.
use super::{Shell, View};
use crate::event::Event;
use crate::lang::{fill, tr};
use crate::radio::{Entry, Kind, News, Radio, State};
use crate::ui::Target;
use ratatui::crossterm::event::KeyCode;
use std::sync::mpsc::SyncSender;

/// The longest that a Wi-Fi password can be.
const LONGEST_PASSWORD: usize = 63;

pub struct Radios {
    wifi: Slot,
    bluetooth: Slot,
    /// The one that is being looked at.
    looking: Option<Kind>,
    pub password: Option<Password>,
}

struct Slot {
    radio: Radio,
    /// None: this device does not have it.
    state: Option<State>,
    connecting: Option<Connecting>,
}

/// What is being connected.
pub struct Connecting {
    pub key: u64,
    /// To be written on the other device.
    pub code: Option<String>,
}

/// A password that is being written.
pub struct Password {
    pub entry: Entry,
    pub text: String,
    pub is_seen: bool,
}

impl Radios {
    pub fn start(events: &SyncSender<Event>) -> Radios {
        let slot = |kind| Slot { radio: Radio::start(kind, events.clone()), state: None, connecting: None };
        Radios { wifi: slot(Kind::Wifi), bluetooth: slot(Kind::Bluetooth), looking: None, password: None }
    }

    fn slot(&self, kind: Kind) -> &Slot {
        match kind {
            Kind::Wifi => &self.wifi,
            Kind::Bluetooth => &self.bluetooth,
        }
    }

    fn slot_mut(&mut self, kind: Kind) -> &mut Slot {
        match kind {
            Kind::Wifi => &mut self.wifi,
            Kind::Bluetooth => &mut self.bluetooth,
        }
    }

    pub fn state(&self, kind: Kind) -> Option<&State> {
        self.slot(kind).state.as_ref()
    }

    pub fn entries(&self, kind: Kind) -> &[Entry] {
        self.state(kind).map_or(&[], |state| &state.entries)
    }

    pub fn connecting(&self, kind: Kind) -> Option<&Connecting> {
        self.slot(kind).connecting.as_ref()
    }

    fn entry(&self, kind: Kind, key: u64) -> Option<Entry> {
        self.entries(kind).iter().find(|entry| entry.key() == key).cloned()
    }

    fn connect(&mut self, kind: Kind, entry: Entry, password: Option<String>) {
        let slot = self.slot_mut(kind);
        slot.connecting = Some(Connecting { key: entry.key(), code: None });
        slot.radio.connect(entry, password);
    }
}

impl Shell {
    pub(super) fn hear_radio(&mut self, kind: Kind, news: News) {
        let slot = self.radios.slot_mut(kind);
        match news {
            News::State(state) => {
                slot.state = state;
                self.selected = self.selected.min(self.card_count().saturating_sub(1));
            }
            News::Code(code) => slot.connecting.iter_mut().for_each(|it| it.code = Some(code.clone())),
            News::Connected(name) => {
                slot.connecting = None;
                self.say(fill("connected to", &[&name]));
            }
            News::Failed(name) => {
                slot.connecting = None;
                self.say(fill("could not connect", &[&name]));
            }
        }
    }

    /// Looking for what is near spends battery: only while it is seen.
    pub(super) fn look_at_radio(&mut self) {
        let wanted = match self.view() {
            View::Radio(kind) if !self.is_asleep() => Some(kind),
            _ => None,
        };
        if wanted != self.radios.looking {
            let before = std::mem::replace(&mut self.radios.looking, wanted);
            before.into_iter().for_each(|kind| self.radios.slot(kind).radio.look(false));
            wanted.into_iter().for_each(|kind| self.radios.slot(kind).radio.look(true));
        }
    }

    pub(super) fn switch_radio(&mut self, kind: Kind) {
        let slot = self.radios.slot_mut(kind);
        if let Some(state) = &mut slot.state {
            // it is seen before the radio answers
            state.is_on = !state.is_on;
            slot.radio.turn(state.is_on);
        }
    }

    pub(super) fn touch_entry(&mut self, kind: Kind, key: u64) {
        let Some(entry) = self.radios.entry(kind, key) else { return };
        if entry.is_connected {
            if self.confirm(Target::Entry(kind, key), "confirm disconnect", &entry.name) {
                self.radios.slot(kind).radio.disconnect(entry);
            }
        } else if self.radios.connecting(kind).is_some() {
            // one at a time
        } else if entry.needs_password() {
            self.radios.password = Some(Password { entry, text: String::new(), is_seen: false });
            self.go(View::Password);
            self.keyboard.is_open = !self.has_real_keys;
        } else {
            self.radios.connect(kind, entry, None);
        }
    }

    pub(super) fn forget_entry(&mut self, kind: Kind, key: u64) {
        let Some(entry) = self.radios.entry(kind, key) else { return };
        if self.confirm(Target::Forget(kind, key), "confirm forget", &entry.name) {
            self.radios.slot(kind).radio.forget(entry);
        }
    }

    pub(super) fn press_in_password(&mut self, code: KeyCode) {
        match code {
            KeyCode::Enter => self.accept_password(),
            KeyCode::Esc => self.activate(Target::Back),
            KeyCode::Char(letter) => self.write_password(&letter.to_string()),
            KeyCode::Backspace => {
                self.radios.password.as_mut().and_then(|password| password.text.pop());
            }
            _ => {}
        }
    }

    pub(super) fn write_password(&mut self, text: &str) {
        if let Some(password) = &mut self.radios.password {
            let room = LONGEST_PASSWORD.saturating_sub(password.text.chars().count());
            password.text.extend(text.chars().filter(|letter| !letter.is_control()).take(room));
        }
    }

    pub(super) fn show_password(&mut self) {
        self.radios.password.iter_mut().for_each(|password| password.is_seen = !password.is_seen);
    }

    pub(super) fn accept_password(&mut self) {
        let Some(password) = self.radios.password.take_if(|password| !password.text.is_empty()) else {
            return self.say(tr("write password").into());
        };
        self.radios.connect(Kind::Wifi, password.entry, Some(password.text));
        self.keyboard.close();
        self.activate(Target::Back);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::Settings;
    use crate::device::Device;
    use crate::event::queue;
    use ratatui::layout::Rect;

    fn shell() -> Shell {
        let mut shell =
            Shell::new(vec![], Settings::default(), Rect::new(0, 0, 100, 40), queue().0, Device::absent());
        let entry = |name: &str, is_secure, is_connected| Entry {
            id: name.into(),
            name: name.into(),
            is_secure,
            is_connected,
            is_known: is_connected,
            ..Entry::default()
        };
        let entries =
            vec![entry("Home", true, true), entry("Shop", true, false), entry("Free", false, false)];
        shell.hear_radio(Kind::Wifi, News::State(Some(State { is_on: true, entries })));
        shell.go(View::Radio(Kind::Wifi));
        shell
    }

    fn touch(shell: &mut Shell, i: usize) {
        let key = shell.radios.entries(Kind::Wifi)[i].key();
        shell.activate(Target::Entry(Kind::Wifi, key));
    }

    #[test]
    fn a_password() {
        let mut shell = shell();
        touch(&mut shell, 1);
        assert!(shell.view() == View::Password && shell.is_keyboard_seen());
        shell.activate(Target::Accept);
        assert_eq!(shell.view(), View::Password); // it is empty
        "secret€\n".chars().for_each(|letter| shell.press_in_password(KeyCode::Char(letter)));
        shell.press_in_password(KeyCode::Backspace);
        assert_eq!(shell.radios.password.as_ref().unwrap().text, "secret");
        shell.press_in_password(KeyCode::Enter);
        assert!(shell.view() == View::Radio(Kind::Wifi) && shell.radios.password.is_none());
        assert!(shell.radios.connecting(Kind::Wifi).is_some());
        shell.hear_radio(Kind::Wifi, News::Failed("Shop".into()));
        assert!(shell.radios.connecting(Kind::Wifi).is_none() && shell.notice().unwrap().contains("Shop"));
    }

    #[test]
    fn leaving_forgets_what_was_written() {
        let mut shell = shell();
        touch(&mut shell, 1);
        shell.write_password("secret");
        shell.activate(Target::Home);
        assert!(shell.radios.password.is_none() && !shell.keyboard.is_open);
    }

    #[test]
    fn disconnecting_is_asked_twice() {
        let mut shell = shell();
        touch(&mut shell, 0);
        assert!(shell.notice().is_some_and(|notice| notice.contains("Home")));
        touch(&mut shell, 2);
        assert!(shell.radios.connecting(Kind::Wifi).is_some() && shell.view() == View::Radio(Kind::Wifi));
    }
}
