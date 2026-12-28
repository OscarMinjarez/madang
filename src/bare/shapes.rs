//! Lines and blocks, that have to touch those of the next cell: no font does it at every size.

/// How much of each pixel is covered. None if it is an usual letter.
pub fn shape(letter: char, width: usize, height: usize) -> Option<Vec<u8>> {
    let cell = Cell { width, height, line: (width / 8).max(1) };
    match letter {
        '\u{2580}'..='\u{259f}' => cell.block(letter),
        '\u{2500}'..='\u{257f}' => cell.lines(letter),
        _ => None,
    }
}

struct Cell {
    width: usize,
    height: usize,
    /// How thick a thin line is.
    line: usize,
}

/// 0 nothing, 1 thin, 2 thick: left, right, up and down.
type Arms = [usize; 4];

impl Cell {
    fn paint(&self, coverage: impl Fn(usize, usize) -> u8) -> Option<Vec<u8>> {
        Some(
            (0..self.height)
                .flat_map(|y| (0..self.width).map(move |x| (x, y)))
                .map(|(x, y)| coverage(x, y))
                .collect(),
        )
    }

    fn rect(&self, columns: std::ops::Range<usize>, rows: std::ops::Range<usize>) -> Option<Vec<u8>> {
        self.paint(|x, y| if columns.contains(&x) && rows.contains(&y) { 255 } else { 0 })
    }

    fn block(&self, letter: char) -> Option<Vec<u8>> {
        let (width, height) = (self.width, self.height);
        let eighths = |size: usize, count: u32| (size * count as usize + 4) / 8;
        let code = letter as u32;
        match code {
            0x2580 => self.rect(0..width, 0..height / 2),
            0x2581..=0x2588 => self.rect(0..width, height - eighths(height, code - 0x2580)..height),
            0x2589..=0x258f => self.rect(0..eighths(width, 0x2590 - code), 0..height),
            0x2590 => self.rect(width / 2..width, 0..height),
            0x2591..=0x2593 => self.paint(|_, _| (64 * (code - 0x2590)) as u8),
            0x2594 => self.rect(0..width, 0..eighths(height, 1).max(1)),
            0x2595 => self.rect(width - eighths(width, 1).max(1)..width, 0..height),
            _ => self.quarters(code),
        }
    }

    fn quarters(&self, code: u32) -> Option<Vec<u8>> {
        // upper left, upper right, lower left and lower right, from ▖ to ▟
        const PARTS: [u8; 10] =
            [0b0010, 0b0001, 0b1000, 0b1011, 0b1001, 0b1110, 0b1101, 0b0100, 0b0110, 0b0111];
        let parts = *PARTS.get(code.checked_sub(0x2596)? as usize)?;
        self.paint(|x, y| {
            let part = usize::from(y >= self.height / 2) * 2 + usize::from(x >= self.width / 2);
            if parts & (0b1000 >> part) != 0 {
                255
            } else {
                0
            }
        })
    }

    fn lines(&self, letter: char) -> Option<Vec<u8>> {
        let arms: Arms = match letter {
            '─' | '╌' | '┄' => [1, 1, 0, 0],
            '━' => [2, 2, 0, 0],
            '│' | '╎' | '┆' => [0, 0, 1, 1],
            '┃' => [0, 0, 2, 2],
            '┌' => [0, 1, 0, 1],
            '┐' => [1, 0, 0, 1],
            '└' => [0, 1, 1, 0],
            '┘' => [1, 0, 1, 0],
            '├' => [0, 1, 1, 1],
            '┤' => [1, 0, 1, 1],
            '┬' => [1, 1, 0, 1],
            '┴' => [1, 1, 1, 0],
            '┼' => [1, 1, 1, 1],
            '┏' => [0, 2, 0, 2],
            '┓' => [2, 0, 0, 2],
            '┗' => [0, 2, 2, 0],
            '┛' => [2, 0, 2, 0],
            '╴' => [1, 0, 0, 0],
            '╵' => [0, 0, 1, 0],
            '╶' => [0, 1, 0, 0],
            '╷' => [0, 0, 0, 1],
            '╸' => [2, 0, 0, 0],
            '╺' => [0, 2, 0, 0],
            '╭' => return self.corner(1.0, 1.0),
            '╮' => return self.corner(-1.0, 1.0),
            '╯' => return self.corner(-1.0, -1.0),
            '╰' => return self.corner(1.0, -1.0),
            _ => return None,
        };
        self.arms(arms)
    }

