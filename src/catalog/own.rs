//! The programs that the person adds in apps.conf: name = command.
use super::search::find;
use super::App;
use crate::config::folder;
use ratatui::style::Color;
use std::fs;

pub fn load() -> Vec<App> {
    let text = folder().and_then(|folder| fs::read_to_string(folder.join("apps.conf")).ok());
    text.unwrap_or_default().lines().filter_map(parse_line).filter_map(to_app).collect()
}

fn parse_line(line: &str) -> Option<(String, Vec<String>)> {
    let line = line.trim();
    let (name, command) = line.split_once('=').filter(|_| !line.starts_with('#'))?;
    let words = split_words(command);
    (!name.trim().is_empty() && !words.is_empty()).then(|| (name.trim().into(), words))
}

fn to_app((name, mut words): (String, Vec<String>)) -> Option<App> {
    let program = find(&words.remove(0))?;
    Some(App {
        name,
        icon: "◆",
        color: Color::LightCyan,
        program,
        args: words,
        is_full_screen: false,
        is_always_seen: false,
    })
}

/// By spaces, except inside quotes.
fn split_words(command: &str) -> Vec<String> {
    let mut words = vec![];
    let mut word = None::<String>;
    let mut is_quoted = false;
    for letter in command.chars() {
        match letter {
            '"' => {
                is_quoted = !is_quoted;
                word.get_or_insert_default();
            }
            ' ' if !is_quoted => words.extend(word.take()),
            _ => word.get_or_insert_default().push(letter),
        }
    }
    words.extend(word);
    words
}

#[test]
fn lines() {
    let words = |line| parse_line(line).map(|(name, words)| (name, words.join("|")));
    assert_eq!(words("Server = ssh me@server"), Some(("Server".into(), "ssh|me@server".into())));
    assert_eq!(words(r#"Notes="C:\My tools\edit.exe" "" a"#).unwrap().1, r"C:\My tools\edit.exe||a");
    assert_eq!([words("# a = b"), words("nothing"), words("a ="), words("= b")], [None, None, None, None]);
}
