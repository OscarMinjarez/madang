//! Writes an image with its real pixels, in the format of the images of terminals. It is cut in blocks that
//! start on whole cells, and only those that have changed are written.
use super::Image;
use crate::pictures::{Pixel, Size};
use std::collections::{HashMap, HashSet};
use std::fmt::Write;

const BAND: usize = 6;
/// An image can have 256.
const MAX_COLORS: usize = 250;
/// Of those, the ones that stay as they are when there are too many.
const EXACT_COLORS: usize = 64;
const BLOCK_COLUMNS: usize = 16;

pub struct Blocks {
    /// Pixels of a cell of the terminal.
    cell: Size,
    /// It ends at the same time as a cell and as a band.
    block: Size,
    /// What the terminal already has.
    shown: Option<Image>,
}

struct Rectangle {
    x: usize,
    y: usize,
    size: Size,
}

impl Blocks {
    pub fn new(cell: Size) -> Blocks {
        let height = (1..).map(|rows| rows * cell.height).find(|height| height % BAND == 0);
        let block = Size { width: cell.width * BLOCK_COLUMNS, height: height.unwrap_or(cell.height * BAND) };
        Blocks { cell, block, shown: None }
    }

    /// (left, top): the cell where the image starts, from 0.
    pub fn draw(&mut self, image: &Image, (left, top): (usize, usize)) -> String {
        let mut output = String::new();
        for y in (0..image.size.height).step_by(self.block.height) {
            let height = self.block.height.min(image.size.height - y);
            let starts: Vec<usize> = (0..image.size.width).step_by(self.block.width).collect();
            let has_changed = |&x: &usize| {
                let width = self.block.width.min(image.size.width - x);
                let is_same =
                    |shown: &Image| (y..y + height).all(|y| shown.row(x, y, width) == image.row(x, y, width));
                !self.shown.as_ref().is_some_and(is_same)
            };
            // those that go together are only one image
            for group in starts.chunk_by(|a, b| has_changed(a) == has_changed(b)) {
                let (Some(&x), Some(last)) = (group.first().filter(|x| has_changed(x)), group.last()) else {
                    continue;
                };
                let width = (last + self.block.width).min(image.size.width) - x;
                let (column, row) = (left + x / self.cell.width, top + y / self.cell.height);
                let _ = write!(output, "\x1b[{};{}H", row + 1, column + 1);
                encode(image, &Rectangle { x, y, size: Size { width, height } }, &mut output);
            }
        }
        match &mut self.shown {
            Some(shown) => shown.pixels.copy_from_slice(&image.pixels),
            None => self.shown = Some(image.clone()),
        }
        output
    }
}

fn encode(image: &Image, part: &Rectangle, output: &mut String) {
    let Size { width, height } = part.size;
    let rows: Vec<&[Pixel]> = (part.y..part.y + height).map(|y| image.row(part.x, y, width)).collect();
    let numbered = (0..8).map(|lost_bits| Numbered::new(&rows, lost_bits));
    let Some(numbered) = numbered.into_iter().find(|numbered| numbered.colors.len() <= MAX_COLORS) else {
        return;
    };
    let _ = write!(output, "\x1bP0;1;0q\"1;1;{width};{height}");
    write_colors(&numbered.colors, output);
    for (i, band) in numbered.pixels.chunks(width * BAND).enumerate() {
        if i > 0 {
            output.push('-');
        }
        write_band(band, width, numbered.colors.len(), output);
    }
    output.push_str("\x1b\\");
}

/// An image where each pixel is the number of its color.
struct Numbered {
    colors: Vec<Pixel>,
    pixels: Vec<u16>,
}

impl Numbered {
    /// Without the last bits, colors that are alike become the same. Those that are seen the most stay as
    /// they are: a background has to be the same in all the blocks.
    fn new(rows: &[&[Pixel]], lost_bits: u32) -> Numbered {
        let exact = if lost_bits > 0 { most_used(rows) } else { HashSet::new() };
        let mut numbers: HashMap<Pixel, u16> = HashMap::new();
        let mut numbered = Numbered { colors: vec![], pixels: vec![] };
        for run in rows.iter().flat_map(|row| row.chunk_by(|a, b| a == b)) {
            let is_exact = lost_bits == 0 || exact.contains(&run[0]);
            let color = if is_exact { run[0] } else { without_bits(run[0], lost_bits) };
            let number = *numbers.entry(color).or_insert_with(|| {
                numbered.colors.push(color);
                numbered.colors.len() as u16 - 1
            });
            numbered.pixels.extend(std::iter::repeat_n(number, run.len()));
        }
        numbered
    }
}

