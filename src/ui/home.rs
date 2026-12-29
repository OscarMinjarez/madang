//! What can be opened.
use super::cards::draw_card;
use super::{colors, Target, Targets};
use crate::catalog::App;
use crate::device::Power;
use crate::lang::tr;
use crate::shell::Shell;
use ratatui::buffer::Buffer;
use ratatui::layout::{Alignment, Rect};
use ratatui::style::{Color, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Paragraph, Widget};

/// The usual one, ⏻, is missing in many fonts.
const EXIT_ICON: &str = "⏏";
const OFF_ICON: &str = "○";
const RESTART_ICON: &str = "↻";
#[cfg(all(test, target_os = "linux"))]
pub const ICONS: [&str; 3] = [EXIT_ICON, OFF_ICON, RESTART_ICON];

pub fn draw(buffer: &mut Buffer, shell: &Shell, area: Rect, targets: &mut Targets) {
    Block::new().style(Style::new().bg(colors::BACKGROUND)).render(area, buffer);
    let cards = shell.card_targets();
    for (i, place) in shell.cards().places() {
        let target = cards[i];
        let inside = draw_card(buffer, place, i == shell.selected, shell.is_pressed(target));
        Paragraph::new(lines(shell, target)).alignment(Alignment::Center).render(centered(inside), buffer);
        targets.add(place, target);
    }
}

fn lines(shell: &Shell, target: Target) -> Vec<Line<'_>> {
    match target {
        Target::Launch(i) => app_lines(&shell.apps[i], is_open(shell, &shell.apps[i])),
        Target::Settings => card_lines("⚙", colors::TEXT, tr("settings"), false),
        Target::Turn(Power::Off) => card_lines(OFF_ICON, colors::WARNING, tr("turn off"), false),
        Target::Turn(Power::Restart) => card_lines(RESTART_ICON, colors::ACCENT, tr("restart"), false),
        _ => card_lines(EXIT_ICON, colors::FAINT, tr("exit"), false),
    }
}

fn is_open(shell: &Shell, app: &App) -> bool {
    shell.programs.iter().any(|program| program.app.is_same(app))
}

fn app_lines(app: &App, is_open: bool) -> Vec<Line<'_>> {
    card_lines(app.icon, app.color, &app.name, is_open)
}

fn card_lines<'a>(icon: &'a str, color: Color, name: &'a str, is_open: bool) -> Vec<Line<'a>> {
    let mark = if is_open { "● " } else { "" };
    vec![
        Line::styled(icon, colors::strong().fg(color)),
        Line::from(vec![
            Span::styled(mark, Style::new().fg(colors::ACCENT)),
            Span::styled(name, Style::new().fg(colors::TEXT)),
        ]),
    ]
}

/// The two lines, in the middle.
fn centered(inside: Rect) -> Rect {
    let above = inside.height.saturating_sub(2) / 2;
    Rect { y: inside.y + above, height: inside.height - above, ..inside }
}
