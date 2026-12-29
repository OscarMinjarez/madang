//! The volume, over everything else while its buttons are pressed.
use super::{colors, slider, Layer, Targets};
use crate::shell::{Level, Shell};
use ratatui::buffer::Buffer;
use ratatui::layout::{Constraint, Layout, Rect};
use ratatui::style::Style;
use ratatui::text::Line;
use ratatui::widgets::{Block, Widget};

const WIDTH: u16 = 46;
const HEIGHT: u16 = 3;
const ICON_WIDTH: u16 = 5;

pub fn layer(shell: &Shell, whole: Rect, targets: &mut Targets) -> Option<Layer> {
    let width = whole.width.min(WIDTH);
    let x = whole.x + (whole.width - width) / 2;
    let place = Rect { x, y: whole.y + 2, width, height: HEIGHT }.intersection(whole);
    let layer =
        || Layer::new(place, (0.0, 0.0), whole, Some(targets), |buffer, own| draw(buffer, shell, place, own));
    (shell.is_volume_seen() && !place.is_empty()).then(layer)
}

fn draw(buffer: &mut Buffer, shell: &Shell, place: Rect, targets: &mut Targets) {
    Block::new().style(Style::new().bg(colors::BAR)).render(place, buffer);
    let [icon, bar] = Layout::horizontal([Constraint::Length(ICON_WIDTH), Constraint::Fill(1)]).areas(place);
    let middle = Rect { y: icon.y + icon.height / 2, height: 1, ..icon };
    Line::styled("  ♪", colors::strong()).render(middle, buffer);
    slider::draw(buffer, shell, Level::Volume, bar, targets);
}
