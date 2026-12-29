//! An image where cells of text are drawn.
use super::font::Letters;
use super::framebuffer::Pixel;
use super::geometry::Area;
use super::palette;
use crate::pictures::{Gallery, Picture, TRANSPARENT};
use ratatui::buffer::Cell;
use ratatui::style::Modifier;

pub struct Canvas {
    pub width: usize,
    pub height: usize,
    pub pixels: Vec<Pixel>,
}

/// What is needed for drawing any cell.
pub struct Pens {
    pub letters: Letters,
    pub gallery: Gallery,
}

impl Canvas {
    pub fn new(width: usize, height: usize) -> Canvas {
        Canvas { width, height, pixels: vec![palette::BACKGROUND; width * height] }
    }

    pub fn whole(&self) -> Area {
        Area { x: 0, y: 0, width: self.width, height: self.height }
    }

    /// In this column and row. Returns what has changed.
    pub fn paint(
        &mut self,
        pens: &mut Pens,
        cell: &Cell,
        (column, row): (u16, u16),
        is_cursor: bool,
    ) -> Area {
        let (cell_width, height) = (pens.letters.width, pens.letters.height);
        let x = usize::from(column) * cell_width;
        let columns = ((self.width - x) / cell_width).min(symbol_width(cell).clamp(1, 2));
        let area = Area { x, y: usize::from(row) * height, width: cell_width * columns, height };
        let letter = cell.symbol().chars().next().unwrap_or(' ');
        let (text, background) = colors(cell, is_cursor);
        let coverage = pens.letters.get(letter, cell.modifier.contains(Modifier::BOLD), columns);
        let underline = cell.modifier.contains(Modifier::UNDERLINED).then(|| height - (height / 12).max(1));
        for (y, coverage) in coverage.chunks_exact(area.width).enumerate() {
            for (pixel, &amount) in self.line(area, y).iter_mut().zip(coverage) {
                let amount = if underline == Some(y) { 255 } else { amount };
                *pixel = palette::blend(background, text, amount);
            }
        }
        if let Some(piece) = pens.gallery.piece(letter) {
            self.paint_piece(&piece, area);
        }
        area
    }

    /// Stretched, if the size of the letters has changed since it was made.
    fn paint_piece(&mut self, piece: &Picture, area: Area) {
        for y in 0..area.height {
            let source = &piece.pixels[y * piece.size.height / area.height * piece.size.width..];
            for (x, target) in self.line(area, y).iter_mut().enumerate() {
                let pixel = source[x * piece.size.width / area.width];
                if pixel != TRANSPARENT {
                    *target = pixel;
                }
            }
        }
    }

    fn line(&mut self, area: Area, y: usize) -> &mut [Pixel] {
        let start = (area.y + y) * self.width + area.x;
        &mut self.pixels[start..start + area.width]
    }

    /// The cells do not reach the border of the screen: what is beyond is as the last pixel. Returns the
    /// area with what has changed there.
    pub fn extend(&mut self, area: Area, (right, bottom): (usize, usize)) -> Area {
        let mut area = area;
        if area.x + area.width >= right {
            for line in self.pixels.chunks_exact_mut(self.width).skip(area.y).take(area.height) {
                let last = line[right - 1];
                line[right..].fill(last);
            }
            area.width = self.width - area.x;
        }
        if area.y + area.height >= bottom {
            let last = (bottom - 1) * self.width + area.x;
            for y in bottom..self.height {
                self.pixels.copy_within(last..last + area.width, y * self.width + area.x);
            }
            area.height = self.height - area.y;
        }
        area
    }

    /// The part of another one, whose corner is at this place, that falls inside of the area.
    pub fn copy(&mut self, source: &Canvas, (left, top): (i32, i32), area: Area) {
        let Some(area) = placed(source.whole(), (left, top), area) else { return };
        for y in 0..area.height {
            let start_x = (area.x as i32 - left) as usize;
            let start = ((area.y + y) as i32 - top) as usize * source.width + start_x;
            self.line(area, y).copy_from_slice(&source.pixels[start..start + area.width]);
        }
    }
}

/// What is seen of an area, moved to this place, through another. None if it is nothing.
pub fn placed(area: Area, (left, top): (i32, i32), clip: Area) -> Option<Area> {
    let cut = |start: i32, size: usize, clip_start: usize, clip_size: usize| {
        let from = start.max(clip_start as i32);
        let to = (start + size as i32).min((clip_start + clip_size) as i32);
        (to > from).then_some((from as usize, (to - from) as usize))
    };
    let (x, width) = cut(area.x as i32 + left, area.width, clip.x, clip.width)?;
    let (y, height) = cut(area.y as i32 + top, area.height, clip.y, clip.height)?;
    Some(Area { x, y, width, height })
}

/// Of the text and of the background.
fn colors(cell: &Cell, is_cursor: bool) -> (Pixel, Pixel) {
    let (text, background) = (palette::text(cell.fg), palette::background(cell.bg));
    let text =
        if cell.modifier.contains(Modifier::DIM) { palette::blend(background, text, 140) } else { text };
    if cell.modifier.contains(Modifier::REVERSED) != is_cursor {
        (background, text)
    } else {
        (text, background)
    }
}

fn symbol_width(cell: &Cell) -> usize {
    ratatui::text::Span::raw(cell.symbol()).width()
}

#[test]
fn the_border_is_as_the_last_pixel() {
    let mut canvas = Canvas { width: 3, height: 3, pixels: vec![1, 2, 0, 3, 4, 0, 0, 0, 0] };
    let area = canvas.extend(Area { x: 1, y: 0, width: 1, height: 2 }, (2, 2));
    assert_eq!(canvas.pixels, [1, 2, 2, 3, 4, 4, 0, 4, 4]);
    assert_eq!(area, Area { x: 1, y: 0, width: 2, height: 3 });
}

#[test]
fn what_is_outside_is_not_copied() {
    let mut canvas = Canvas { width: 4, height: 3, pixels: vec![0; 12] };
    let source = Canvas { width: 2, height: 2, pixels: vec![1, 2, 3, 4] };
    canvas.copy(&source, (-1, 2), canvas.whole());
    canvas.copy(&source, (2, -1), Area { x: 3, y: 0, width: 1, height: 3 });
    canvas.copy(&source, (9, 0), canvas.whole());
    assert_eq!(canvas.pixels, [0, 0, 0, 4, 0, 0, 0, 0, 2, 0, 0, 0]);
}
