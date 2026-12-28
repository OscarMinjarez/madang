//! What a program tells its terminal, or asks it, besides what it writes.
use crate::pictures::Size;
use vt100::{Callbacks, Screen};

/// Longer texts are cut.
const MAX_LETTERS: usize = 200;

/// What a program wants the person to know.
#[derive(Clone, PartialEq, Debug)]
pub enum Alert {
    Bell,
    Text(String),
}

#[derive(Default)]
pub struct Replies {
    pub title: String,
    /// Answers that are not sent yet.
    pub pending: Vec<u8>,
    /// Not shown yet.
    pub alerts: Vec<Alert>,
    /// In pixels, if images can be shown.
    pub cell: Option<Size>,
}

impl Callbacks for Replies {
    fn set_window_title(&mut self, _: &mut Screen, title: &[u8]) {
        self.title = clean(title);
    }

    fn audible_bell(&mut self, _: &mut Screen) {
        self.alerts.push(Alert::Bell);
    }

    fn unhandled_osc(&mut self, _: &mut Screen, params: &[&[u8]]) {
        self.alerts.extend(notification(params).filter(|text| !text.is_empty()).map(Alert::Text));
    }

    fn unhandled_csi(
        &mut self,
        screen: &mut Screen,
        prefix: Option<u8>,
        _: Option<u8>,
        params: &[&[u16]],
        action: char,
    ) {
        let first = params.first().and_then(|param| param.first()).copied().unwrap_or(0);
        let reply = match (prefix, action, first) {
            (None, 'n', 5) => "\x1b[0n".to_string(),
            // Windows does not start a program until it knows where the cursor is
            (None, 'n', 6) => {
                let (row, column) = screen.cursor_position();
                format!("\x1b[{};{}R", row + 1, column + 1)
            }
            // 4: images
            (None, 'c', 0) if self.cell.is_some() => "\x1b[?62;4;22c".to_string(),
            (None, 't', 14 | 16) => {
                let Some(cell) = self.cell else { return };
                let (rows, columns) = screen.size();
                match first {
                    16 => format!("\x1b[6;{};{}t", cell.height, cell.width),
                    _ => format!(
                        "\x1b[4;{};{}t",
                        usize::from(rows.get()) * cell.height,
                        usize::from(columns.get()) * cell.width
                    ),
                }
            }
            (None, 'c', 0) => "\x1b[?1;2c".to_string(),
            (Some(b'>'), 'c', 0) => "\x1b[>0;0;0c".to_string(),
            _ => return,
        };
        self.pending.extend(reply.bytes());
    }
}

/// The two ways that terminals have: 9;text and 777;notify;title;text.
fn notification(params: &[&[u8]]) -> Option<String> {
    match params {
        // 9;4 is how much is left, and 9;9 the folder
        [b"9", first, ..] if !first.is_empty() && first.iter().all(u8::is_ascii_digit) => None,
        [b"9", text @ ..] => Some(clean(&text.join(&b';'))),
        [b"777", b"notify", title, text @ ..] => {
            let (title, text) = (clean(title), clean(&text.join(&b';')));
            let has_both = !title.is_empty() && !text.is_empty();
            Some(if has_both { format!("{title}: {text}") } else { title + &text })
        }
        _ => None,
    }
}

fn clean(text: &[u8]) -> String {
    String::from_utf8_lossy(text).chars().filter(|c| !c.is_control()).take(MAX_LETTERS).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use vt100::Parser;

    fn after(output: &[u8]) -> Replies {
        let (rows, columns) = (Parser::<()>::DEFAULT_ROWS, Parser::<()>::DEFAULT_COLS);
        let mut parser = Parser::new_with_callbacks(rows, columns, 0, Replies::default());
        parser.process(output);
        std::mem::take(parser.callbacks_mut())
    }

    #[test]
    fn answers() {
        let replies = after(b"\x1b]0;notes\x07ab\x1b[6n\x1b[c\x1b[>c");
        assert_eq!(replies.title, "notes");
        assert_eq!(replies.pending, b"\x1b[1;3R\x1b[?1;2c\x1b[>0;0;0c");
    }

    #[test]
    fn answers_with_images() {
        let replies = Replies { cell: Some(Size { width: 12, height: 24 }), ..Replies::default() };
        let mut parser =
            Parser::new_with_callbacks(Parser::<()>::DEFAULT_ROWS, Parser::<()>::DEFAULT_COLS, 0, replies);
        parser.process(b"\x1b[16t\x1b[14t\x1b[c");
        assert_eq!(parser.callbacks().pending, b"\x1b[6;24;12t\x1b[4;576;960t\x1b[?62;4;22c");
    }

    #[test]
    fn alerts() {
        let text = |text: &str| Alert::Text(text.into());
        assert_eq!(after(b"\x07").alerts, [Alert::Bell]);
        assert_eq!(after(b"\x1b]9;ready; go\x07").alerts, [text("ready; go")]);
        assert_eq!(after(b"\x1b]777;notify;Build;done\x1b\\").alerts, [text("Build: done")]);
        assert_eq!(after(b"\x1b]777;notify;;done\x07").alerts, [text("done")]);
        assert_eq!(after(b"\x1b]9;4;1;50\x07\x1b]9;9;C:\\\x07\x1b]8;;x\x07").alerts, []);
    }
}
