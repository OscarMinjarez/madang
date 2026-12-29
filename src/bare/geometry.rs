//! How the glass is, and how it is seen: many screens are placed on a side.
use crate::pictures::Pixel;
use std::ops::Range;

/// Touches come as fractions of the glass: from 0 to this.
pub const GLASS_SIZE: i64 = 65536;
/// An image is turned by squares with this side. Pixel by pixel, each one would be in a different part of
/// the memory, and that is several times slower.
const SQUARE: usize = 64;

#[derive(Clone, Copy, Debug)]
pub struct Geometry {
    pub glass_width: usize,
    pub glass_height: usize,
    /// As in the console of Linux: 0 normal, 1 right, 2 upside down, 3 left.
    pub rotation: usize,
}

/// Part of what is seen, in pixels.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Area {
    pub x: usize,
    pub y: usize,
    pub width: usize,
    pub height: usize,
}

impl Area {
    pub fn union(self, other: Area) -> Area {
        let (x, y) = (self.x.min(other.x), self.y.min(other.y));
        let right = (self.x + self.width).max(other.x + other.width);
        let bottom = (self.y + self.height).max(other.y + other.height);
        Area { x, y, width: right - x, height: bottom - y }
    }

    pub fn contains(self, other: Area) -> bool {
        self.union(other) == self
    }
}

impl Geometry {
    #[cfg(test)]
    pub fn seen_as(width: usize, height: usize, rotation: usize) -> Geometry {
        let (glass_width, glass_height) = if rotation % 2 == 1 { (height, width) } else { (width, height) };
        Geometry { glass_width, glass_height, rotation }
    }

    fn is_turned(&self) -> bool {
        self.rotation % 2 == 1
    }

    /// As it is seen.
    pub fn size(&self) -> (usize, usize) {
        if self.is_turned() {
            (self.glass_height, self.glass_width)
        } else {
            (self.glass_width, self.glass_height)
        }
    }

    /// The pixel that is seen at a point of the glass.
    pub fn point(&self, x: i64, y: i64) -> (usize, usize) {
        let pixel =
            |part: i64, size: usize| (part * size as i64 / GLASS_SIZE).clamp(0, size as i64 - 1) as usize;
        let (across, down) = (pixel(x, self.glass_width), pixel(y, self.glass_height));
        let (last_x, last_y) = (self.size().0 - 1, self.size().1 - 1);
        match self.rotation {
            0 => (across, down),
            1 => (down, last_y - across),
            2 => (last_x - across, last_y - down),
            _ => (last_x - down, across),
        }
    }

    /// Puts on the glass an area of an image that is as large as what is seen. Returns its rows there.
    pub fn turn(&self, image: &[Pixel], area: Area, glass: &mut [Pixel]) -> Range<usize> {
        let target = self.on_glass(area);
        if self.is_turned() {
            for (row, column) in squares(target) {
                self.turn_square(image, area, (row, column), glass);
            }
        } else {
            for row in 0..target.height {
                let (start, step) = self.walk(area, row, self.size().0);
                let line = &mut glass[self.index(target, row)..][..target.width];
                for (i, pixel) in line.iter_mut().enumerate() {
                    *pixel = image[start.wrapping_add_signed(step * i as isize)];
                }
            }
        }
        target.y..target.y + target.height
    }

    /// The one that begins in this row and column of what the area is on the glass.
    fn turn_square(&self, image: &[Pixel], area: Area, (row, column): (usize, usize), glass: &mut [Pixel]) {
        let target = self.on_glass(area);
        let (rows, columns) = (SQUARE.min(target.height - row), SQUARE.min(target.width - column));
        let (start, step) = self.walk(area, row, self.size().0);
        let mut square = [0; SQUARE * SQUARE];
        for i in 0..columns {
            // a column of the glass is a piece of a row of the image, in one direction or in the other
            let first = start.wrapping_add_signed(step * (column + i) as isize);
            let places = square[i..].iter_mut().step_by(SQUARE);
            if self.rotation == 1 {
                places.zip(&image[first..first + rows]).for_each(|(place, &pixel)| *place = pixel);
            } else {
                let piece = image[first + 1 - rows..=first].iter().rev();
                places.zip(piece).for_each(|(place, &pixel)| *place = pixel);
            }
        }
        for (i, line) in square.as_chunks::<SQUARE>().0.iter().take(rows).enumerate() {
            glass[self.index(target, row + i) + column..][..columns].copy_from_slice(&line[..columns]);
        }
    }

    /// What is seen in an area, row by row.
    pub fn turn_back(&self, glass: &[Pixel], area: Area) -> Vec<Pixel> {
        let target = self.on_glass(area);
        let mut image = vec![0; area.width * area.height];
        for row in 0..target.height {
            let (start, step) = self.walk(Area { x: 0, y: 0, ..area }, row, area.width);
            let line = &glass[self.index(target, row)..][..target.width];
            for (i, &pixel) in line.iter().enumerate() {
                image[start.wrapping_add_signed(step * i as isize)] = pixel;
            }
        }
        image
    }

    /// Of the first pixel in this row of an area of the glass.
    fn index(&self, target: Area, row: usize) -> usize {
        (target.y + row) * self.glass_width + target.x
    }

    /// Where an area falls on the glass.
    fn on_glass(&self, Area { x, y, width, height }: Area) -> Area {
        let (seen_width, seen_height) = self.size();
        match self.rotation {
            0 => Area { x, y, width, height },
            1 => Area { x: seen_height - y - height, y: x, width: height, height: width },
            2 => Area { x: seen_width - x - width, y: seen_height - y - height, width, height },
            _ => Area { x: y, y: seen_width - x - width, width: height, height: width },
        }
    }

    /// For a row of the glass: its first pixel in an image whose rows are this long, and how far the next
    /// one is.
    fn walk(&self, Area { x, y, width, height }: Area, row: usize, line: usize) -> (usize, isize) {
        match self.rotation {
            0 => ((y + row) * line + x, 1),
            1 => ((y + height - 1) * line + x + row, -(line as isize)),
            2 => ((y + height - 1 - row) * line + x + width - 1, -1),
            _ => (y * line + x + width - 1 - row, line as isize),
        }
    }
}

/// Where each one begins.
fn squares(area: Area) -> impl Iterator<Item = (usize, usize)> {
    let columns = move |row| (0..area.width).step_by(SQUARE).map(move |column| (row, column));
    (0..area.height).step_by(SQUARE).flat_map(columns)
}

#[test]
fn what_is_turned_can_be_turned_back() {
    // larger than a square, and not a whole number of them
    let (width, height) = (150, 97);
    let image: Vec<Pixel> = (0..width * height).map(|i| i as Pixel).collect();
    for rotation in 0..4 {
        let geometry = Geometry::seen_as(width, height, rotation);
        let mut glass = vec![0; image.len()];
        let whole = Area { x: 0, y: 0, width, height };
        assert_eq!(geometry.turn(&image, whole, &mut glass), 0..geometry.glass_height);
        assert_eq!(geometry.turn_back(&glass, whole), image);
        // by the same way as a touch
        let middle = |part: usize, size: usize| (part as i64 * 2 + 1) * GLASS_SIZE / (size as i64 * 2);
        let (across, down) = (middle(3, geometry.glass_width), middle(70, geometry.glass_height));
        let (x, y) = geometry.point(across, down);
        assert_eq!(glass[70 * geometry.glass_width + 3], image[y * width + x]);
    }
}
