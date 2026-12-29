//! The letters: how much of each pixel of their cell they cover.
use super::shapes::shape;
use ab_glyph::{Font, FontRef, FontVec, Glyph, PxScale, ScaleFont};
use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::rc::Rc;

const USUAL: &[u8] = include_bytes!("../../assets/fonts/DejaVuSansMono.ttf");
const BOLD: &[u8] = include_bytes!("../../assets/fonts/DejaVuSansMono-Bold.ttf");
/// For the letters that those do not have, the fonts of the system.
const FOLDERS: [&str; 2] = ["/usr/share/fonts", "/usr/local/share/fonts"];
const OTHERS: [&str; 4] = ["cjk", "fallback", "nanum", "unifont"];

/// One byte for each pixel.
pub type Coverage = Rc<Vec<u8>>;

pub struct Letters {
    usual: FontRef<'static>,
    bold: FontRef<'static>,
    /// None until it is needed.
    other: Option<Option<FontVec>>,
    pub width: usize,
    pub height: usize,
    known: HashMap<(char, bool, usize), Coverage>,
}

impl Letters {
    /// The width comes from the height.
    pub fn new(height: usize) -> Letters {
        let read = |bytes| FontRef::try_from_slice(bytes).expect("the fonts are inside of the program");
        let usual: FontRef = read(USUAL);
        let advance = usual.as_scaled(height as f32).h_advance(usual.glyph_id('m'));
        let width = (advance.round() as usize).max(1);
        Letters { usual, bold: read(BOLD), other: None, width, height, known: HashMap::new() }
    }

    /// columns: 2 for the wide letters.
    pub fn get(&mut self, letter: char, is_bold: bool, columns: usize) -> Coverage {
        if let Some(coverage) = self.known.get(&(letter, is_bold, columns)) {
            return coverage.clone();
        }
        let coverage = Rc::new(self.draw(letter, is_bold, columns));
        self.known.insert((letter, is_bold, columns), coverage.clone());
        coverage
    }

    fn draw(&mut self, letter: char, is_bold: bool, columns: usize) -> Vec<u8> {
        let size = (self.width * columns, self.height);
        if let Some(coverage) = shape(letter, size.0, size.1) {
            return coverage;
        }
        for font in [if is_bold { &self.bold } else { &self.usual }, &self.usual] {
            if let Some(coverage) = draw_with(font, letter, size) {
                return coverage;
            }
        }
        let other = self.other.get_or_insert_with(find_other).as_ref();
        other.and_then(|font| draw_with(font, letter, size)).unwrap_or_else(|| vec![0; size.0 * size.1])
    }
}

/// In the middle of its cell, and never larger. None if the font does not have it.
fn draw_with(font: &impl Font, letter: char, (width, height): (usize, usize)) -> Option<Vec<u8>> {
    let id = font.glyph_id(letter);
    if id.0 == 0 {
        return None;
    }
    let scaled = font.as_scaled(height as f32);
    let advance = scaled.h_advance(id).max(1.0);
    let squeeze = (width as f32 / advance).min(1.0);
    let scale = PxScale { x: height as f32 * squeeze, y: height as f32 };
    let left = (width as f32 - advance * squeeze) / 2.0;
    let glyph: Glyph = id.with_scale_and_position(scale, ab_glyph::point(left, scaled.ascent()));
    let mut coverage = vec![0; width * height];
    if let Some(outline) = font.outline_glyph(glyph) {
        let bounds = outline.px_bounds();
        outline.draw(|x, y, amount| {
            let (x, y) = (bounds.min.x as i32 + x as i32, bounds.min.y as i32 + y as i32);
            if (0..width as i32).contains(&x) && (0..height as i32).contains(&y) {
                coverage[y as usize * width + x as usize] = (amount.clamp(0.0, 1.0) * 255.0) as u8;
            }
        });
    }
    Some(coverage)
}

fn find_other() -> Option<FontVec> {
    let mut files = vec![];
    FOLDERS.iter().for_each(|folder| list(Path::new(folder), &mut files));
    let has_name = |file: &&PathBuf, name: &str| {
        file.file_name().is_some_and(|file| file.to_string_lossy().to_lowercase().contains(name))
    };
    OTHERS.iter().find_map(|name| {
        let file = files.iter().find(|file| has_name(file, name))?;
        FontVec::try_from_vec_and_index(fs::read(file).ok()?, 0).ok()
    })
}

fn list(folder: &Path, files: &mut Vec<PathBuf>) {
    for entry in fs::read_dir(folder).into_iter().flatten().flatten() {
        let path = entry.path();
        match path.extension().and_then(|extension| extension.to_str()) {
            Some("ttf" | "otf" | "ttc") => files.push(path),
            _ if path.is_dir() => list(&path, files),
            _ => {}
        }
    }
}

/// Everything that the environment writes by itself, except in Korean.
#[test]
fn nothing_is_missing() {
    use crate::keyboard::Keyboard;
    let mut letters = Letters::new(24);
    assert_eq!(letters.width, 12);
    let symbols = "◁▽○□✕●▾⚙☀ñ´░▚✻▤◆±♪▏━─".to_string();
    let texts: String = crate::lang::texts().iter().map(|text| format!("{}{}", text.1, text.2)).collect();
    let keyboard = Keyboard::default();
    let keys = keyboard.rows(crate::lang::Language::Spanish).into_iter().flatten();
    let labels: String = keys.map(|(key, _)| keyboard.label(key)).collect();
    let apps: String = crate::catalog::installed().iter().map(|app| app.icon).collect();
    for letter in (symbols + &crate::ui::ICONS.concat() + &texts + &labels + &apps).chars() {
        let is_empty = letters.get(letter, false, 1).iter().all(|&coverage| coverage == 0);
        assert!(!is_empty || letter.is_whitespace(), "{letter} {:x}", letter as u32);
    }
}
