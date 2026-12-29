//! For terminals without images: each cell has two pixels, one over the other.
use super::Image;
use crate::pictures::{Pixel, Size};
use std::fmt::Write;

#[derive(Default)]
pub struct HalfBlocks {
    /// What the terminal already has.
    shown: Option<Image>,
}

impl HalfBlocks {
    /// The pixels of a cell.
    pub const CELL: Size = Size { width: 1, height: 2 };

    /// (left, top): the cell where the image starts, from 0.
    pub fn draw(&mut self, image: &Image, (left, top): (usize, usize)) -> String {
        let mut output = String::new();
        let Size { width, height } = image.size;
        for row in 0..height.div_ceil(2) {
            let mut next = None;
            for x in 0..width {
                let cell = pair(image, x, row);
                if self.shown.as_ref().is_some_and(|shown| pair(shown, x, row) == cell) {
                    continue;
                }
                if next != Some(x) {
                    let _ = write!(output, "\x1b[{};{}H", top + row + 1, left + x + 1);
                }
                next = Some(x + 1);
                let [[_, a, b, c], [_, d, e, f]] = [cell.0, cell.1].map(Pixel::to_be_bytes);
                let _ = write!(output, "\x1b[38;2;{a};{b};{c};48;2;{d};{e};{f}m▀");
            }
        }
        if !output.is_empty() {
            output.push_str("\x1b[0m");
        }
        self.shown = Some(image.clone());
        output
    }
}

fn pair(image: &Image, x: usize, row: usize) -> (Pixel, Pixel) {
    let below = row * 2 + 1;
    (image.row(x, row * 2, 1)[0], if below < image.size.height { image.row(x, below, 1)[0] } else { 0 })
}

#[test]
fn only_what_has_changed() {
    let mut image = Image { size: Size { width: 2, height: 3 }, pixels: vec![1, 2, 3, 4, 5, 6] };
    let mut blocks = HalfBlocks::default();
    assert_eq!(blocks.draw(&image, (0, 0)).matches('▀').count(), 4);
    assert_eq!(blocks.draw(&image, (0, 0)), "");
    image.pixels[5] = 0xff0000;
    assert_eq!(blocks.draw(&image, (3, 1)), "\x1b[3;5H\x1b[38;2;255;0;0;48;2;0;0;0m▀\x1b[0m");
}
