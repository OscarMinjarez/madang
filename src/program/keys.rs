//! Keys, as a terminal sends them to its program.
use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

pub fn encode(key: &KeyEvent, application_cursor: bool) -> Vec<u8> {
    let modifiers = key.modifiers;
    match key.code {
        KeyCode::Char(letter) => character(letter, modifiers),
        KeyCode::Enter => with_alt(b"\r", modifiers),
        KeyCode::Tab => b"\t".to_vec(),
        KeyCode::BackTab => b"\x1b[Z".to_vec(),
        KeyCode::Esc => b"\x1b".to_vec(),
        KeyCode::Backspace if modifiers.contains(KeyModifiers::CONTROL) => b"\x08".to_vec(),
        KeyCode::Backspace => with_alt(b"\x7f", modifiers),
        KeyCode::Up => cursor('A', modifiers, application_cursor),
        KeyCode::Down => cursor('B', modifiers, application_cursor),
        KeyCode::Right => cursor('C', modifiers, application_cursor),
        KeyCode::Left => cursor('D', modifiers, application_cursor),
        KeyCode::Home => cursor('H', modifiers, application_cursor),
        KeyCode::End => cursor('F', modifiers, application_cursor),
        KeyCode::Insert => numbered(2, modifiers),
        KeyCode::Delete => numbered(3, modifiers),
        KeyCode::PageUp => numbered(5, modifiers),
        KeyCode::PageDown => numbered(6, modifiers),
        KeyCode::F(number) => function(number, modifiers),
        _ => vec![],
    }
}

fn character(letter: char, modifiers: KeyModifiers) -> Vec<u8> {
    let text = letter.to_string().into_bytes();
    let has_control = modifiers.contains(KeyModifiers::CONTROL);
    let has_alt = modifiers.contains(KeyModifiers::ALT);
    // AltGr, on Windows: @ and # in many keyboards
    if has_control && has_alt && !letter.is_ascii_alphabetic() {
        return text;
    }
    match control(letter).filter(|_| has_control) {
        Some(code) => with_alt(&[code], modifiers),
        None => with_alt(&text, modifiers),
    }
}

fn control(letter: char) -> Option<u8> {
    match letter {
        'a'..='z' | 'A'..='Z' | '@' | '[' | '\\' | ']' | '^' | '_' => Some(letter as u8 & 0x1f),
        ' ' | '2' => Some(0),
        '3'..='7' => Some(letter as u8 - b'3' + 0x1b),
        '/' => Some(0x1f),
        '8' | '?' => Some(0x7f),
        _ => None,
    }
}

fn with_alt(bytes: &[u8], modifiers: KeyModifiers) -> Vec<u8> {
    let escape: &[u8] = if modifiers.contains(KeyModifiers::ALT) { b"\x1b" } else { b"" };
    [escape, bytes].concat()
}

/// 1 is none.
fn modifier_code(modifiers: KeyModifiers) -> u8 {
    let value = |modifier, value| if modifiers.contains(modifier) { value } else { 0 };
    1 + value(KeyModifiers::SHIFT, 1) + value(KeyModifiers::ALT, 2) + value(KeyModifiers::CONTROL, 4)
}

fn cursor(letter: char, modifiers: KeyModifiers, application_cursor: bool) -> Vec<u8> {
    match modifier_code(modifiers) {
        1 if application_cursor => format!("\x1bO{letter}"),
        1 => format!("\x1b[{letter}"),
        code => format!("\x1b[1;{code}{letter}"),
    }
    .into_bytes()
}

fn numbered(number: u8, modifiers: KeyModifiers) -> Vec<u8> {
    match modifier_code(modifiers) {
        1 => format!("\x1b[{number}~"),
        code => format!("\x1b[{number};{code}~"),
    }
    .into_bytes()
}

fn function(number: u8, modifiers: KeyModifiers) -> Vec<u8> {
    const FROM_F5: [u8; 8] = [15, 17, 18, 19, 20, 21, 23, 24];
    match (number, modifier_code(modifiers)) {
        (1..=4, 1) => format!("\x1bO{}", (b'P' + number - 1) as char).into_bytes(),
        (1..=4, code) => format!("\x1b[1;{code}{}", (b'P' + number - 1) as char).into_bytes(),
        (5..=12, _) => numbered(FROM_F5[number as usize - 5], modifiers),
        _ => vec![],
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn text(code: KeyCode, modifiers: KeyModifiers) -> String {
        String::from_utf8(encode(&KeyEvent::new(code, modifiers), false)).unwrap()
    }

    #[test]
    fn letters() {
        assert_eq!(text(KeyCode::Char('ñ'), KeyModifiers::NONE), "ñ");
        assert_eq!(text(KeyCode::Char('c'), KeyModifiers::CONTROL), "\x03");
        assert_eq!(text(KeyCode::Char('b'), KeyModifiers::ALT), "\x1bb");
        let alt_gr = KeyModifiers::CONTROL | KeyModifiers::ALT;
        assert_eq!(text(KeyCode::Char('@'), alt_gr), "@");
        assert_eq!(text(KeyCode::Char('€'), alt_gr), "€");
    }

    #[test]
    fn special_keys() {
        assert_eq!(text(KeyCode::Up, KeyModifiers::NONE), "\x1b[A");
        assert_eq!(encode(&KeyEvent::new(KeyCode::Up, KeyModifiers::NONE), true), b"\x1bOA");
        assert_eq!(text(KeyCode::Right, KeyModifiers::CONTROL), "\x1b[1;5C");
        assert_eq!(text(KeyCode::Delete, KeyModifiers::SHIFT), "\x1b[3;2~");
        assert_eq!(
            [text(KeyCode::F(1), KeyModifiers::NONE), text(KeyCode::F(10), KeyModifiers::NONE)],
            ["\x1bOP", "\x1b[21~"]
        );
    }
}
