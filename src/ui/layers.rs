//! What slides over the rest. Whoever draws it decides how softly: by pixels, or by rows of letters.
use super::{Target, Targets};
use ratatui::buffer::Buffer;
use ratatui::layout::Rect;

pub struct Layer {
    /// Its area is where it goes when it is still.
    pub buffer: Buffer,
    /// Columns and rows from there.
    pub shift: (f32, f32),
    /// Outside of this it is not seen.
    pub clip: Rect,
}

impl Layer {
    pub fn new(
        place: Rect,
        shift: (f32, f32),
        clip: Rect,
        targets: Option<&mut Targets>,
        draw: impl FnOnce(&mut Buffer, &mut Targets),
    ) -> Layer {
        let mut buffer = Buffer::empty(place);
        let mut own_targets = Targets::default();
        // what is behind is not touched through it
        own_targets.add(place, Target::PanelBody);
        draw(&mut buffer, &mut own_targets);
        if let Some(targets) = targets {
            targets.append(own_targets);
        }
        Layer { buffer, shift, clip }
    }

    /// In a terminal, by whole cells.
    pub fn merge(&self, target: &mut Buffer) {
        let place = self.buffer.area;
        let visible = self.clip.intersection(target.area);
        let (columns, rows) = (self.shift.0.round() as i32, self.shift.1.round() as i32);
        for position in place.positions() {
            let (x, y) = (i32::from(position.x) + columns, i32::from(position.y) + rows);
            let (Ok(x), Ok(y)) = (u16::try_from(x), u16::try_from(y)) else { continue };
            if visible.contains((x, y).into()) {
                target[(x, y)] = self.buffer[position].clone();
            }
        }
    }
}

#[test]
fn by_whole_cells() {
    let place = Rect::new(0, 0, 2, 2);
    let layer = |rows| {
        Layer::new(place, (0.0, rows), Rect::new(0, 0, 2, 3), None, |buffer, _| {
            *buffer = Buffer::with_lines(["ab", "cd"]);
        })
    };
    for (rows, expected) in
        [(0.0, ["ab", "cd", "  ", "  "]), (-1.2, ["cd", "  ", "  ", "  "]), (1.6, ["  ", "  ", "ab", "  "])]
    {
        let mut buffer = Buffer::empty(Rect::new(0, 0, 2, 4));
        layer(rows).merge(&mut buffer);
        assert_eq!(buffer, Buffer::with_lines(expected));
    }
}
