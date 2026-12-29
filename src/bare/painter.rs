//! Draws cells of text on the screen, as a terminal does.
use super::canvas::{Canvas, Pens};
use super::font::Letters;
use super::framebuffer::Framebuffer;
use super::geometry::{Area, Geometry};
use super::palette;
use super::sheets::Sheet;
use crate::config::TextSize;
use crate::mirror::Shared;
use crate::pictures::{self, Gallery};
use crate::ui::Layer;
use ratatui::backend::{Backend, ClearType, WindowSize};
use ratatui::buffer::Cell;
use ratatui::layout::{Position, Size};
use std::io;
use std::ops::Range;
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::Arc;

/// Rows on a screen that does not say how large it is.
const USUAL_ROWS: usize = 32;
const SMALLEST: usize = 8;

/// Which cell is under a finger.
#[derive(Clone)]
pub struct Glass {
    geometry: Geometry,
    /// Its width and its height, together so that they always match.
    cell: Arc<AtomicU32>,
}

pub struct Painter {
    screen: Framebuffer,
    /// What is on it, also for whoever looks at it from a terminal.
    shared: Arc<Shared>,
    glass: Glass,
    pens: Pens,
    /// Everything, except what slides over it.
    image: Canvas,
    sheets: Vec<Sheet>,
    /// Both together.
    whole: Canvas,
    cells: Vec<Cell>,
    size: Size,
    cursor: Position,
    has_cursor: bool,
    /// Where it is drawn now.
    drawn_cursor: Option<Position>,
    /// What has not been sent yet.
    changed: Option<Area>,
}

impl Glass {
    /// The place comes in fractions of the glass.
    pub fn cell(&self, x: i64, y: i64) -> (u16, u16) {
        let (x, y) = self.geometry.point(x, y);
        self.cell_at(x, y)
    }

    /// The row, and which part of it.
    pub fn exact_row(&self, x: i64, y: i64) -> f32 {
        let [_, _, _, height] = self.cell.load(Ordering::Relaxed).to_be_bytes();
        self.geometry.point(x, y).1 as f32 / f32::from(height.max(1))
    }

    /// The one that is seen at this pixel.
    pub fn cell_at(&self, x: usize, y: usize) -> (u16, u16) {
        let [_, width, _, height] = self.cell.load(Ordering::Relaxed).to_be_bytes().map(usize::from);
        ((x / width.max(1)) as u16, (y / height.max(1)) as u16)
    }
}

impl Painter {
    pub fn new(screen: Framebuffer, shared: Arc<Shared>, text: TextSize) -> Painter {
        let (width, height) = screen.geometry.size();
        let glass = Glass { geometry: screen.geometry, cell: Arc::default() };
        let mut painter = Painter {
            screen,
            shared,
            glass,
            pens: Pens {
                letters: Letters::new(SMALLEST),
                gallery: Gallery::new(pictures::Size { width: SMALLEST, height: SMALLEST }),
            },
            image: Canvas::new(width, height),
            sheets: vec![],
            whole: Canvas::new(width, height),
            cells: vec![],
            size: Size::default(),
            cursor: Position::ORIGIN,
            has_cursor: false,
            drawn_cursor: None,
            changed: None,
        };
        painter.set_text_size(text);
        painter
    }

    pub fn glass(&self) -> Glass {
        self.glass.clone()
    }

    /// The images that can be written as letters.
    pub fn gallery(&self) -> Gallery {
        self.pens.gallery.clone()
    }

    /// Everything has to be drawn again.
    pub fn set_text_size(&mut self, text: TextSize) {
        let (width, height) = self.screen.geometry.size();
        let wanted = match self.screen.pixels_per_millimeter {
            Some(pixels) => text.millimeters() * pixels,
            None => {
                width.min(height) as f64 / USUAL_ROWS as f64 * text.millimeters()
                    / TextSize::Normal.millimeters()
            }
        };
        self.pens.letters = Letters::new((wanted.round() as usize).clamp(SMALLEST, 200));
        let cell = pictures::Size { width: self.pens.letters.width, height: self.pens.letters.height };
        let bytes = [0, cell.width as u8, 0, cell.height as u8];
        self.glass.cell.store(u32::from_be_bytes(bytes), Ordering::Relaxed);
        self.pens.gallery.set_cell(cell);
        self.sheets.clear();
        self.size = Size::new((width / cell.width) as u16, (height / cell.height) as u16);
        self.erase();
    }

    fn erase(&mut self) {
        self.image.pixels.fill(palette::BACKGROUND);
        self.cells = vec![Cell::default(); usize::from(self.size.width) * usize::from(self.size.height)];
        self.drawn_cursor = None;
        self.changed = Some(self.image.whole());
    }

