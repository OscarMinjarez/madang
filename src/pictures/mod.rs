//! Images inside of a terminal. They are cut in pieces of one cell, and each piece takes the place of
//! a letter: whatever moves, covers or erases letters does the same with images.
mod sixel;

pub use sixel::decode;

use std::cell::RefCell;
use std::collections::{HashMap, HashSet};
use std::rc::Rc;

/// Red, green and blue, in 24 bits.
pub type Pixel = u32;
/// What is behind is seen.
pub const TRANSPARENT: Pixel = 1 << 24;

/// The letters of the pieces: the last ones of Unicode, that nobody uses.
const FIRST: u32 = 0x10_0000;
const COUNT: u32 = 0xfffe;
/// From here on, it is worth looking for those that are not seen any more.
const MANY: usize = 12_000;

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct Size {
    pub width: usize,
    pub height: usize,
}

#[derive(PartialEq, Eq, Hash, Debug)]
pub struct Picture {
    pub size: Size,
    pub pixels: Vec<Pixel>,
}

impl Picture {
    /// The part that falls on a cell.
    fn piece(&self, cell: Size, column: usize, row: usize) -> Picture {
        let mut pixels = vec![TRANSPARENT; cell.width * cell.height];
        let left = column * cell.width;
        let count = cell.width.min(self.size.width - left);
        let lines = self.pixels.chunks_exact(self.size.width).skip(row * cell.height);
        for (target, line) in pixels.chunks_exact_mut(cell.width).zip(lines) {
            target[..count].copy_from_slice(&line[left..left + count]);
        }
        Picture { size: cell, pixels }
    }
}

/// The pieces of all the programs, shared by who receives them and who draws them.
#[derive(Clone)]
pub struct Gallery(Rc<RefCell<Pieces>>);

struct Pieces {
    /// How large a cell is on the screen.
    cell: Size,
    by_letter: HashMap<char, Rc<Picture>>,
    /// Many are the same: backgrounds, above all.
    by_picture: HashMap<Rc<Picture>, char>,
    next: u32,
    /// When to look for those that are not seen.
    limit: usize,
}

impl Gallery {
    // only a screen of its own has images
    #[cfg_attr(not(target_os = "linux"), allow(dead_code))]
    pub fn new(cell: Size) -> Gallery {
        Gallery(Rc::new(RefCell::new(Pieces {
            cell,
            by_letter: HashMap::new(),
            by_picture: HashMap::new(),
            next: 0,
            limit: MANY,
        })))
    }

    pub fn cell(&self) -> Size {
        self.0.borrow().cell
    }

    #[cfg_attr(not(target_os = "linux"), allow(dead_code))]
    pub fn set_cell(&self, cell: Size) {
        self.0.borrow_mut().cell = cell;
    }

    /// The letters to write for a picture: its rows, of so many columns at most.
    pub fn add(&self, picture: &Picture, cell: Size, max_columns: usize) -> Vec<String> {
        let columns = picture.size.width.div_ceil(cell.width).min(max_columns);
        let mut pieces = self.0.borrow_mut();
        let mut letter = |column, row| pieces.add(picture.piece(cell, column, row));
        (0..picture.size.height.div_ceil(cell.height))
            .map(|row| (0..columns).map(|column| letter(column, row)).collect())
            .collect()
    }

    #[cfg_attr(not(target_os = "linux"), allow(dead_code))]
    pub fn piece(&self, letter: char) -> Option<Rc<Picture>> {
        is_piece(letter).then(|| self.0.borrow().by_letter.get(&letter).cloned())?
    }

    pub fn is_full(&self) -> bool {
        let pieces = self.0.borrow();
        pieces.by_letter.len() >= pieces.limit
    }

    /// Forgets the others.
    pub fn keep(&self, used: &HashSet<char>) {
        let mut pieces = self.0.borrow_mut();
        pieces.by_letter.retain(|letter, _| used.contains(letter));
        pieces.by_picture.retain(|_, letter| used.contains(letter));
        pieces.limit = MANY.max(pieces.by_letter.len() * 2);
    }
}

impl Pieces {
    fn add(&mut self, picture: Picture) -> char {
        if let Some(&letter) = self.by_picture.get(&picture) {
            return letter;
        }
        // in turns, so that one is not used again while its old picture may still be on the screen
        let free = (0..COUNT)
            .map(|i| (self.next + i) % COUNT)
            .find_map(|i| char::from_u32(FIRST + i).filter(|letter| !self.by_letter.contains_key(letter)));
        let Some(letter) = free else { return ' ' };
        self.next = (letter as u32 - FIRST + 1) % COUNT;
        let picture = Rc::new(picture);
        self.by_letter.insert(letter, picture.clone());
        self.by_picture.insert(picture, letter);
        letter
    }
}

pub fn is_piece(letter: char) -> bool {
    letter as u32 >= FIRST
}

#[cfg(test)]
mod tests {
    use super::*;

    const CELL: Size = Size { width: 2, height: 2 };

    #[test]
    fn pieces() {
        let gallery = Gallery::new(CELL);
        let picture = Picture { size: Size { width: 3, height: 2 }, pixels: vec![1, 2, 3, 4, 5, 6] };
        let rows = gallery.add(&picture, CELL, 9);
        let letters: Vec<char> = rows[0].chars().collect();
        assert_eq!((rows.len(), letters.len()), (1, 2));
        assert_eq!(gallery.piece(letters[0]).unwrap().pixels, [1, 2, 4, 5]);
        assert_eq!(gallery.piece(letters[1]).unwrap().pixels, [3, TRANSPARENT, 6, TRANSPARENT]);
        // the same picture needs nothing new, and only what fits is cut
        assert_eq!(gallery.add(&picture, CELL, 1), [letters[0].to_string()]);

        gallery.keep(&HashSet::from([letters[1]]));
        assert!(gallery.piece(letters[0]).is_none() && gallery.piece(letters[1]).is_some());
        assert!(!letters.contains(&gallery.add(&picture, CELL, 1)[0].chars().next().unwrap()));
        assert!(gallery.piece('a').is_none());
    }
}
