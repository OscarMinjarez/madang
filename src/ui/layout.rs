//! What goes where.
use ratatui::layout::Rect;

/// With fewer rows, the buttons are of only one.
const ROOMY: u16 = 20;
/// With fewer rows, there is no upper bar.
const TINY: u16 = 8;
const KEYBOARD_ROWS: u16 = 5;

#[derive(Clone, Copy, Debug)]
pub struct Layout {
    pub whole: Rect,
    /// The name of what is seen. It may have no height.
    pub top: Rect,
    /// The program, or the cards.
    pub main: Rect,
    /// Without height if it is not seen.
    pub keyboard: Rect,
    /// Without height in full screen.
    pub buttons: Rect,
}

impl Layout {
    pub fn new(whole: Rect, has_keyboard: bool, has_bars: bool) -> Layout {
        let top_height = if whole.height < TINY || !has_bars { 0 } else { 1 };
        let buttons_height = match whole.height {
            _ if !has_bars => 0,
            0..ROOMY => 1,
            _ => 3,
        };
        let keyboard_height = if has_keyboard { KEYBOARD_ROWS * key_height(whole.height) } else { 0 };
        let main_height = whole.height.saturating_sub(top_height + keyboard_height + buttons_height);
        let row = |y, height| Rect { y: whole.y + y, height, ..whole }.intersection(whole);
        let keyboard_top = top_height + main_height;
        Layout {
            whole,
            top: row(0, top_height),
            main: row(top_height, main_height),
            keyboard: row(keyboard_top, keyboard_height),
            buttons: row(keyboard_top + keyboard_height, buttons_height),
        }
    }

    /// Where the panel can be.
    pub fn above_buttons(&self) -> Rect {
        Rect { height: self.main.height + self.keyboard.height, ..self.main }
    }
}

/// So that at least half of the screen is for the program.
fn key_height(height: u16) -> u16 {
    match height {
        0..TINY => 0,
        TINY..26 => 1,
        26..44 => 2,
        _ => 3,
    }
}

#[test]
fn it_always_fits() {
    for height in 0..90 {
        for (has_keyboard, has_bars) in [(false, false), (false, true), (true, false), (true, true)] {
            let layout = Layout::new(Rect::new(0, 0, 80, height), has_keyboard, has_bars);
            let parts = [layout.top, layout.main, layout.keyboard, layout.buttons];
            assert_eq!(parts.iter().map(|part| part.height).sum::<u16>(), height);
            assert_eq!(layout.buttons.height > 0, height > 0 && has_bars);
            assert!(height < 8 || layout.main.height > 0, "{height}");
        }
    }
}