    fn index(&self, place: Position) -> Option<usize> {
        let is_inside = place.x < self.size.width && place.y < self.size.height;
        is_inside.then(|| usize::from(place.y) * usize::from(self.size.width) + usize::from(place.x))
    }

    fn paint(&mut self, place: Position, is_cursor: bool) {
        let Some(index) = self.index(place) else { return };
        let area = self.image.paint(&mut self.pens, &self.cells[index], place.into(), is_cursor);
        self.changed = Some(self.changed.map_or(area, |changed| changed.union(area)));
    }

    /// Everything that has changed, with what slides over the rest where it is now.
    pub fn show(&mut self, layers: Vec<Layer>) {
        let mut areas = self.replace_sheets(layers);
        areas.extend(self.changed.take());
        // a list is wider and higher than the sheet that was there, or the other way around
        let whole = areas.iter().copied().reduce(Area::union);
        if let Some(whole) = whole.filter(|whole| areas.contains(whole)) {
            areas = vec![whole];
        }
        let rows = areas.into_iter().map(|area| self.compose(area));
        let rows = rows.reduce(|all, rows| all.start.min(rows.start)..all.end.max(rows.end));
        let Some(rows) = rows else { return };
        self.screen.wait_for_turn();
        self.shared.read(|glass| self.screen.show(glass, rows));
    }

    /// Returns where something may be different.
    fn replace_sheets(&mut self, layers: Vec<Layer>) -> Vec<Area> {
        let before: Vec<Area> = self.sheets.iter().filter_map(Sheet::visible).collect();
        let mut old = std::mem::take(&mut self.sheets);
        self.sheets = layers.into_iter().map(|layer| Sheet::new(layer, &mut old, &mut self.pens)).collect();
        let now: Vec<Area> = self.sheets.iter().filter_map(Sheet::visible).collect();
        // where one was, and where it is, are almost the same place
        let pair = |i: usize| match (before.get(i), now.get(i)) {
            (Some(&before), Some(&now)) => before.union(now),
            (before, now) => *before.or(now).expect("there is one of the two"),
        };
        (0..before.len().max(now.len())).map(pair).collect()
    }

    /// Puts it together, ready to be sent. Returns its rows on the glass.
    fn compose(&mut self, area: Area) -> Range<usize> {
        let canvas = if self.sheets.is_empty() {
            &mut self.image
        } else {
            let is_covered = |sheet: &Sheet| sheet.visible().is_some_and(|visible| visible.contains(area));
            let first = self.sheets.iter().rposition(is_covered);
            if first.is_none() {
                self.whole.copy(&self.image, (0, 0), area);
            }
            // what is behind one that covers everything is not seen
            let seen = &self.sheets[first.unwrap_or(0)..];
            seen.iter().for_each(|sheet| sheet.copy_to(&mut self.whole, area));
            &mut self.whole
        };
        let letters = &self.pens.letters;
        let cells =
            (usize::from(self.size.width) * letters.width, usize::from(self.size.height) * letters.height);
        let area = canvas.extend(area, cells);
        self.shared.show(&canvas.pixels, area)
    }
}

impl Backend for Painter {
    type Error = io::Error;

    fn draw<'a, I>(&mut self, content: I) -> io::Result<()>
    where
        I: Iterator<Item = (u16, u16, &'a Cell)>,
    {
        for (x, y, cell) in content {
            let place = Position::new(x, y);
            if let Some(index) = self.index(place) {
                self.cells[index] = cell.clone();
                self.paint(place, false);
            }
        }
        Ok(())
    }

    fn hide_cursor(&mut self) -> io::Result<()> {
        self.has_cursor = false;
        Ok(())
    }

    fn show_cursor(&mut self) -> io::Result<()> {
        self.has_cursor = true;
        Ok(())
    }

    fn get_cursor_position(&mut self) -> io::Result<Position> {
        Ok(self.cursor)
    }

    fn set_cursor_position<P: Into<Position>>(&mut self, position: P) -> io::Result<()> {
        self.cursor = position.into();
        Ok(())
    }

    fn clear(&mut self) -> io::Result<()> {
        self.erase();
        Ok(())
    }

    /// Only everything is ever cleared.
    fn clear_region(&mut self, _: ClearType) -> io::Result<()> {
        self.clear()
    }

    fn size(&self) -> io::Result<Size> {
        Ok(self.size)
    }

    fn window_size(&mut self) -> io::Result<WindowSize> {
        let (width, height) = self.screen.geometry.size();
        Ok(WindowSize { columns_rows: self.size, pixels: Size::new(width as u16, height as u16) })
    }

    fn flush(&mut self) -> io::Result<()> {
        if let Some(before) = self.drawn_cursor.take() {
            self.paint(before, false);
        }
        if self.has_cursor {
            self.paint(self.cursor, true);
            self.drawn_cursor = Some(self.cursor);
        }
        // it is sent together with the layers
        Ok(())
    }
}
