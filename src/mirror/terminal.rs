//! The terminal where the screen is seen. It is left as it was.
use crate::pictures::Size;
use ratatui::crossterm::cursor::{Hide, Show};
use ratatui::crossterm::event::{DisableMouseCapture, EnableMouseCapture};
use ratatui::crossterm::execute;
use ratatui::crossterm::terminal::{self, EnterAlternateScreen, LeaveAlternateScreen};
use std::io::{self, stdin, stdout, Read, Write};
use std::os::fd::AsRawFd;
use std::time::{Duration, Instant};

/// It may be far away.
const ANSWERS_IN: Duration = Duration::from_secs(3);
/// If it has images but does not say how large its cells are.
const USUAL_CELL: Size = Size { width: 10, height: 20 };

pub struct Terminal {
    /// Pixels of a cell, if it can show images.
    pub cell: Option<Size>,
}

impl Terminal {
    pub fn open() -> io::Result<Terminal> {
        terminal::enable_raw_mode()?;
        // from here on, it is closed also after an error
        let mut terminal = Terminal { cell: None };
        terminal.cell = ask()?;
        execute!(stdout(), EnterAlternateScreen, Hide, EnableMouseCapture)?;
        Ok(terminal)
    }

    /// Columns and rows.
    pub fn size() -> io::Result<Size> {
        let (columns, rows) = terminal::size()?;
        Ok(Size { width: usize::from(columns), height: usize::from(rows) })
    }

    /// All at once: between these marks, nothing is seen half drawn.
    pub fn write(text: &str) -> io::Result<()> {
        if text.is_empty() {
            return Ok(());
        }
        let mut output = stdout().lock();
        output.write_all(format!("\x1b[?2026h{text}\x1b[?2026l").as_bytes())?;
        output.flush()
    }
}

impl Drop for Terminal {
    fn drop(&mut self) {
        let _ = execute!(stdout(), DisableMouseCapture, Show, LeaveAlternateScreen);
        let _ = terminal::disable_raw_mode();
    }
}

/// The pixels of a cell and what the terminal can do. None if it has no images.
fn ask() -> io::Result<Option<Size>> {
    let mut output = stdout();
    output.write_all(b"\x1b[16t\x1b[c")?;
    output.flush()?;
    let until = Instant::now() + ANSWERS_IN;
    let mut answer = String::new();
    let mut bytes = [0; 256];
    while let Some(left) = until.checked_duration_since(Instant::now()) {
        let mut input = libc::pollfd { fd: stdin().as_raw_fd(), events: libc::POLLIN, revents: 0 };
        // SAFETY: there is one structure, as it is said
        if unsafe { libc::poll(&mut input, 1, left.as_millis() as i32) } <= 0 {
            break;
        }
        match stdin().read(&mut bytes)? {
            0 => break,
            count => answer += &String::from_utf8_lossy(&bytes[..count]),
        }
        if let Some(cell) = understand(&answer) {
            return Ok(cell);
        }
    }
    Ok(None)
}

/// None until the answer is complete.
fn understand(answer: &str) -> Option<Option<Size>> {
    const IMAGES: &str = "4";
    let (abilities, _) = answer.split_once("\x1b[?")?.1.split_once('c')?;
    let has_images = abilities.split(';').skip(1).any(|ability| ability == IMAGES);
    Some(has_images.then(|| cell_size(answer).unwrap_or(USUAL_CELL)))
}

/// "ESC [ 6 ; height ; width t"
fn cell_size(answer: &str) -> Option<Size> {
    let (height, width) = answer.split_once("\x1b[6;")?.1.split_once('t')?.0.split_once(';')?;
    let side = |text: &str| text.parse().ok().filter(|side| (1..200).contains(side));
    Some(Size { width: side(width)?, height: side(height)? })
}

#[test]
fn answers() {
    assert_eq!(understand("\x1b[6;24;12t\x1b[?61;4;6c"), Some(Some(Size { width: 12, height: 24 })));
    assert_eq!(understand("\x1b[?61;4c"), Some(Some(USUAL_CELL)));
    assert_eq!([understand("\x1b[?1;2c"), understand("\x1b[6;20")], [Some(None), None]);
}
