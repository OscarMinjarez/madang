//! The cards of a view. If they do not fit they are a sheet that slides behind the bars.
use super::{colors, Layer, Targets};
use crate::shell::Shell;
use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::style::Style;
use ratatui::widgets::{Block, Widget};

type Draw = fn(&mut Buffer, &Shell, Rect, &mut Targets);

/// Returns the sheet, if there is one.
pub fn draw(
    buffer: &mut Buffer,
    shell: &Shell,
    area: Rect,
    targets: &mut Targets,
    draw_cards: Draw,
) -> Option<Layer> {
    if area.is_empty() {
        return None;
    }
    let cards = shell.cards();
    if cards.last_offset() == 0.0 {
        draw_cards(buffer, shell, area, targets);
        return None;
    }
    Block::new().style(Style::new().bg(colors::BACKGROUND)).render(area, buffer);
    let place = cards.sheet();
    // there may be fewer cards than a moment ago
    let shift = -shell.scroll.offset().min(cards.last_offset());
    let mut sheet = Buffer::empty(place);
    let mut own_targets = Targets::default();
    draw_cards(&mut sheet, shell, place, &mut own_targets);
    targets.append(own_targets.moved(shift.round() as i32, area));
    Some(Layer { buffer: sheet, shift: (0.0, shift), clip: area.intersection(place) })
}