    /// Where a line of this thickness starts, to be in the middle.
    fn middle(&self, size: usize, line: usize) -> usize {
        (size - line.min(size)) / 2
    }

    fn arms(&self, [left, right, up, down]: Arms) -> Option<Vec<u8>> {
        let is_inside = |position: usize, size: usize, weight: usize| {
            let line = self.line * weight;
            let start = self.middle(size, line);
            (start..start + line).contains(&position)
        };
        let thickest = |a: usize, b: usize| a.max(b);
        self.paint(|x, y| {
            // each arm reaches the far side of those that it crosses
            let (across, along) = (self.line * thickest(up, down), self.line * thickest(left, right));
            let (cross_x, cross_y) = (self.middle(self.width, across), self.middle(self.height, along));
            let is_covered = (is_inside(y, self.height, left) && x < cross_x + across.max(1))
                || (is_inside(y, self.height, right) && x >= cross_x)
                || (is_inside(x, self.width, up) && y < cross_y + along.max(1))
                || (is_inside(x, self.width, down) && y >= cross_y);
            if is_covered {
                255
            } else {
                0
            }
        })
    }

    /// A round one, that goes to this side and to this end.
    fn corner(&self, side: f64, end: f64) -> Option<Vec<u8>> {
        let line = self.line as f64;
        // the same middle as the straight lines
        let center = |size: usize| self.middle(size, self.line) as f64 + line / 2.0;
        let (center_x, center_y) = (center(self.width), center(self.height));
        let radius = (self.width as f64 / 2.0).floor();
        self.paint(|x, y| {
            let from_x = (x as f64 + 0.5 - center_x) * side;
            let from_y = (y as f64 + 0.5 - center_y) * end;
            let distance = if from_x >= radius {
                from_y.abs()
            } else if from_y >= radius {
                from_x.abs()
            } else {
                ((from_x - radius).hypot(from_y - radius) - radius).abs()
            };
            // half a pixel of softness
            ((line / 2.0 + 0.5 - distance).clamp(0.0, 1.0) * 255.0) as u8
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const WIDTH: usize = 12;
    const HEIGHT: usize = 24;

    fn pixel(letter: char, x: usize, y: usize) -> u8 {
        shape(letter, WIDTH, HEIGHT).unwrap()[y * WIDTH + x]
    }

    /// Which pixels of a side are covered.
    fn side(letter: char, place: impl Fn(usize) -> (usize, usize), size: usize) -> Vec<usize> {
        (0..size).filter(|&i| pixel(letter, place(i).0, place(i).1) > 127).collect()
    }

    #[test]
    fn lines_meet_those_of_the_next_cell() {
        let right = |letter| side(letter, |y| (WIDTH - 1, y), HEIGHT);
        let left = |letter| side(letter, |y| (0, y), HEIGHT);
        let bottom = |letter| side(letter, |x| (x, HEIGHT - 1), WIDTH);
        let top = |letter| side(letter, |x| (x, 0), WIDTH);
        for letter in ['╭', '╰', '┌', '├'] {
            assert_eq!(right(letter), left('─'), "{letter}");
        }
        for letter in ['╭', '╮', '┐', '┼'] {
            assert_eq!(bottom(letter), top('│'), "{letter}");
        }
        for letter in ['╯', '╰', '┘'] {
            assert_eq!(top(letter), bottom('│'), "{letter}");
        }
        assert!(left('╭').is_empty() && top('╭').is_empty() && right('┤').is_empty());
    }

    #[test]
    fn blocks() {
        assert_eq!(
            [pixel('▀', 0, 11), pixel('▀', 0, 12), pixel('▄', 0, 11), pixel('▄', 0, 12)],
            [255, 0, 0, 255]
        );
        assert!(shape('█', 7, 13).unwrap().iter().all(|&coverage| coverage == 255));
        assert_eq!([pixel('▚', 0, 0), pixel('▚', 11, 0), pixel('▚', 11, 23)], [255, 0, 255]);
        assert!(shape('a', WIDTH, HEIGHT).is_none());
    }
}
