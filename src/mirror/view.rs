//! The screen of the device, in the middle of a terminal of any size.
use super::blocks::HalfBlocks;
use super::fit::Fit;
use super::shared::Update;
use super::sixel::Blocks;
use super::Image;
use crate::bare::{blend, Area};
use crate::pictures::{Pixel, Size};

/// How much is seen of a screen that is off, from 0 to 255.
const SEEN_IN_THE_DARK: u8 = 70;
/// Rows that are looked at together, to know where something has really changed.
const STRIP: usize = 16;

pub struct View {
    /// As it is in the device.
    original: Image,
    is_dark: bool,
    /// Something has changed since it was drawn.
    is_new: bool,
    /// As it fits here.
    fitted: Image,
    fit: Fit,
    pen: Pen,
    /// Pixels of a cell, for this pen.
    cell: Size,
    /// The first cell of the image.
    corner: (usize, usize),
}

enum Pen {
    Images(Blocks),
    Letters(HalfBlocks),
}

impl View {
    /// cell: pixels of a cell of the terminal, if it can show images. space: its columns and rows.
    pub fn new(original: Image, is_dark: bool, cell: Option<Size>, space: Size) -> View {
        let pen = cell.map_or(Pen::Letters(HalfBlocks::default()), |cell| Pen::Images(Blocks::new(cell)));
        let cell = cell.unwrap_or(HalfBlocks::CELL);
        let pixels = Size { width: space.width * cell.width, height: space.height * cell.height };
        let fit = Fit::new(original.size, pixels);
        let corner = (
            space.width.saturating_sub(fit.size.width.div_ceil(cell.width)) / 2,
            space.height.saturating_sub(fit.size.height.div_ceil(cell.height)) / 2,
        );
        let mut view =
            View { fitted: Image::new(fit.size), original, is_dark, is_new: true, fit, pen, cell, corner };
        view.fit_again(view.whole());
        view
    }

    /// The same screen in a terminal of another size.
    pub fn resized(self, cell: Option<Size>, space: Size) -> View {
        View::new(self.original, self.is_dark, cell, space)
    }

    fn whole(&self) -> Area {
        Area { x: 0, y: 0, width: self.original.size.width, height: self.original.size.height }
    }

    fn fit_again(&mut self, area: Area) {
        self.fit.update(&self.original, area, &mut self.fitted);
    }

    pub fn apply(&mut self, update: Update) {
        self.is_new |= self.is_dark != update.is_dark;
        self.is_dark = update.is_dark;
        let Some((area, pixels)) = update.change else { return };
        for (strip, lines) in pixels.chunks(area.width * STRIP).enumerate() {
            if let Some(changed) = self.replace(area.x, area.y + strip * STRIP, area.width, lines) {
                self.is_new = true;
                self.fit_again(changed);
            }
        }
    }

    /// Some rows of the original. Returns the part that was not the same.
    fn replace(&mut self, x: usize, top: usize, width: usize, lines: &[Pixel]) -> Option<Area> {
        let mut changed: Option<Area> = None;
        for (y, line) in (top..).zip(lines.chunks_exact(width)) {
            let old = self.original.row_mut(x, y, width);
            let is_other = |(a, b): (&Pixel, &Pixel)| a != b;
            let Some(first) = old.iter().zip(line).position(is_other) else { continue };
            let last = old.iter().zip(line).rposition(is_other).unwrap_or(first);
            old.copy_from_slice(line);
            let part = Area { x: x + first, y, width: last - first + 1, height: 1 };
            changed = Some(changed.map_or(part, |changed| changed.union(part)));
        }
        changed
    }

    /// What has to be written for the terminal to show it.
    pub fn draw(&mut self) -> String {
        if !std::mem::take(&mut self.is_new) {
            return String::new();
        }
        let dark = self.is_dark.then(|| self.darkened());
        let image = dark.as_ref().unwrap_or(&self.fitted);
        match &mut self.pen {
            Pen::Images(blocks) => blocks.draw(image, self.corner),
            Pen::Letters(blocks) => blocks.draw(image, self.corner),
        }
    }

    fn darkened(&self) -> Image {
        let dark = |&pixel: &Pixel| blend(0, pixel, SEEN_IN_THE_DARK);
        Image { size: self.fitted.size, pixels: self.fitted.pixels.iter().map(dark).collect() }
    }

    /// The pixel of the device under a cell. None if it is outside; the nearest, for a finger that was
    /// already on the screen.
    pub fn pixel(&self, (column, row): (u16, u16), is_held: bool) -> Option<(u16, u16)> {
        let place = |cell: u16, corner: usize, pixels: usize, size: usize| {
            let start = (i32::from(cell) - corner as i32) * pixels as i32;
            let is_inside = (0..size as i32).contains(&start);
            (is_inside || is_held).then_some((start + pixels as i32 / 2).clamp(0, size as i32 - 1) as usize)
        };
        let x = place(column, self.corner.0, self.cell.width, self.fit.size.width)?;
        let y = place(row, self.corner.1, self.cell.height, self.fit.size.height)?;
        let (x, y) = self.fit.original(x, y);
        Some((x as u16, y as u16))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const DEVICE: Size = Size { width: 1280, height: 800 };
    const CELL: Option<Size> = Some(Size { width: 10, height: 20 });

    fn view(columns: usize, rows: usize) -> View {
        View::new(Image::new(DEVICE), false, CELL, Size { width: columns, height: rows })
    }

    #[test]
    fn what_is_touched_is_what_is_seen() {
        let exact = view(130, 42);
        assert_eq!(exact.pixel((1, 1), false), Some((5, 10)));
        assert_eq!(exact.pixel((128, 40), false), Some((1275, 790)));
        assert_eq!([exact.pixel((0, 5), false), exact.pixel((5, 41), false)], [None; 2]);
        assert_eq!(exact.pixel((0, 41), true), Some((0, 799)));

        let half = view(64, 99);
        assert_eq!(half.pixel((0, 39), false), Some((11, 21)));
        assert_eq!(half.pixel((63, 58), false), Some((1271, 781)));
    }

    #[test]
    fn only_news_are_written() {
        let mut view = view(64, 20);
        assert!(!view.draw().is_empty() && view.draw().is_empty());
        let area = Area { x: 700, y: 300, width: 2, height: 2 };
        view.apply(Update { is_dark: false, change: Some((area, vec![0xffffff; 4])) });
        assert_eq!(view.draw().matches("\x1bP").count(), 1);
        view.apply(Update { is_dark: true, change: None });
        assert!(!view.draw().is_empty() && view.draw().is_empty());
        assert!(!view.resized(None, Size { width: 80, height: 24 }).draw().is_empty());
    }
}
