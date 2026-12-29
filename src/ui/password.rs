//! Where a password is written.
use super::{colors, Target, Targets};
use crate::lang::{fill, tr};
use crate::shell::{Password, Shell};
use ratatui::buffer::Buffer;
use ratatui::layout::{Alignment, Constraint, Layout, Rect};
use ratatui::style::Style;
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Paragraph, Widget};

const WIDTH: u16 = 72;

pub fn draw(buffer: &mut Buffer, shell: &Shell, area: Rect, targets: &mut Targets) {
    Block::new().style(Style::new().bg(colors::BACKGROUND)).render(area, buffer);
    let Some(password) = &shell.radios.password else { return };
    let width = area.width.min(WIDTH);
    let column = Rect { x: area.x + (area.width - width) / 2, width, ..area };
    let [_, title, _, field, _, buttons, _] = Layout::vertical([
        Constraint::Fill(1),
        Constraint::Length(1),
        Constraint::Max(1),
        Constraint::Length(1),
        Constraint::Max(1),
        Constraint::Max(3),
        Constraint::Fill(1),
    ])
    .areas(column);
    let text = fill("password of", &[&password.entry.name]);
    Line::styled(text, colors::strong()).centered().render(title, buffer);
    draw_field(buffer, password, field);
    targets.add(field, Target::Field);
    draw_buttons(buffer, shell, password, buttons, targets);
}

/// The end is what is being written.
fn draw_field(buffer: &mut Buffer, password: &Password, place: Rect) {
    let room = usize::from(place.width.saturating_sub(3));
    let letters = password.text.chars().map(|letter| if password.is_seen { letter } else { '●' });
    let hidden = password.text.chars().count().saturating_sub(room);
    let text: String = letters.skip(hidden).collect();
    Block::new().style(Style::new().bg(colors::CARD)).render(place, buffer);
    let cursor = Span::styled("▏", Style::new().fg(colors::ACCENT));
    Line::from(vec![Span::styled(format!(" {text}"), Style::new().fg(colors::TEXT)), cursor])
        .render(place, buffer);
}

fn draw_buttons(buffer: &mut Buffer, shell: &Shell, password: &Password, area: Rect, targets: &mut Targets) {
    let see = tr(if password.is_seen { "hide" } else { "see" });
    let buttons = [(see, Target::See), (tr("connect"), Target::Accept)];
    let places = Layout::horizontal([Constraint::Fill(1); 2]).spacing(1).split(area);
    for ((name, target), &place) in buttons.into_iter().zip(places.iter()) {
        let background = if shell.is_pressed(target) { colors::PRESSED } else { colors::CARD };
        let style = Style::new().fg(colors::TEXT).bg(background);
        Block::new().style(style).render(place, buffer);
        let middle = Rect { y: place.y + place.height / 2, height: place.height.min(1), ..place };
        Paragraph::new(name).style(style).alignment(Alignment::Center).render(middle, buffer);
        targets.add(place, target);
    }
}
