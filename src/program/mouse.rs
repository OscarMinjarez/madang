//! Touches, as a terminal sends them to its program.
use ratatui::crossterm::event::{KeyModifiers, MouseButton, MouseEvent, MouseEventKind};
use vt100::{MouseProtocolEncoding, MouseProtocolMode};

const MOVING: u8 = 32;
const NO_BUTTON: u8 = 3;

/// Empty if the program does not want to know this.
pub fn encode(event: &MouseEvent, mode: MouseProtocolMode, encoding: MouseProtocolEncoding) -> Vec<u8> {
    if !is_wanted(&event.kind, mode) {
        return vec![];
    }
    let is_release = matches!(event.kind, MouseEventKind::Up(_));
    let code = code(&event.kind) + modifier_code(event.modifiers);
    let (column, row) = (event.column + 1, event.row + 1);
    if encoding == MouseProtocolEncoding::Sgr {
        let end = if is_release { 'm' } else { 'M' };
        return format!("\x1b[<{code};{column};{row}{end}").into_bytes();
    }
    // the old way does not say which button was released, nor reaches far
    let code = if is_release { NO_BUTTON } else { code };
    let place = |value: u16| (value + 32).min(255) as u8;
    vec![0x1b, b'[', b'M', code + 32, place(column), place(row)]
}

fn is_wanted(kind: &MouseEventKind, mode: MouseProtocolMode) -> bool {
    match kind {
        MouseEventKind::Down(_) => mode != MouseProtocolMode::None,
        MouseEventKind::Drag(_) => {
            matches!(mode, MouseProtocolMode::ButtonMotion | MouseProtocolMode::AnyMotion)
        }
        MouseEventKind::Moved => mode == MouseProtocolMode::AnyMotion,
        _ => !matches!(mode, MouseProtocolMode::None | MouseProtocolMode::Press),
    }
}

fn code(kind: &MouseEventKind) -> u8 {
    match kind {
        MouseEventKind::Down(button) | MouseEventKind::Up(button) => button_code(*button),
        MouseEventKind::Drag(button) => button_code(*button) + MOVING,
        MouseEventKind::Moved => NO_BUTTON + MOVING,
        MouseEventKind::ScrollUp => 64,
        MouseEventKind::ScrollDown => 65,
        MouseEventKind::ScrollLeft => 66,
        MouseEventKind::ScrollRight => 67,
    }
}

fn button_code(button: MouseButton) -> u8 {
    match button {
        MouseButton::Left => 0,
        MouseButton::Middle => 1,
        MouseButton::Right => 2,
    }
}

fn modifier_code(modifiers: KeyModifiers) -> u8 {
    let value = |modifier, value| if modifiers.contains(modifier) { value } else { 0 };
    value(KeyModifiers::SHIFT, 4) + value(KeyModifiers::ALT, 8) + value(KeyModifiers::CONTROL, 16)
}

#[test]
fn touches() {
    let event = |kind| MouseEvent { kind, column: 4, row: 1, modifiers: KeyModifiers::NONE };
    let down = event(MouseEventKind::Down(MouseButton::Left));
    let up = event(MouseEventKind::Up(MouseButton::Left));
    let (all, sgr) = (MouseProtocolMode::AnyMotion, MouseProtocolEncoding::Sgr);
    assert_eq!(encode(&down, all, sgr), b"\x1b[<0;5;2M");
    assert_eq!(encode(&up, all, sgr), b"\x1b[<0;5;2m");
    assert_eq!(encode(&down, all, MouseProtocolEncoding::Default), b"\x1b[M %\"");
    assert!(encode(&up, MouseProtocolMode::Press, sgr).is_empty());
    assert!(encode(&event(MouseEventKind::Moved), MouseProtocolMode::ButtonMotion, sgr).is_empty());
}
