//! The usual format of the images of terminals: bands of six pixels, one color after another.
use super::{Picture, Pixel, Size, TRANSPARENT};
use std::collections::HashMap;

const BAND: usize = 6;
/// Nothing larger is seen on any screen.
const MAX_SIDE: usize = 4096;

#[derive(Default)]
struct Drawing {
    rows: Vec<Vec<Pixel>>,
    colors: HashMap<usize, Pixel>,
    color: Pixel,
    x: usize,
    /// The first row of this band.
    top: usize,
}

/// What goes between the q and the end. None if there is nothing drawn.
pub fn decode(data: &[u8]) -> Option<Picture> {
    let mut drawing = Drawing::default();
    let mut rest = data;
    while let Some((&command, after)) = rest.split_first() {
        rest = after;
        match command {
            b'#' => drawing.choose_color(&numbers(&mut rest)),
            b'!' => {
                let count = numbers(&mut rest).first().copied().unwrap_or(1);
                if let Some((&sixel @ b'?'..=b'~', after)) = rest.split_first() {
                    drawing.draw(sixel - b'?', count);
                    rest = after;
                }
            }
            // its size, that is also known by what is drawn
            b'"' => drop(numbers(&mut rest)),
            b'$' => drawing.x = 0,
            b'-' => {
                drawing.x = 0;
                drawing.top += BAND;
            }
            b'?'..=b'~' => drawing.draw(command - b'?', 1),
            _ => {}
        }
    }
    drawing.finish()
}

/// Separated by ;
fn numbers(rest: &mut &[u8]) -> Vec<usize> {
    let end = rest.iter().position(|byte| !matches!(byte, b'0'..=b'9' | b';')).unwrap_or(rest.len());
    let (text, after) = rest.split_at(end);
    *rest = after;
    let number = |digits: &[u8]| {
        digits
            .iter()
            .fold(0usize, |number, digit| number.saturating_mul(10).saturating_add(usize::from(digit - b'0')))
    };
    text.split(|&byte| byte == b';').map(number).collect()
}

impl Drawing {
    /// Its number, and maybe how it is from now on.
    fn choose_color(&mut self, numbers: &[usize]) {
        let level = |percent: usize| (percent.min(100) as u32 * 255 + 50) / 100;
        match *numbers {
            [number, 2, red, green, blue] => {
                let color = level(red) << 16 | level(green) << 8 | level(blue);
                self.colors.insert(number, color);
                self.color = color;
            }
            // hue, light and saturation, that hardly anybody uses: only the light
            [number, 1, _, light, _] => {
                self.color = level(light) * 0x010101;
                self.colors.insert(number, self.color);
            }
            [number, ..] => self.color = self.colors.get(&number).copied().unwrap_or(0),
            [] => {}
        }
    }

    /// Each bit is a pixel, from top to bottom.
    fn draw(&mut self, bits: u8, count: usize) {
        let end = self.x.saturating_add(count).min(MAX_SIDE);
        for y in (0..BAND).filter(|y| bits >> y & 1 != 0).map(|y| self.top + y).filter(|&y| y < MAX_SIDE) {
            if self.rows.len() <= y {
                self.rows.resize(y + 1, vec![]);
            }
            let row = &mut self.rows[y];
            if row.len() < end {
                row.resize(end, TRANSPARENT);
            }
            row[self.x.min(end)..end].fill(self.color);
        }
        self.x = end;
    }

    fn finish(self) -> Option<Picture> {
        let size = Size { width: self.rows.iter().map(Vec::len).max()?, height: self.rows.len() };
        let mut pixels = Vec::with_capacity(size.width * size.height);
        for row in &self.rows {
            pixels.extend(row);
            pixels.resize(pixels.len() + size.width - row.len(), TRANSPARENT);
        }
        Some(Picture { size, pixels })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_image() {
        const T: Pixel = TRANSPARENT;
        // two columns red, then the second row of the first one green, and blue below
        let picture = decode(b"\"1;1;3;7#1;2;100;0;0!2@$#2;2;0;100;0A-#3;2;0;0;100??@").unwrap();
        assert_eq!(picture.size, Size { width: 3, height: 7 });
        assert_eq!(picture.pixels[..6], [0xff0000, 0xff0000, T, 0x00ff00, T, T]);
        assert_eq!(picture.pixels[18..], [T, T, 0x0000ff]);
    }

    #[test]
    fn nothing_strange_breaks_it() {
        assert!(decode(b"").is_none() && decode(b"#1;2;3$-???").is_none());
        let huge = decode(b"#1;2;1;1;1!99999999999999999999999~~").unwrap();
        assert_eq!(huge.size, Size { width: MAX_SIDE, height: BAND });
        assert!(decode(b"!").is_none() && decode(b"!5#").is_none());
    }
}