fn most_used(rows: &[&[Pixel]]) -> HashSet<Pixel> {
    let mut counts: HashMap<Pixel, usize> = HashMap::new();
    for run in rows.iter().flat_map(|row| row.chunk_by(|a, b| a == b)) {
        *counts.entry(run[0]).or_default() += run.len();
    }
    let mut counts: Vec<(usize, Pixel)> = counts.into_iter().map(|(color, count)| (count, color)).collect();
    counts.sort_unstable_by(|a, b| b.cmp(a));
    counts.into_iter().take(EXACT_COLORS).map(|(_, color)| color).collect()
}

/// In the middle of those that become the same.
fn without_bits(color: Pixel, lost_bits: u32) -> Pixel {
    let half = (1 << lost_bits) / 2;
    let channel = |shift: u32| (((color >> shift & 255) >> lost_bits << lost_bits) + half).min(255) << shift;
    channel(16) | channel(8) | channel(0)
}

/// The format wants them from 0 to 100.
fn write_colors(colors: &[Pixel], output: &mut String) {
    for (number, &color) in colors.iter().enumerate() {
        let [red, green, blue] = [16, 8, 0].map(|shift| ((color >> shift & 255) * 100 + 127) / 255);
        let _ = write!(output, "#{number};2;{red};{green};{blue}");
    }
}

/// Six rows, color by color: each letter says which of the six pixels of a column have it.
fn write_band(band: &[u16], width: usize, color_count: usize, output: &mut String) {
    let mut masks = vec![0u8; color_count * width];
    let mut used = vec![];
    let mut is_used = vec![false; color_count];
    for (i, &color) in band.iter().enumerate() {
        let color = usize::from(color);
        if !std::mem::replace(&mut is_used[color], true) {
            used.push(color);
        }
        masks[color * width + i % width] |= 1 << (i / width);
    }
    for (i, &color) in used.iter().enumerate() {
        if i > 0 {
            output.push('$'); // back to the start of the band
        }
        let _ = write!(output, "#{color}");
        let row = &masks[color * width..][..width];
        let end = row.iter().rposition(|&mask| mask != 0).map_or(0, |last| last + 1);
        for run in row[..end].chunk_by(|a, b| a == b) {
            let letter = char::from(b'?' + run[0]);
            if run.len() > 3 {
                let _ = write!(output, "!{}{letter}", run.len());
            } else {
                output.extend(std::iter::repeat_n(letter, run.len()));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pictures::decode;

    const CELL: Size = Size { width: 10, height: 20 };

    /// What a terminal would do with it.
    fn draw_on(screen: &mut Image, output: &str) -> usize {
        let images = output.split("\x1b[").skip(1).map(|part| {
            let (place, image) = part.split_once('H').unwrap();
            let (row, column) = place.split_once(';').unwrap();
            let corner = |cell: &str, size: usize| (cell.parse::<usize>().unwrap() - 1) * size;
            let (left, top) = (corner(column, CELL.width), corner(row, CELL.height));
            let data = image.split_once('q').unwrap().1.strip_suffix("\x1b\\").unwrap();
            let picture = decode(data.as_bytes()).unwrap();
            for (y, line) in picture.pixels.chunks_exact(picture.size.width).enumerate() {
                screen.row_mut(left, top + y, line.len()).copy_from_slice(line);
            }
        });
        images.count()
    }

    #[test]
    fn the_terminal_shows_the_same() {
        let size = Size { width: 405, height: 211 };
        let colors = [0, 0xffffff, 0xff0000, 0x00ff00];
        let pixels = (0..size.width * size.height).map(|i| colors[(i / 7 + i / size.width / 5) % 4]);
        let mut image = Image { size, pixels: pixels.collect() };
        let mut screen = Image::new(size);
        let mut blocks = Blocks::new(CELL);
        assert_eq!(draw_on(&mut screen, &blocks.draw(&image, (0, 0))), 4);
        assert!(screen.pixels == image.pixels);
        assert_eq!(blocks.draw(&image, (0, 0)), "");

        image.row_mut(400, 210, 5).fill(0x0000ff);
        assert_eq!(draw_on(&mut screen, &blocks.draw(&image, (0, 0))), 1);
        assert!(screen.pixels == image.pixels);
    }

    #[test]
    fn a_photo_has_fewer_colors() {
        let size = Size { width: 160, height: 60 };
        let photo = (0..9600u32).map(|i| if i % 2 == 0 { 0x333333 } else { i.wrapping_mul(2654435761) >> 8 });
        let image = Image { size, pixels: photo.collect() };
        let mut screen = Image::new(size);
        draw_on(&mut screen, &Blocks::new(CELL).draw(&image, (0, 0)));
        assert!(screen.pixels.iter().step_by(2).all(|&pixel| pixel == 0x333333));
    }
}
