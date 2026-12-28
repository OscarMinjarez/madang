//! Cards in rows: as many as fit, and the rest by scrolling.
use super::colors;
use crate::shell::View;
use ratatui::buffer::Buffer;
use ratatui::layout::{Rect, Size};
use ratatui::style::Style;
use ratatui::widgets::{Block, BorderType, Clear, Widget};

const APP: Size = Size::new(18, 5);
const PROGRAM: Size = Size::new(44, 12);
/// Without room for a border.
const LOW_APP: Size = Size::new(18, 3);
const LOW_PROGRAM: Size = Size::new(44, 3);
/// One below the other.
const SETTING: Size = Size::new(72, 3);
/// With fewer rows than this, the cards are low.
const ROOMY: u16 = 12;

#[derive(Clone, Copy, Debug)]
pub struct Cards {
    area: Rect,
    count: usize,
    pub columns: usize,
    rows_seen: usize,
    pub size: Size,
}

impl Cards {
    pub fn new(area: Rect, view: View, count: usize) -> Cards {
        let is_roomy = area.height >= ROOMY;
        let size = match view {
            View::Settings => SETTING,
            View::Recents if is_roomy => PROGRAM,
            View::Recents => LOW_PROGRAM,
            _ if is_roomy => APP,
            _ => LOW_APP,
        };
        let size = Size::new(size.width.min(area.width).max(1), size.height.min(area.height).max(1));
        Cards {
            area,
            count,
            columns: if view == View::Settings { 1 } else { usize::from(area.width / size.width).max(1) },
            rows_seen: usize::from(area.height / size.height).max(1),
            size,
        }
    }

    /// The position of each card that is seen, and its place.
    pub fn visible(&self, first_row: usize) -> Vec<(usize, Rect)> {
        let first = first_row.min(self.last_first_row()) * self.columns;
        let end = (first + self.columns * self.rows_seen).min(self.count);
        (first..end).map(|i| (i, self.place(i - first))).collect()
    }

    fn place(&self, position: usize) -> Rect {
        let columns = self.columns.min(self.count) as u16;
        // centered, so that both hands reach
        let margin = (self.area.width.saturating_sub(columns * self.size.width)) / 2;
        let (row, column) = ((position / self.columns) as u16, (position % self.columns) as u16);
        Rect {
            x: self.area.x + margin + column * self.size.width,
            y: self.area.y + row * self.size.height,
            width: self.size.width,
            height: self.size.height,
        }
        .intersection(self.area)
    }

    pub fn last_first_row(&self) -> usize {
        self.count.div_ceil(self.columns).saturating_sub(self.rows_seen)
    }

    /// The nearest first row with which this card is seen.
    pub fn first_row_to_see(&self, i: usize, first_row: usize) -> usize {
        let row = i / self.columns;
        first_row.clamp((row + 1).saturating_sub(self.rows_seen), row)
    }
}

/// An empty card. Returns the room inside.
pub fn draw_card(buffer: &mut Buffer, place: Rect, is_selected: bool, is_pressed: bool) -> Rect {
    let background = if is_pressed { colors::PRESSED } else { colors::CARD };
    let border = if is_selected { colors::ACCENT } else { colors::FAINT };
    let has_border = place.height > LOW_APP.height;
    let mut block = Block::new().style(Style::new().bg(background));
    if has_border {
        block = Block::bordered()
            .border_type(BorderType::Rounded)
            .border_style(Style::new().fg(border).bg(colors::BACKGROUND))
            .style(Style::new().bg(background));
    } else if is_selected {
        block = Block::new().style(Style::new().bg(colors::PRESSED));
    }
    let inside = block.inner(place);
    Clear.render(place, buffer);
    block.render(place, buffer);
    inside
}

#[test]
fn every_card_can_be_reached() {
    for (width, height) in [(120, 40), (40, 20), (20, 4), (5, 1), (300, 90)] {
        let area = Rect::new(0, 1, width, height);
        for view in [View::Home, View::Recents, View::Settings] {
            let cards = Cards::new(area, view, 13);
            let mut first_row = 0;
            for i in 0..13 {
                first_row = cards.first_row_to_see(i, first_row);
                let visible = cards.visible(first_row);
                assert!(visible.iter().any(|(j, _)| *j == i), "{width}x{height} {i}");
                assert!(visible.iter().all(|(_, place)| area.union(*place) == area && !place.is_empty()));
            }
        }
    }
}
