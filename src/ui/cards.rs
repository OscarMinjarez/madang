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
/// The battery and the version.
const SETTINGS_FOOTER: u16 = 4;
/// With fewer rows than this, the cards are low.
const ROOMY: u16 = 12;

#[derive(Clone, Copy, Debug)]
pub struct Cards {
    area: Rect,
    count: usize,
    pub columns: usize,
    pub size: Size,
    /// Rows of text below the last one.
    footer: u16,
    /// They can go beyond the columns.
    can_be_thrown: bool,
}

impl Cards {
    pub fn new(area: Rect, view: View, count: usize) -> Cards {
        let is_roomy = area.height >= ROOMY;
        let is_list = matches!(view, View::Settings | View::Radio(_));
        let size = match view {
            View::Settings | View::Radio(_) => SETTING,
            View::Recents if is_roomy => PROGRAM,
            View::Recents => LOW_PROGRAM,
            _ if is_roomy => APP,
            _ => LOW_APP,
        };
        let size = Size::new(size.width.min(area.width).max(1), size.height.min(area.height).max(1));
        Cards {
            area,
            count,
            columns: if is_list { 1 } else { usize::from(area.width / size.width).max(1) },
            size,
            footer: if view == View::Settings { SETTINGS_FOOTER } else { 0 },
            can_be_thrown: view == View::Recents,
        }
    }

    /// The position of each card, and its place in the sheet.
    pub fn places(&self) -> impl Iterator<Item = (usize, Rect)> + '_ {
        (0..self.count).map(|i| (i, self.place(i)))
    }

    /// All of them, one row below another, although it does not fit. Only as wide as they are: less has to
    /// be moved.
    pub fn sheet(&self) -> Rect {
        let rows = self.count.div_ceil(self.columns) * usize::from(self.size.height);
        let height = rows + usize::from(self.footer);
        let height = height.clamp(self.area.height.into(), usize::from(u16::MAX - self.area.y)) as u16;
        let columns = self.columns.min(self.count) as u16;
        if self.can_be_thrown || columns == 0 {
            return Rect { height, ..self.area };
        }
        Rect { x: self.place(0).x, width: columns * self.size.width, height, ..self.area }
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
    }

    /// The farthest that they can be moved. 0 if they fit.
    pub fn last_offset(&self) -> f32 {
        f32::from(self.sheet().height - self.area.height)
    }

    /// The nearest offset with which this card is seen whole.
    pub fn offset_to_see(&self, i: usize, offset: f32) -> f32 {
        let top = (i / self.columns) as f32 * f32::from(self.size.height);
        let lowest = top + f32::from(self.size.height) - f32::from(self.area.height);
        offset.clamp(lowest.min(top), top).max(0.0)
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
    use crate::radio::Kind;
    for (width, height) in [(120, 40), (40, 20), (20, 4), (5, 1), (300, 90)] {
        let area = Rect::new(0, 1, width, height);
        for view in [View::Home, View::Recents, View::Settings, View::Radio(Kind::Wifi)] {
            let cards = Cards::new(area, view, 13);
            let mut offset = 0.0;
            for i in 0..13 {
                offset = cards.offset_to_see(i, offset);
                assert!(offset <= cards.last_offset());
                let place = cards.place(i);
                assert!(cards.sheet().union(place) == cards.sheet() && !place.is_empty());
                let top = f32::from(place.y) - offset;
                let bottom = top + f32::from(place.height);
                assert!(
                    top >= f32::from(area.top()) && bottom <= f32::from(area.bottom()),
                    "{width}x{height} {i}"
                );
            }
        }
    }
}
