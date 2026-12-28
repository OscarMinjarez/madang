//! The keyboard on the screen: which keys it has and what each one writes.
mod accents;
mod pages;

pub use pages::{Key, Row};

use crate::lang::Language;
use pages::Page;
use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

/// Keys like Shift, that change the next one.
#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub enum Hold {
    #[default]
    Off,
    /// Only for the next key.
    Once,
    /// Until it is touched again.
    Locked,
}

#[derive(Default)]
pub struct Keyboard {
    pub is_open: bool,
    page: Page,
    shift: Hold,
    control: Hold,
    alt: Hold,
    has_accent: bool,
}

impl Hold {
    pub fn is_on(self) -> bool {
        self != Hold::Off
    }

    /// Off, once, locked, and off again.
    fn touch(&mut self) {
        *self = match self {
            Hold::Off => Hold::Once,
            Hold::Once => Hold::Locked,
            Hold::Locked => Hold::Off,
        };
    }

    fn use_it(&mut self) {
        if *self == Hold::Once {
            *self = Hold::Off;
        }
    }
}

impl Keyboard {
    pub fn close(&mut self) {
        *self = Keyboard::default();
    }

    pub fn rows(&self, language: Language) -> Vec<Row> {
        pages::rows(self.page, language)
    }

    /// Those that change others, to show it.
    pub fn hold(&self, key: Key) -> Hold {
        match key {
            Key::Shift => self.shift,
            Key::Control => self.control,
            Key::Alt => self.alt,
            Key::Accent if self.has_accent => Hold::Once,
            _ => Hold::Off,
        }
    }

    pub fn label(&self, key: Key) -> String {
        match key {
            Key::Letter(letter) => self.letter(letter).to_string(),
            _ => key.label().into(),
        }
    }

    /// What reaches the program, if anything does.
    pub fn touch(&mut self, key: Key) -> Option<KeyEvent> {
        match key {
            Key::Shift => self.shift.touch(),
            Key::Control => self.control.touch(),
            Key::Alt => self.alt.touch(),
            Key::Accent => self.has_accent = !self.has_accent,
            Key::Letters => self.page = Page::Letters,
            Key::Numbers => self.page = Page::Numbers,
            Key::Symbols => self.page = Page::Symbols,
            Key::Letter(letter) => return Some(self.write(KeyCode::Char(self.letter(letter)))),
            Key::Code(code) => return Some(self.write(code)),
        }
        None
    }

    fn letter(&self, letter: char) -> char {
        let letter = if self.has_accent { accents::accented(letter) } else { letter };
        if self.shift.is_on() {
            letter.to_uppercase().next().unwrap_or(letter)
        } else {
            letter
        }
    }

    fn write(&mut self, code: KeyCode) -> KeyEvent {
        let mut modifiers = KeyModifiers::NONE;
        modifiers.set(KeyModifiers::CONTROL, self.control.is_on());
        modifiers.set(KeyModifiers::ALT, self.alt.is_on());
        // a letter is already large
        modifiers.set(KeyModifiers::SHIFT, self.shift.is_on() && !matches!(code, KeyCode::Char(_)));
        self.shift.use_it();
        self.control.use_it();
        self.alt.use_it();
        self.has_accent = false;
        KeyEvent::new(code, modifiers)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn write(keyboard: &mut Keyboard, keys: &[Key]) -> Vec<(KeyCode, KeyModifiers)> {
        keys.iter()
            .filter_map(|&key| keyboard.touch(key))
            .map(|event| (event.code, event.modifiers))
            .collect()
    }

    fn text(keys: &[Key]) -> String {
        let written = write(&mut Keyboard::default(), keys);
        written.iter().filter_map(|(code, _)| code.as_char()).collect()
    }

    #[test]
    fn large_letters() {
        let [a, shift] = [Key::Letter('a'), Key::Shift];
        assert_eq!(text(&[a, shift, a, a]), "aAa");
        assert_eq!(text(&[shift, shift, a, a, shift, a]), "AAa");
    }

    #[test]
    fn accents() {
        assert_eq!(text(&[Key::Accent, Key::Letter('a'), Key::Letter('a')]), "áa");
        assert_eq!(text(&[Key::Accent, Key::Shift, Key::Letter('e')]), "É");
        assert_eq!(text(&[Key::Accent, Key::Letter('x')]), "x");
    }

    #[test]
    fn control_is_for_one_key() {
        let written = write(&mut Keyboard::default(), &[Key::Control, Key::Letter('c'), Key::Letter('c')]);
        assert_eq!(
            written,
            [(KeyCode::Char('c'), KeyModifiers::CONTROL), (KeyCode::Char('c'), KeyModifiers::NONE)]
        );
    }
}
