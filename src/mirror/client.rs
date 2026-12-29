//! madang mirror: looks at the screen of this device, and touches it.
use super::channel::{self, read_size, read_update, Request};
use super::shared::Update;
use super::terminal::Terminal;
use super::view::View;
use super::Image;
use crate::lang::tr;
use crate::pictures::Size;
use ratatui::crossterm::event::{
    self, Event, KeyCode, KeyEventKind, KeyModifiers, MouseEvent, MouseEventKind,
};
use ratatui::text::Line;
use std::io::{self, BufReader};
use std::os::unix::net::UnixStream;
use std::time::{Duration, Instant};

/// Between two images. A network does not have to carry more.
const FRAME: Duration = Duration::from_millis(100);
/// The last row says how to leave. An image there would move everything up, too.
const FREE_ROWS: usize = 1;

struct Screen {
    stream: BufReader<UnixStream>,
    size: Size,
}

pub fn watch() -> io::Result<()> {
    let mut screen = Screen::connect()?;
    let terminal = Terminal::open()?;
    let mut window = Terminal::size()?;
    let mut view = View::new(Image::new(screen.size), false, terminal.cell, room(window));
    let mut is_dark = None;
    let mut is_held = false;
    loop {
        let next = Instant::now() + FRAME;
        let update = screen.next()?;
        let mut output = String::new();
        if is_dark != Some(update.is_dark) {
            is_dark = Some(update.is_dark);
            output += &last_row(window, update.is_dark);
        }
        view.apply(update);
        Terminal::write(&(output + &view.draw()))?;

        while event::poll(next.saturating_duration_since(Instant::now()))? {
            match event::read()? {
                Event::Key(key) if key.kind == KeyEventKind::Press => {
                    let is_stop =
                        key.code == KeyCode::Char('c') && key.modifiers.contains(KeyModifiers::CONTROL);
                    if is_stop || matches!(key.code, KeyCode::Char('q' | 'Q') | KeyCode::Esc) {
                        return Ok(());
                    }
                }
                Event::Mouse(mouse) => screen.touch(&view, mouse, &mut is_held)?,
                Event::Resize(..) => {
                    window = Terminal::size()?;
                    view = view.resized(terminal.cell, room(window));
                    is_dark = None;
                    Terminal::write("\x1b[0m\x1b[2J")?;
                }
                _ => {}
            }
        }
    }
}

fn room(window: Size) -> Size {
    Size { height: window.height.saturating_sub(FREE_ROWS).max(1), ..window }
}

/// How to leave and, if the screen is off, how to turn it on.
fn last_row(window: Size, is_dark: bool) -> String {
    let text = tr(if is_dark { "mirror dark" } else { "mirror" });
    let left = window.width.saturating_sub(Line::raw(text).width()) / 2;
    format!("\x1b[{};1H\x1b[0m\x1b[2K\x1b[{}G\x1b[2m{text}\x1b[0m", window.height, left + 1)
}

impl Screen {
    fn connect() -> io::Result<Screen> {
        let nobody = |_| io::Error::new(io::ErrorKind::NotFound, tr("nothing to mirror"));
        let stream = UnixStream::connect(channel::path()?).map_err(nobody)?;
        let mut stream = BufReader::new(stream);
        let size = read_size(&mut stream)?;
        Ok(Screen { stream, size })
    }

    fn next(&mut self) -> io::Result<Update> {
        let closed = |_| io::Error::new(io::ErrorKind::ConnectionAborted, tr("mirror closed"));
        Request::Next.write(self.stream.get_mut()).map_err(closed)?;
        read_update(self.size, &mut self.stream).map_err(closed)
    }

    /// is_held: whether the button is down since it was over the image.
    fn touch(&mut self, view: &View, mouse: MouseEvent, is_held: &mut bool) -> io::Result<()> {
        let is_drag = matches!(mouse.kind, MouseEventKind::Drag(_) | MouseEventKind::Up(_));
        if is_drag && !*is_held {
            return Ok(());
        }
        let Some(place) = view.pixel((mouse.column, mouse.row), is_drag) else { return Ok(()) };
        let Some(request) = channel::touch(mouse.kind, place) else { return Ok(()) };
        match mouse.kind {
            MouseEventKind::Down(_) => *is_held = true,
            MouseEventKind::Up(_) => *is_held = false,
            _ => {}
        }
        request.write(self.stream.get_mut())
    }
}
