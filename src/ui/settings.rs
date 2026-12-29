//! The settings: each touch changes to the next value.
use super::cards::draw_card;
use super::{colors, radio, slider, Target, Targets};
use crate::config::{KeyboardMode, TextSize};
use crate::lang::{fill, tr, Language};
use crate::shell::{Level, Setting, Shell};
use ratatui::buffer::Buffer;
use ratatui::layout::{Alignment, Constraint, Layout, Rect};
use ratatui::style::Style;
use ratatui::text::Line;
use ratatui::widgets::{Block, Paragraph, Widget};

pub fn draw(buffer: &mut Buffer, shell: &Shell, area: Rect, targets: &mut Targets) {
    Block::new().style(Style::new().bg(colors::BACKGROUND)).render(area, buffer);
    let mut end = area.y;
    let rows = shell.setting_rows();
    for (i, place) in shell.cards().places() {
        let setting = rows[i];
        let target = Target::Change(setting);
        let inside = draw_card(buffer, place, i == shell.selected, shell.is_pressed(target));
        targets.add(place, target);
        draw_setting(buffer, shell, setting, inside, targets);
        end = place.bottom();
    }
    let rest = Rect { y: end, height: area.bottom() - end, ..area };
    Paragraph::new(about(shell))
        .style(Style::new().fg(colors::FAINT))
        .alignment(Alignment::Center)
        .render(rest, buffer);
}

fn draw_setting(buffer: &mut Buffer, shell: &Shell, setting: Setting, inside: Rect, targets: &mut Targets) {
    let row = Rect { y: inside.y + inside.height / 2, height: inside.height.min(1), ..inside };
    let [_, name, value, _] = Layout::horizontal([
        Constraint::Length(1),
        Constraint::Fill(1),
        Constraint::Fill(1),
        Constraint::Length(1),
    ])
    .areas(row);
    let (label, text) = texts(shell, setting);
    Line::styled(label, colors::strong()).render(name, buffer);
    if let Setting::Level(level) = setting {
        slider::draw(buffer, shell, level, Rect { y: inside.y, height: inside.height, ..value }, targets);
    } else {
        Line::styled(text, Style::new().fg(colors::ACCENT)).right_aligned().render(value, buffer);
    }
}

/// Its name and its value.
fn texts(shell: &Shell, setting: Setting) -> (&'static str, String) {
    let settings = &shell.settings;
    let (name, value) = match setting {
        Setting::Level(Level::Brightness) => ("brightness", ""),
        Setting::Level(Level::Volume) => ("volume", ""),
        Setting::Radio(kind) => return (radio::name(kind), radio::summary(shell, kind)),
        Setting::Keyboard => (
            "screen keyboard",
            match settings.keyboard {
                KeyboardMode::Automatic => tr("keyboard auto"),
                KeyboardMode::Always => tr("always"),
                KeyboardMode::Never => tr("never"),
            },
        ),
        Setting::Quiet => ("quiet", if settings.is_quiet { tr("yes") } else { tr("no") }),
        Setting::Language => ("language", settings.language.map_or(tr("system language"), Language::name)),
        Setting::TextSize => (
            "text size",
            match settings.text {
                TextSize::Small => tr("small"),
                TextSize::Normal => tr("normal"),
                TextSize::Large => tr("large"),
            },
        ),
        Setting::Sleep => {
            let after = |minutes| fill("after minutes", &[&minutes]);
            return (tr("sleep after"), settings.sleep_after.map_or(tr("never").into(), after));
        }
    };
    (tr(name), value.into())
}

/// What cannot be changed.
fn about(shell: &Shell) -> Vec<Line<'static>> {
    let battery = match shell.status.battery {
        Some(battery) if battery.is_charging => fill("charging", &[&battery.percent]),
        Some(battery) => format!("{} %", battery.percent),
        None => tr("no battery").into(),
    };
    vec![
        Line::default(),
        Line::from(format!("{}: {battery}", tr("battery"))),
        Line::from(format!("{}: Madang {}", tr("version"), env!("CARGO_PKG_VERSION"))),
    ]
}
