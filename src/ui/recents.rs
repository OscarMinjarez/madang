//! The programs that are open, in small.
use super::cards::draw_card;
use super::swipe::draw_displaced;
use super::{colors, screen, Target, Targets};
use crate::lang::tr;
use crate::program::Program;
use crate::shell::Shell;
use ratatui::buffer::Buffer;
use ratatui::layout::{Alignment, Rect};
use ratatui::style::Style;
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Paragraph, Widget};

const CLOSE_WIDTH: u16 = 5;

pub fn draw(buffer: &mut Buffer, shell: &Shell, area: Rect, targets: &mut Targets) {
    Block::new().style(Style::new().bg(colors::BACKGROUND)).render(area, buffer);
    let programs: Vec<_> = shell.recent().collect();
    if programs.is_empty() {
        draw_empty(buffer, area);
    }
    let mut thrown = None;
    for (i, place) in shell.cards().visible(shell.first_row) {
        let Some(&program) = programs.get(i) else { continue };
        targets.add(place, Target::Show(program.id));
        targets.add(close_place(place), Target::Close(program.id));
        match shell.swipe_of(Target::Show(program.id)) {
            Some(columns) => thrown = Some((program, i, place, columns)),
            None => draw_program(buffer, shell, program, i, place),
        }
    }
    // over the others
    if let Some((program, i, place, columns)) = thrown {
        draw_displaced(buffer, area, place, columns, |card| draw_program(card, shell, program, i, place));
    }
}

fn draw_empty(buffer: &mut Buffer, area: Rect) {
    let middle = Rect { y: area.y + area.height / 2, height: area.height.min(1), ..area };
    let text = Paragraph::new(tr("nothing open")).style(Style::new().fg(colors::FAINT));
    text.alignment(Alignment::Center).render(middle, buffer);
}

/// Its name, and what is written on it now.
fn draw_program(buffer: &mut Buffer, shell: &Shell, program: &Program, i: usize, place: Rect) {
    let inside = draw_card(buffer, place, i == shell.selected, shell.is_pressed(Target::Show(program.id)));
    let name = Line::from(vec![
        Span::styled(format!(" {} ", program.app.icon), colors::strong().fg(program.app.color)),
        Span::styled(program.app.name.as_str(), colors::strong()),
        Span::styled(format!("  {}", program.title()), Style::new().fg(colors::FAINT)),
    ]);
    let header = Rect { height: inside.height.min(1), ..inside };
    name.render(Rect { width: header.width.saturating_sub(CLOSE_WIDTH), ..header }, buffer);
    draw_close(buffer, header, shell.is_pressed(Target::Close(program.id)));

    let preview = Rect { y: inside.y + header.height, height: inside.height - header.height, ..inside };
    let cursor_row = program.screen().cursor_position().0;
    // the end of what is written
    let first_row = (cursor_row + 1).saturating_sub(preview.height);
    screen::draw(buffer, preview, program.screen(), first_row);
}

/// The ✕ at the end of a header.
pub fn draw_close(buffer: &mut Buffer, header: Rect, is_pressed: bool) {
    let width = header.width.min(CLOSE_WIDTH);
    let place = Rect { x: header.right() - width, width, ..header };
    let color = if is_pressed { colors::PRESSED } else { colors::CARD };
    Paragraph::new("  ✕").style(Style::new().fg(colors::TEXT).bg(color)).render(place, buffer);
}

/// Also the border, so that a finger does not miss it.
pub fn close_place(card: Rect) -> Rect {
    let width = card.width.min(CLOSE_WIDTH + 1);
    let height = if card.height > 3 { 2 } else { 1 };
    Rect { x: card.right() - width, width, height, ..card }
}
