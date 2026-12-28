//! The screen of a program, as it wrote it.
use ratatui::buffer::Buffer;
use ratatui::layout::{Position, Rect};
use ratatui::style::{Color, Modifier, Style};
use vt100::{Cell, Screen};

/// From this row of the program.
pub fn draw(buffer: &mut Buffer, area: Rect, screen: &Screen, first_row: u16) {
    for row in 0..area.height {
        for column in 0..area.width {
            let Some(cell) = screen.cell(first_row + row, column) else { continue };
            let target = &mut buffer[(area.x + column, area.y + row)];
            target.reset();
            target.set_style(style(cell));
            // half of a wide letter would push the rest of the row
            let is_cut = cell.is_wide() && column + 1 == area.width;
            if cell.has_contents() && !is_cut && !cell.is_wide_continuation() {
                target.set_symbol(cell.contents());
            }
        }
    }
}

pub fn cursor(area: Rect, screen: &Screen) -> Option<Position> {
    let (row, column) = screen.cursor_position();
    let place = Position::new(area.x + column, area.y + row);
    (!screen.hide_cursor() && screen.scrollback() == 0 && area.contains(place)).then_some(place)
}

fn style(cell: &Cell) -> Style {
    let modifiers = [
        (cell.bold(), Modifier::BOLD),
        (cell.dim(), Modifier::DIM),
        (cell.italic(), Modifier::ITALIC),
        (cell.underline(), Modifier::UNDERLINED),
        (cell.inverse(), Modifier::REVERSED),
    ];
    let style = Style::new().fg(color(cell.fgcolor())).bg(color(cell.bgcolor()));
    modifiers
        .iter()
        .filter(|(is_on, _)| *is_on)
        .fold(style, |style, (_, modifier)| style.add_modifier(*modifier))
}

fn color(color: vt100::Color) -> Color {
    match color {
        vt100::Color::Default => Color::Reset,
        vt100::Color::Idx(index) => Color::Indexed(index),
        vt100::Color::Rgb(red, green, blue) => Color::Rgb(red, green, blue),
    }
}
