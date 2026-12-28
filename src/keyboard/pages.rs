//! Which keys there are, and how wide.
use crate::lang::Language;
use ratatui::crossterm::event::KeyCode;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Key {
    Letter(char),
    /// Those of a terminal, and those that always write the same.
    Code(KeyCode),
    Shift,
    Control,
    Alt,
    /// For the next vowel.
    Accent,
    /// To other pages.
    Letters,
    Numbers,
    Symbols,
}

#[derive(Clone, Copy, PartialEq, Default)]
pub enum Page {
    #[default]
    Letters,
    Numbers,
    Symbols,
}

/// The keys, with their widths compared to a letter.
pub type Row = Vec<(Key, u16)>;

pub fn rows(page: Page, language: Language) -> Vec<Row> {
    let mut rows = vec![terminal_row()];
    match page {
        Page::Letters => rows.extend(letters(language)),
        Page::Numbers => rows.extend([
            characters("1234567890"),
            characters("-/:;()$&@\""),
            between(Key::Symbols, "_.,?!'*", Key::Code(KeyCode::Backspace)),
        ]),
        Page::Symbols => rows.extend([
            characters("[]{}#%^*+="),
            characters("\\|<>~`¿¡€·"),
            between(Key::Numbers, "_.,?!'\"", Key::Code(KeyCode::Backspace)),
        ]),
    }
    rows.push(last_row(page, language));
    rows
}

fn terminal_row() -> Row {
    let codes = |codes: &[KeyCode]| codes.iter().map(|&code| (Key::Code(code), 1)).collect::<Row>();
    let mut row = codes(&[KeyCode::Esc, KeyCode::Tab]);
    row.extend([(Key::Control, 1), (Key::Alt, 1)]);
    row.extend(codes(&[KeyCode::Left, KeyCode::Down, KeyCode::Up, KeyCode::Right]));
    row
}

fn letters(language: Language) -> [Row; 3] {
    let second = if language == Language::Spanish { "asdfghjklñ" } else { "asdfghjkl'" };
    [
        characters("qwertyuiop"),
        characters(second),
        between(Key::Shift, "zxcvbnm", Key::Code(KeyCode::Backspace)),
    ]
}

fn last_row(page: Page, language: Language) -> Row {
    let other = if page == Page::Letters { Key::Numbers } else { Key::Letters };
    let mut row = vec![(other, 3)];
    if page == Page::Letters && language == Language::Spanish {
        row.push((Key::Accent, 2));
    }
    let character = |letter| Key::Code(KeyCode::Char(letter));
    row.extend([(character(','), 2), (character(' '), 8), (character('.'), 2)]);
    row.push((Key::Code(KeyCode::Enter), 3));
    row
}

fn characters(text: &str) -> Row {
    text.chars().map(|letter| (Key::Letter(letter), 2)).collect()
}

fn between(first: Key, text: &str, last: Key) -> Row {
    let mut row = vec![(first, 3)];
    row.extend(characters(text));
    row.push((last, 3));
    row
}

impl Key {
    pub fn label(self) -> &'static str {
        match self {
            Key::Shift => "⇧",
            Key::Control => "Ctrl",
            Key::Alt => "Alt",
            Key::Accent => "´",
            Key::Letters => "abc",
            Key::Numbers => "123",
            Key::Symbols => "#+=",
            Key::Code(KeyCode::Esc) => "Esc",
            Key::Code(KeyCode::Tab) => "Tab",
            Key::Code(KeyCode::Left) => "←",
            Key::Code(KeyCode::Down) => "↓",
            Key::Code(KeyCode::Up) => "↑",
            Key::Code(KeyCode::Right) => "→",
            Key::Code(KeyCode::Backspace) => "⌫",
            Key::Code(KeyCode::Enter) => "⏎",
            Key::Code(KeyCode::Char(',')) => ",",
            Key::Code(KeyCode::Char('.')) => ".",
            Key::Code(_) | Key::Letter(_) => "",
        }
    }

    /// Whether it writes again while it is held.
    pub fn repeats(self) -> bool {
        use KeyCode::{Backspace, Down, Left, Right, Up};
        matches!(self, Key::Code(Backspace | Down | Left | Right | Up))
    }

    /// Letters and the space stand out from the rest.
    pub fn is_character(self) -> bool {
        matches!(self, Key::Letter(_) | Key::Code(KeyCode::Char(_)))
    }
}

#[test]
fn everything_a_terminal_needs_can_be_written() {
    for language in [Language::English, Language::Spanish] {
        let pages = [Page::Letters, Page::Numbers, Page::Symbols].map(|page| rows(page, language));
        let keys: Vec<Key> = pages.iter().flatten().flatten().map(|(key, _)| *key).collect();
        for letter in ('!'..='~').filter(|letter| !letter.is_ascii_uppercase()) {
            let is_there =
                |key: &Key| matches!(key, Key::Letter(c) | Key::Code(KeyCode::Char(c)) if *c == letter);
            assert!(keys.iter().any(is_there), "{letter}");
        }
    }
}
