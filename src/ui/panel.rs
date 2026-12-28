//! The panel that comes from above: the usual settings and the notifications.
use super::recents::{close_place, draw_close};
use super::swipe::draw_displaced;
use super::{brightness, colors, Target, Targets};
use crate::lang::{fill, tr};
use crate::shell::{Notification, Setting, Shell};
use ratatui::buffer::Buffer;
use ratatui::layout::{Alignment, Constraint, Layout, Rect};
use ratatui::style::Style;
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Paragraph, Widget};
use std::time::Duration;

const WIDTH: u16 = 72;
const NOTIFICATION_HEIGHT: u16 = 3;
/// With fewer rows, everything is only one high.
const ROOMY: u16 = 16;

pub fn draw(buffer: &mut Buffer, shell: &Shell, area: Rect, targets: &mut Targets) {
    let place = place(shell, area);
    Block::new().style(Style::new().bg(colors::BAR)).render(place, buffer);
    targets.add(place, Target::PanelBody);

    let button_height = button_height(area);
    let rows = [
        Constraint::Length(button_height),
        Constraint::Length(button_height),
        Constraint::Length(1),
        Constraint::Fill(1),
    ];
    let inside = Rect { x: place.x + 1, width: place.width.saturating_sub(2), ..place };
    let [light, buttons, header, list] = Layout::vertical(rows).areas(inside);
    draw_light(buffer, shell, light, targets);
    draw_buttons(buffer, shell, buttons, targets);
    draw_header(buffer, shell, header, targets);
    draw_list(buffer, shell, list, targets);
}

/// As high as what it has inside, in the middle of a wide screen.
pub fn place(shell: &Shell, area: Rect) -> Rect {
    let count = shell.notifications.list().len().max(1) as u16;
    let wanted = button_height(area) * 2 + 1 + count * NOTIFICATION_HEIGHT;
    let width = area.width.min(WIDTH);
    Rect { x: area.x + (area.width - width) / 2, width, height: area.height.min(wanted), ..area }
}

fn button_height(area: Rect) -> u16 {
    if area.height < ROOMY {
        1
    } else {
        3
    }
}

fn draw_light(buffer: &mut Buffer, shell: &Shell, area: Rect, targets: &mut Targets) {
    let name = format!("☀ {}  ", tr("brightness"));
    let line = Line::styled(name, colors::strong());
    let [label, bar] =
        Layout::horizontal([Constraint::Length(line.width() as u16), Constraint::Fill(1)]).areas(area);
    line.render(Rect { y: label.y + label.height / 2, height: label.height.min(1), ..label }, buffer);
    brightness::draw(buffer, shell, bar, targets);
}

fn draw_buttons(buffer: &mut Buffer, shell: &Shell, area: Rect, targets: &mut Targets) {
    let quiet = Target::Change(Setting::Quiet);
    let buttons = [(tr("quiet"), quiet, shell.settings.is_quiet), (tr("settings"), Target::Settings, false)];
    let places = Layout::horizontal([Constraint::Fill(1); 2]).spacing(1).split(area);
    for ((name, target, is_on), &place) in buttons.into_iter().zip(places.iter()) {
        let background = match (shell.is_pressed(target), is_on) {
            (true, _) => colors::PRESSED,
            (false, true) => colors::ACCENT,
            (false, false) => colors::CARD,
        };
        let style = Style::new().fg(if is_on { colors::BACKGROUND } else { colors::TEXT }).bg(background);
        Block::new().style(style).render(place, buffer);
        let middle = Rect { y: place.y + place.height / 2, height: place.height.min(1), ..place };
        Paragraph::new(name).style(style).alignment(Alignment::Center).render(middle, buffer);
        targets.add(place, target);
    }
}

fn draw_header(buffer: &mut Buffer, shell: &Shell, area: Rect, targets: &mut Targets) {
    if shell.notifications.list().is_empty() {
        return;
    }
    Line::styled(tr("notifications"), Style::new().fg(colors::FAINT)).render(area, buffer);
    let color = if shell.is_pressed(Target::ClearNotifications) { colors::TEXT } else { colors::ACCENT };
    let clear = Line::styled(tr("clear all"), Style::new().fg(color));
    let width = (clear.width() as u16).min(area.width);
    let place = Rect { x: area.right() - width, width, ..area };
    clear.render(place, buffer);
    targets.add(place, Target::ClearNotifications);
}

fn draw_list(buffer: &mut Buffer, shell: &Shell, area: Rect, targets: &mut Targets) {
    let list = shell.notifications.list();
    if list.is_empty() {
        let middle = Rect { y: area.y + area.height / 2, height: area.height.min(1), ..area };
        let text = Paragraph::new(tr("no notifications")).style(Style::new().fg(colors::FAINT));
        text.alignment(Alignment::Center).render(middle, buffer);
    }
    let fits = usize::from(area.height / NOTIFICATION_HEIGHT);
    for (i, notification) in list.iter().take(fits).enumerate() {
        let y = area.y + i as u16 * NOTIFICATION_HEIGHT;
        // the last row of each one separates it from the next
        let place = Rect { y, height: NOTIFICATION_HEIGHT - 1, ..area };
        let target = Target::Notification(notification.id);
        targets.add(place, target);
        targets.add(close_place(place), Target::Dismiss(notification.id));
        let columns = shell.swipe_of(target).unwrap_or(0);
        draw_displaced(buffer, area, place, columns, |card| {
            draw_notification(card, shell, notification, place)
        });
    }
}

fn draw_notification(buffer: &mut Buffer, shell: &Shell, notification: &Notification, place: Rect) {
    let is_pressed = shell.is_pressed(Target::Notification(notification.id));
    let background = if is_pressed { colors::PRESSED } else { colors::CARD };
    Block::new().style(Style::new().bg(background)).render(place, buffer);
    let header = Line::from(vec![
        Span::styled(format!(" {} ", notification.icon), colors::strong().fg(notification.color)),
        Span::styled(notification.name.as_str(), colors::strong()),
        Span::styled(format!("  {}", age(notification.at.elapsed())), Style::new().fg(colors::FAINT)),
    ]);
    let first = Rect { height: 1, ..place };
    header.render(first, buffer);
    let text = Line::styled(format!(" {}", notification.text), Style::new().fg(colors::TEXT));
    text.render(Rect { y: place.y + 1, ..first }, buffer);
    draw_close(buffer, first, shell.is_pressed(Target::Dismiss(notification.id)));
}

fn age(elapsed: Duration) -> String {
    match elapsed.as_secs() / 60 {
        0 => tr("now").into(),
        minutes @ 1..60 => fill("minutes ago", &[&minutes]),
        minutes => fill("hours ago", &[&(minutes / 60)]),
    }
}
