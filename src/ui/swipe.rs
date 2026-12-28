//! A card that a finger is taking to a side.
use ratatui::buffer::Buffer;
use ratatui::layout::Rect;

/// Draws it in this place, displaced these columns and cut where the area ends.
pub fn draw_displaced(
    buffer: &mut Buffer,
    area: Rect,
    place: Rect,
    columns: i32,
    draw: impl FnOnce(&mut Buffer),
) {
    let mut card = Buffer::empty(place);
    draw(&mut card);
    for row in place.top()..place.bottom() {
        for column in place.left()..place.right() {
            let target = i32::from(column) + columns;
            if (i32::from(area.left())..i32::from(area.right())).contains(&target) {
                buffer[(target as u16, row)] = card[(column, row)].clone();
            }
        }
    }
}

#[test]
fn it_is_cut_at_the_border() {
    let area = Rect::new(0, 0, 6, 1);
    let write = |buffer: &mut Buffer| {
        buffer.set_string(1, 0, "abc", ratatui::style::Style::new());
    };
    for (columns, expected) in [(0, " abc  "), (3, "    ab"), (-2, "bc    "), (9, "      ")] {
        let mut buffer = Buffer::empty(area);
        draw_displaced(&mut buffer, area, Rect::new(1, 0, 3, 1), columns, write);
        assert_eq!(buffer, Buffer::with_lines([expected]));
    }
}
