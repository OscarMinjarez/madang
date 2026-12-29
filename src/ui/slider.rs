//! The bar of the light and that of the volume: a finger slides on it.
use super::{colors, Target, Targets};
use crate::lang::tr;
use crate::shell::{Level, Shell};
use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::style::Style;
use ratatui::text::Line;
use ratatui::widgets::Widget;

const VALUE_WIDTH: u16 = 7;

/// In the middle row of this place, that can be touched in all of its height.
pub fn draw(buffer: &mut Buffer, shell: &Shell, level: Level, place: Rect, targets: &mut Targets) {
    let middle = Rect { y: place.y + place.height / 2, height: place.height.min(1), ..place };
    let Some(percent) = shell.level(level) else {
        Line::styled(tr("cannot change"), Style::new().fg(colors::FAINT)).render(middle, buffer);
        return;
    };
    let width = place.width.saturating_sub(VALUE_WIDTH);
    let filled = (u32::from(width) * u32::from(percent) / 100) as u16;
    for column in 0..width {
        let (symbol, color) = if column < filled { ("━", colors::ACCENT) } else { ("─", colors::FAINT) };
        let symbol = if column + 1 == filled.max(1) { "●" } else { symbol };
        if middle.height > 0 {
            buffer[(middle.x + column, middle.y)].set_symbol(symbol).set_fg(color);
        }
    }
    let value = Rect { x: middle.x + width, width: middle.width - width, ..middle };
    Line::styled(format!("{percent:>4} %"), Style::new().fg(colors::TEXT)).render(value, buffer);
    targets.add(Rect { width, ..place }, Target::Slider(level));
}
