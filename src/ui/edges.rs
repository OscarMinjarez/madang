//! The arrow that comes with a finger from a side: lifting it goes back.
use super::colors;
use super::layers::Layer;
use crate::shell::{Edge, Shell};
use ratatui::layout::{Alignment, Rect};
use ratatui::style::Style;
use ratatui::widgets::{Block, Paragraph, Widget};

const WIDTH: u16 = 6;
const HEIGHT: u16 = 3;

pub fn layer(shell: &Shell, whole: Rect) -> Option<Layer> {
    let shown = shell.curtains.back.shown();
    let (edge, row) = shell.curtains.back_place;
    if shown == 0.0 || whole.width < WIDTH || whole.height < HEIGHT {
        return None;
    }
    let hidden = (1.0 - shown) * f32::from(WIDTH);
    let (x, columns) = if edge == Edge::Left { (whole.x, -hidden) } else { (whole.right() - WIDTH, hidden) };
    let y = row.saturating_sub(HEIGHT / 2).min(whole.bottom() - HEIGHT);
    let place = Rect { x, y, width: WIDTH, height: HEIGHT };
    let style = Style::new().fg(colors::BACKGROUND).bg(colors::ACCENT);
    Some(Layer::new(place, (columns, 0.0), whole, None, |buffer, _| {
        Block::new().style(style).render(place, buffer);
        let middle = Rect { y: y + HEIGHT / 2, height: 1, ..place };
        Paragraph::new("◁").style(style).alignment(Alignment::Center).render(middle, buffer);
    }))
}
