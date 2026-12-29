//! Bluetooth with BlueZ, that of Linux.
use super::command::{follow, output, plain};
use super::worker::Driver;
use super::{sort, Entry, News, State};
use std::process::{Child, Stdio};

const PROGRAM: &str = "bluetoothctl";
/// Seconds of each search.
const SEARCH_TIME: &str = "10";
/// Seconds that the person has to accept it on the other device.
const PATIENCE: &str = "40";
/// What this device can do when it is asked for a code: only show it.
const ABILITY: &str = "DisplayOnly";

pub struct Bluez {
    search: Option<Child>,
}

impl Bluez {
    pub fn find() -> Option<Bluez> {
        output(PROGRAM, &["--version"]).map(|_| Bluez { search: None })
    }

    fn is(&self, entry: &Entry, what: &str) -> bool {
        output(PROGRAM, &["info", &entry.id]).is_some_and(|info| has(&info, what))
    }
}

impl Driver for Bluez {
    fn state(&mut self) -> Option<State> {
        let radio = output(PROGRAM, &["show"]).filter(|text| text.starts_with("Controller"))?;
        let list = |filter: &[&str]| {
            parse_devices(&output(PROGRAM, &[&["devices"], filter].concat()).unwrap_or_default())
        };
        let (known, connected) = (list(&["Paired"]), list(&["Connected"]));
        let has = |list: &[(String, String)], id: &str| list.iter().any(|(other, _)| other == id);
        let to_entry = |(id, name): (String, String)| Entry {
            is_known: has(&known, &id),
            is_connected: has(&connected, &id),
            id,
            name,
            ..Entry::default()
        };
        let mut entries: Vec<Entry> = list(&[]).into_iter().map(to_entry).collect();
        sort(&mut entries);
        Some(State { is_on: has_power(&radio), entries })
    }

    /// It goes on by itself, one after another.
    fn search(&mut self) {
        let is_over = |child: &mut Child| !matches!(child.try_wait(), Ok(None));
        if self.search.as_mut().is_none_or(is_over) {
            let mut command = plain(PROGRAM, &["--timeout", SEARCH_TIME, "scan", "on"]);
            let quiet = command.stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null());
            self.search = quiet.spawn().ok();
        }
    }

    fn turn(&mut self, is_on: bool) {
        output(PROGRAM, &["power", if is_on { "on" } else { "off" }]);
    }

    fn connect(&mut self, entry: &Entry, _: Option<&str>, say: &mut dyn FnMut(News)) -> bool {
        if !self.is(entry, "Paired") {
            follow(PROGRAM, &["--agent", ABILITY, "--timeout", PATIENCE, "pair", &entry.id], |line| {
                parse_code(line).into_iter().for_each(|code| say(News::Code(code)));
            });
            if !self.is(entry, "Paired") {
                return false;
            }
            // so that it can come back by itself
            output(PROGRAM, &["trust", &entry.id]);
        }
        output(PROGRAM, &["--timeout", PATIENCE, "connect", &entry.id]);
        self.is(entry, "Connected")
    }

    fn disconnect(&mut self, entry: &Entry) {
        output(PROGRAM, &["disconnect", &entry.id]);
    }

    fn forget(&mut self, entry: &Entry) {
        output(PROGRAM, &["remove", &entry.id]);
    }
}

impl Drop for Bluez {
    fn drop(&mut self) {
        if let Some(mut search) = self.search.take() {
            let _ = search.kill();
            let _ = search.wait();
        }
    }
}

fn has(info: &str, what: &str) -> bool {
    info.lines().any(|line| line.trim().split_once(": ") == Some((what, "yes")))
}

fn has_power(radio: &str) -> bool {
    has(radio, "Powered")
}

/// "Device ADDRESS NAME". Those without a name have their address again.
fn parse_devices(text: &str) -> Vec<(String, String)> {
    let parse = |line: &str| {
        let (id, name) = line.strip_prefix("Device ")?.split_once(' ')?;
        let is_nameless = name.replace('-', ":") == id;
        (!is_nameless && !name.trim().is_empty()).then(|| (id.to_string(), name.trim().to_string()))
    };
    text.lines().filter_map(parse).collect()
}

/// The six digits that have to be written on a keyboard, or the older kind of code.
fn parse_code(line: &str) -> Option<String> {
    let after = ["Passkey: ", "PIN code: "].iter().find_map(|mark| line.split_once(mark))?.1;
    let code: String = after.chars().take_while(char::is_ascii_alphanumeric).collect();
    (!code.is_empty()).then_some(code)
}

#[test]
fn devices() {
    let list = "Device 11:22:33:44:55:66 My  headphones\nDevice 11:22:33:44:55:77 11-22-33-44-55-77\nother\n";
    assert_eq!(parse_devices(list), [("11:22:33:44:55:66".to_string(), "My  headphones".to_string())]);
    assert!(has("Device 1\n\tPaired: yes\n\tConnected: no\n", "Paired"));
    assert!(!has("Device 1\n\tPaired: yes\n\tConnected: no\n", "Connected"));
}

#[test]
fn codes() {
    assert_eq!(parse_code("[agent] Passkey: \x1b[1;30m\x1b[0m123456").as_deref(), None);
    assert_eq!(parse_code("[agent] Passkey: 123456\r").as_deref(), Some("123456"));
    assert_eq!(parse_code("[agent] PIN code: 0042").as_deref(), Some("0042"));
    assert_eq!(parse_code("Attempting to pair"), None);
}
