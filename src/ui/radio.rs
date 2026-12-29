//! What a radio has near, one below the other. The first row turns it on and off.
use super::cards::draw_card;
use super::recents::{close_place, draw_close};
use super::{colors, Target, Targets};
use crate::lang::{fill, tr};
use crate::radio::{Entry, Kind};
use crate::shell::{Shell, View};
use ratatui::buffer::Buffer;
use ratatui::layout::{Alignment, Rect};
use ratatui::style::Style;
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Paragraph, Widget};

pub fn name(kind: Kind) -> &'static str {
    match kind {
        Kind::Wifi => "Wi-Fi",
        Kind::Bluetooth => "Bluetooth",
    }
}

fn on_or_off(is_on: bool) -> &'static str {
    tr(if is_on { "on" } else { "off" })
}

/// What it is connected to, or whether it is on.
pub fn summary(shell: &Shell, kind: Kind) -> String {
    let connected = shell.radios.entries(kind).iter().find(|entry| entry.is_connected);
    let is_on = shell.radios.state(kind).is_some_and(|state| state.is_on);
    connected.map_or_else(|| on_or_off(is_on).into(), |entry| entry.name.clone())
}

pub fn draw(buffer: &mut Buffer, shell: &Shell, area: Rect, targets: &mut Targets) {
    let View::Radio(kind) = shell.view() else { return };
    Block::new().style(Style::new().bg(colors::BACKGROUND)).render(area, buffer);
    let entries = shell.radios.entries(kind);
    let is_on = shell.radios.state(kind).is_some_and(|state| state.is_on);
    let mut end = area.y;
    for (i, place) in shell.cards().places() {
        let is_selected = i == shell.selected;
        match i.checked_sub(1).and_then(|i| entries.get(i)) {
            None => {
                let target = Target::Switch(kind);
                let inside = draw_card(buffer, place, is_selected, shell.is_pressed(target));
                targets.add(place, target);
                let value = Line::styled(on_or_off(is_on), Style::new().fg(colors::ACCENT));
                draw_row(buffer, inside, Line::styled(name(kind), colors::strong()), value);
            }
            Some(entry) => draw_entry(buffer, shell, kind, entry, place, is_selected, targets),
        }
        end = place.bottom();
    }
    if entries.is_empty() {
        let rest = Rect { y: end, height: area.bottom() - end, ..area };
        let text = vec![Line::default(), Line::from(tr(if is_on { "searching" } else { "radio off" }))];
        Paragraph::new(text)
            .style(Style::new().fg(colors::FAINT))
            .alignment(Alignment::Center)
            .render(rest, buffer);
    }
}

fn draw_entry(
    buffer: &mut Buffer,
    shell: &Shell,
    kind: Kind,
    entry: &Entry,
    place: Rect,
    is_selected: bool,
    targets: &mut Targets,
) {
    let target = Target::Entry(kind, entry.key());
    let mut inside = draw_card(buffer, place, is_selected, shell.is_pressed(target));
    targets.add(place, target);
    if entry.is_known {
        let forget = Target::Forget(kind, entry.key());
        let close = Rect { height: place.height, ..close_place(place) };
        draw_close(buffer, middle(inside), shell.is_pressed(forget));
        targets.add(close, forget);
        inside.width = inside.width.saturating_sub(close.width);
    }
    let mark = if entry.is_connected { "● " } else { "" };
    let name = Line::from(vec![
        Span::styled(mark, Style::new().fg(colors::ACCENT)),
        Span::styled(entry.name.as_str(), colors::strong()),
    ]);
    draw_row(buffer, inside, name, detail(shell, kind, entry));
}

/// How it is, or how much signal it has.
fn detail(shell: &Shell, kind: Kind, entry: &Entry) -> Line<'static> {
    let connecting = shell.radios.connecting(kind).filter(|connecting| connecting.key == entry.key());
    if let Some(connecting) = connecting {
        let text = match &connecting.code {
            Some(code) => fill("write code", &[code]),
            None => tr("connecting").into(),
        };
        return Line::styled(text, Style::new().fg(colors::WARNING));
    }
    if entry.is_connected {
        return Line::styled(tr("connected"), Style::new().fg(colors::ACCENT));
    }
    let lock = if entry.needs_password() { tr("with password") } else { "" };
    let known = if entry.is_known { tr("saved") } else { lock };
    let signal = entry.signal.map_or(String::new(), |percent| format!("  {percent:>3} %"));
    Line::styled(format!("{known}{signal}"), Style::new().fg(colors::FAINT))
}

/// The name on one side, and the value on the other.
fn draw_row(buffer: &mut Buffer, inside: Rect, name: Line, value: Line) {
    let row = middle(inside);
    let row = Rect { x: row.x + 1, width: row.width.saturating_sub(2), ..row };
    let value_width = (value.width() as u16).min(row.width);
    name.render(Rect { width: row.width.saturating_sub(value_width + 1), ..row }, buffer);
    // only its own place, because the style of a line fills it
    value.render(Rect { x: row.right() - value_width, width: value_width, ..row }, buffer);
}

fn middle(inside: Rect) -> Rect {
    Rect { y: inside.y + inside.height / 2, height: inside.height.min(1), ..inside }
}
