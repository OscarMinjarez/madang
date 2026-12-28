//! The name of what is seen, above; and the three buttons, below.
use super::{colors, Target, Targets};
use crate::shell::{Shell, View};
use ratatui::buffer::Buffer;
use ratatui::layout::{Alignment, Constraint, Layout, Rect};
use ratatui::style::Style;
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Paragraph, Widget};

pub fn draw_top(buffer: &mut Buffer, shell: &Shell, area: Rect, targets: &mut Targets) {
    Block::new().style(colors::bar()).render(area, buffer);
    let status = status(shell);
    let [left, right] =
        Layout::horizontal([Constraint::Fill(1), Constraint::Length(status.width() as u16)]).areas(area);
    let title = match shell.notice() {
        Some(notice) => Line::from(format!(" {notice}")).style(Style::new().fg(colors::WARNING)),
        None => Line::from(format!(" {}", shell.title())).style(colors::strong()),
    };
    title.render(left, buffer);
    status.render(right, buffer);
    targets.add(area, Target::Panel);
}

/// The notifications that have not been seen, and the battery.
fn status(shell: &Shell) -> Line<'static> {
    let mut parts = vec![];
    match shell.notifications.unseen() {
        0 => {}
        count => parts.push(Span::styled(format!("  ● {count}"), Style::new().fg(colors::ACCENT))),
    }
    if let Some(battery) = shell.status.battery {
        let mark = if battery.is_charging { "+" } else { "" };
        parts.push(Span::styled(format!("  {mark}{} %", battery.percent), Style::new().fg(colors::TEXT)));
    }
    // that there is something to pull
    parts.push(Span::styled("  ▾ ", Style::new().fg(colors::FAINT)));
    Line::from(parts)
}

pub fn draw_buttons(buffer: &mut Buffer, shell: &Shell, area: Rect, targets: &mut Targets) {
    if area.is_empty() {
        return;
    }
    // with the keyboard out, going back is hiding it
    let back = if shell.is_keyboard_seen() || shell.is_panel_open { "▽" } else { "◁" };
    let buttons = [(back, Target::Back), ("○", Target::Home), ("□", Target::Recents)];
    let places = Layout::horizontal(buttons.iter().map(|_| Constraint::Fill(1))).split(area);
    for ((symbol, target), &place) in buttons.into_iter().zip(places.iter()) {
        let style = if shell.is_pressed(target) {
            colors::bar().bg(colors::PRESSED)
        } else if is_here(shell, target) {
            colors::bar().fg(colors::ACCENT)
        } else {
            colors::bar()
        };
        Block::new().style(style).render(place, buffer);
        let middle = Rect { y: place.y + place.height / 2, height: place.height.min(1), ..place };
        Paragraph::new(symbol).style(style).alignment(Alignment::Center).render(middle, buffer);
        targets.add(place, target);
    }
}

fn is_here(shell: &Shell, target: Target) -> bool {
    matches!((shell.view(), target), (View::Home, Target::Home) | (View::Recents, Target::Recents))
}
