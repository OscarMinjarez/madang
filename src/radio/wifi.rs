//! Wi-Fi with NetworkManager, that most Linux systems have.
use super::command::{output, run_with_input};
use super::worker::Driver;
use super::{sort, Entry, News, State};
use std::collections::HashMap;

const PROGRAM: &str = "nmcli";
/// Seconds that connecting can take.
const PATIENCE: &str = "40";

pub struct NetworkManager;

/// The saved networks: the name that is seen, and the one that NetworkManager gives them.
type Known = HashMap<String, String>;

impl NetworkManager {
    pub fn find() -> Option<NetworkManager> {
        output(PROGRAM, &["-v"]).map(|_| NetworkManager)
    }

    fn known(&self) -> Known {
        let all = output(PROGRAM, &["-t", "-f", "UUID,TYPE", "connection", "show"]).unwrap_or_default();
        let ids: Vec<&str> = all.lines().filter_map(|line| line.strip_suffix(":802-11-wireless")).collect();
        if ids.is_empty() {
            return Known::new();
        }
        let mut args = vec!["-t", "-f", "connection.uuid,802-11-wireless.ssid", "connection", "show"];
        args.extend(ids);
        parse_known(&output(PROGRAM, &args).unwrap_or_default())
    }
}

impl Driver for NetworkManager {
    fn state(&mut self) -> Option<State> {
        let devices = output(PROGRAM, &["-t", "-f", "TYPE", "device"])?;
        devices.lines().find(|&kind| kind == "wifi")?;
        let is_on = output(PROGRAM, &["-t", "radio", "wifi"])?.trim() == "enabled";
        let args = ["-t", "-f", "IN-USE,SIGNAL,SECURITY,SSID", "device", "wifi", "list", "--rescan", "no"];
        let list = output(PROGRAM, &args).filter(|_| is_on).unwrap_or_default();
        Some(State { is_on, entries: parse_networks(&list, &self.known()) })
    }

    /// The system decides whether it is too soon.
    fn search(&mut self) {
        output(PROGRAM, &["device", "wifi", "rescan"]);
    }

    fn turn(&mut self, is_on: bool) {
        output(PROGRAM, &["radio", "wifi", if is_on { "on" } else { "off" }]);
    }

    fn connect(&mut self, entry: &Entry, password: Option<&str>, _: &mut dyn FnMut(News)) -> bool {
        if let Some(id) = self.known().get(&entry.name) {
            return output(PROGRAM, &["-w", PATIENCE, "connection", "up", "uuid", id]).is_some();
        }
        let args = ["--ask", "-w", PATIENCE, "device", "wifi", "connect", &entry.name];
        let is_connected = run_with_input(PROGRAM, &args, &format!("{}\n", password.unwrap_or_default()));
        if !is_connected {
            // with a wrong password it would never ask again
            self.forget(entry);
        }
        is_connected
    }

    fn disconnect(&mut self, entry: &Entry) {
        if let Some(id) = self.known().get(&entry.name) {
            output(PROGRAM, &["connection", "down", "uuid", id]);
        }
    }

    fn forget(&mut self, entry: &Entry) {
        if let Some(id) = self.known().get(&entry.name) {
            output(PROGRAM, &["connection", "delete", "uuid", id]);
        }
    }
}

fn parse_known(text: &str) -> Known {
    let mut known = Known::new();
    let mut id = None;
    for (name, value) in text.lines().filter_map(|line| line.split_once(':')) {
        match name {
            "connection.uuid" => id = Some(value.to_string()),
            _ => drop(id.take().map(|id| known.insert(unescape(value), id))),
        }
    }
    known
}

/// Each network only once, although it has several antennas.
fn parse_networks(text: &str, known: &Known) -> Vec<Entry> {
    let mut entries: Vec<Entry> = vec![];
    for entry in text.lines().filter_map(|line| parse_network(line, known)) {
        match entries.iter_mut().find(|other| other.name == entry.name) {
            Some(other) => {
                other.is_connected |= entry.is_connected;
                other.signal = other.signal.max(entry.signal);
            }
            None => entries.push(entry),
        }
    }
    sort(&mut entries);
    entries
}

/// The name goes last: it can have anything inside.
fn parse_network(line: &str, known: &Known) -> Option<Entry> {
    let mut parts = line.splitn(4, ':');
    let (mark, signal, security) = (parts.next()?, parts.next()?, parts.next()?);
    let name = unescape(parts.next()?);
    // some do not say their name
    (!name.is_empty()).then(|| Entry {
        id: name.clone(),
        signal: signal.parse().ok(),
        is_secure: !security.is_empty(),
        is_known: known.contains_key(&name),
        is_connected: mark == "*",
        name,
    })
}

/// It writes a \ before each : and each \.
fn unescape(text: &str) -> String {
    let mut letters = text.chars();
    std::iter::from_fn(|| match letters.next()? {
        '\\' => letters.next(),
        letter => Some(letter),
    })
    .collect()
}

#[test]
fn networks() {
    let known = parse_known(
        "connection.uuid:11-aa\n802-11-wireless.ssid:Home\n\nconnection.uuid:22-bb\n802-11-wireless.ssid:a\\:b\n",
    );
    assert_eq!((known["Home"].as_str(), known["a:b"].as_str()), ("11-aa", "22-bb"));
    let list = " :90:WPA2:Shop\n :40:WPA2:Home\n*:80:WPA2:Home\n :99::\n :20::a\\:b\n :95::Free \\\\o/\n";
    let entries = parse_networks(list, &known);
    let names: Vec<&str> = entries.iter().map(|entry| entry.name.as_str()).collect();
    assert_eq!(names, ["Home", "a:b", "Free \\o/", "Shop"]);
    assert!(entries[0].is_connected && entries[0].signal == Some(80) && !entries[0].needs_password());
    assert!(!entries[2].needs_password() && entries[3].needs_password());
}
