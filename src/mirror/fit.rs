//! Makes an image smaller, so that it fits: each pixel is the average of those that it covers, and thus the
//! letters can still be read.
use super::Image;
use crate::bare::Area;
use crate::pictures::{Pixel, Size};
use std::ops::Range;

/// The parts of a pixel add up to this.
const WHOLE: usize = 256;

pub struct Fit {
    pub size: Size,
    columns: Axis,
    rows: Axis,
}

/// For each new pixel, the first old one that it covers and how much of each one of them.
struct Axis {
    from: usize,
    parts: Vec<(usize, Vec<u32>)>,
}

impl Fit {
    /// With the same shape, inside of this space. It is never larger than the original.
    pub fn new(from: Size, space: Size) -> Fit {
        let is_wide = space.width * from.height <= space.height * from.width;
        let size = if space.width >= from.width && space.height >= from.height {
            from
        } else if is_wide {
            Size { width: space.width, height: from.height * space.width / from.width }
        } else {
            Size { width: from.width * space.height / from.height, height: space.height }
        };
        let size = Size { width: size.width.max(1), height: size.height.max(1) };
        Fit { size, columns: Axis::new(from.width, size.width), rows: Axis::new(from.height, size.height) }
    }

    /// Makes again what this area of the original covers.
    pub fn update(&self, original: &Image, area: Area, result: &mut Image) {
        let columns = self.columns.covered(area.x..area.x + area.width);
        let is_same = original.size == self.size;
        for y in self.rows.covered(area.y..area.y + area.height) {
            if is_same {
                result.row_mut(area.x, y, area.width).copy_from_slice(original.row(area.x, y, area.width));
                continue;
            }
            for x in columns.clone() {
                result.pixels[y * self.size.width + x] = self.pixel(original, x, y);
            }
        }
    }

    fn pixel(&self, original: &Image, x: usize, y: usize) -> Pixel {
        let ((left, across), (top, down)) = (&self.columns.parts[x], &self.rows.parts[y]);
        let mut sums = [0; 3];
        for (row, down) in down.iter().enumerate() {
            for (&pixel, across) in original.row(*left, top + row, across.len()).iter().zip(across) {
                for (sum, shift) in sums.iter_mut().zip([16, 8, 0]) {
                    *sum += (pixel >> shift & 255) * across * down;
                }
            }
        }
        let [red, green, blue] = sums.map(|sum| (sum + (WHOLE * WHOLE / 2) as u32) / (WHOLE * WHOLE) as u32);
        red << 16 | green << 8 | blue
    }

    /// The pixel of the original that is seen in this one.
    pub fn original(&self, x: usize, y: usize) -> (usize, usize) {
        (self.columns.original(x), self.rows.original(y))
    }
}

impl Axis {
    fn new(from: usize, to: usize) -> Axis {
        let parts = (0..to).map(|i| {
            // in units of which each old pixel has `to`, and each new one `from`
            let (start, end) = (i * from, (i + 1) * from);
            let covered = start / to..end.div_ceil(to);
            let mut parts: Vec<u32> = covered
                .clone()
                .map(|old| ((end.min((old + 1) * to) - start.max(old * to)) * WHOLE / from) as u32)
                .collect();
            // what was lost when dividing
            parts[0] += WHOLE as u32 - parts.iter().sum::<u32>();
            (covered.start, parts)
        });
        Axis { from, parts: parts.collect() }
    }

    fn covered(&self, old: Range<usize>) -> Range<usize> {
        let to = self.parts.len();
        old.start * to / self.from..(old.end * to).div_ceil(self.from).min(to)
    }

    fn original(&self, new: usize) -> usize {
        ((new * 2 + 1) * self.from / (self.parts.len() * 2)).min(self.from - 1)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const FROM: Size = Size { width: 40, height: 30 };

    fn picture() -> Image {
        Image { size: FROM, pixels: (0..1200u32).map(|i| i.wrapping_mul(2654435761) >> 8).collect() }
    }

    #[test]
    fn it_keeps_the_shape() {
        let size = |width, height| Fit::new(FROM, Size { width, height }).size;
        assert_eq!(size(20, 99), Size { width: 20, height: 15 });
        assert_eq!(size(99, 15), Size { width: 20, height: 15 });
        assert_eq!(size(400, 300), FROM);
    }

    #[test]
    fn averages() {
        let whole = Area { x: 0, y: 0, width: FROM.width, height: FROM.height };
        let mut same = Image::new(FROM);
        Fit::new(FROM, FROM).update(&picture(), whole, &mut same);
        assert!(same.pixels == picture().pixels);

        let fit = Fit::new(FROM, Size { width: 27, height: 20 });
        let white = Image { size: FROM, pixels: vec![0xffffff; 1200] };
        let mut result = Image::new(fit.size);
        fit.update(&white, whole, &mut result);
        assert!(result.pixels.iter().all(|&pixel| pixel == 0xffffff));
    }

    /// Only a part gives the same as everything again.
    #[test]
    fn by_parts() {
        let fit = Fit::new(FROM, Size { width: 27, height: 20 });
        let area = Area { x: 7, y: 11, width: 5, height: 3 };
        let mut original = picture();
        let mut result = Image::new(fit.size);
        let whole = Area { x: 0, y: 0, width: FROM.width, height: FROM.height };
        fit.update(&original, whole, &mut result);
        for y in area.y..area.y + area.height {
            original.row_mut(area.x, y, area.width).fill(0x123456);
        }
        fit.update(&original, area, &mut result);
        let mut expected = Image::new(fit.size);
        fit.update(&original, whole, &mut expected);
        assert!(result.pixels == expected.pixels);
        assert_eq!([fit.original(0, 0), fit.original(26, 19)], [(0, 0), (39, 29)]);
    }
}
