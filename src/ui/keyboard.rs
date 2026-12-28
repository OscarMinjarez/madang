//! The keyboard on the screen. It fills the width, whatever it is.
use super::{colors, Target, Targets};
use crate::keyboard::{Hold, Key, Row};
use crate::lang;
use crate::shell::Shell;
use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::style::{Color, Style};
use ratatui::text::Line;
use ratatui::widgets::{Block, Widget};

/// Narrower keys are together, without a gap.
const GAP_FROM: u16 = 4;
/// Wider keys would be too far from each other.
const WIDEST: u16 = 110;

pub fn draw(buffer: &mut Buffer, shell: &Shell, area: Rect, targets: &mut Targets) {
    if area.is_empty() {
        return;
    }
    Block::new().style(Style::new().bg(colors::BACKGROUND)).render(area, buffer);
    let width = area.width.min(WIDEST);
    let area = Rect { x: area.x + (area.width - width) / 2, width, ..area };
    let rows = shell.keyboard.rows(lang::current());
    let height = area.height / rows.len() as u16;
    for (i, row) in rows.iter().enumerate() {
        let place = Rect { y: area.y + i as u16 * height, height, ..area };
        for (key, key_place) in places(row, place) {
            // the gap can also be touched
            targets.add(key_place, Target::Key(key));
            draw_key(buffer, shell, key, key_place);
        }
    }
}

fn places(row: &Row, area: Rect) -> Vec<(Key, Rect)> {
    let total: u16 = row.iter().map(|(_, width)| width).sum();
    let column = |units: u16| (u32::from(area.width) * u32::from(units) / u32::from(total)) as u16;
    let mut before = 0;
    let place = |&(key, width): &(Key, u16)| {
        let (start, end) = (column(before), column(before + width));
        before += width;
        (key, Rect { x: area.x + start, width: end - start, ..area })
    };
    row.iter().map(place).collect()
}

fn draw_key(buffer: &mut Buffer, shell: &Shell, key: Key, place: Rect) {
    let gap = u16::from(place.width >= GAP_FROM);
    let place = Rect { width: place.width - gap, ..place };
    let color = background(shell, key);
    let text = if color == colors::ACCENT { colors::BACKGROUND } else { colors::TEXT };
    Block::new().style(Style::new().bg(color)).render(place, buffer);
    if place.height > 1 {
        draw_lower_edge(buffer, place, color);
    }
    let rows = (place.height - 1) / 2;
    let label = Line::styled(shell.keyboard.label(key), Style::new().fg(text)).centered();
    label.render(Rect { y: place.y + rows, height: 1, ..place }, buffer);
}

/// Half a cell of gap with the next row.
fn draw_lower_edge(buffer: &mut Buffer, place: Rect, color: Color) {
    for column in place.left()..place.right() {
        let cell = &mut buffer[(column, place.bottom() - 1)];
        cell.set_symbol("▀").set_fg(color).set_bg(colors::BACKGROUND);
    }
}

fn background(shell: &Shell, key: Key) -> Color {
    match shell.keyboard.hold(key) {
        _ if shell.is_pressed(Target::Key(key)) => colors::PRESSED,
        Hold::Locked => colors::WARNING,
        Hold::Once => colors::ACCENT,
        Hold::Off if key.is_character() => colors::CARD,
        Hold::Off => colors::BAR,
    }
}

#[test]
fn the_keys_fill_the_row() {
    use crate::keyboard::Keyboard;
    for width in [20, 40, 63, 110] {
        for row in Keyboard::default().rows(lang::Language::Spanish) {
            let places = places(&row, Rect::new(3, 0, width, 1));
            assert!(places.iter().all(|(_, place)| place.width > 0), "{width}");
            assert_eq!(places.iter().map(|(_, place)| place.width).sum::<u16>(), width);
        }
    }
}
