//! A program that is open, inside a terminal of its own.
mod images;
mod keys;
mod mouse;
#[cfg(target_os = "linux")]
mod pause;
mod replies;

use crate::catalog::App;
use crate::event::Event;
use crate::pictures::{self, decode, Gallery};
use images::{Part, Splitter};
use portable_pty::{native_pty_system, Child, CommandBuilder, MasterPty, PtySize};
use ratatui::crossterm::event::{KeyEvent, MouseEvent};
use ratatui::layout::Size;
pub use replies::Alert;
use replies::Replies;
use std::collections::HashSet;
use std::io::{Read, Write};
use std::num::NonZeroU16;
use std::sync::mpsc::{channel, Sender, SyncSender};
use std::thread;
use vt100::{MouseProtocolMode, Parser, Screen};

/// Lines that are kept above.
const SCROLLBACK: usize = 2000;

pub type Id = usize;
type Failure = Box<dyn std::error::Error + Send + Sync>;

pub struct Program {
    pub id: Id,
    pub app: App,
    parser: Parser<Replies>,
    keyboard: Sender<Vec<u8>>,
    /// Only empty while it is being closed.
    terminal: Option<Box<dyn MasterPty + Send>>,
    child: Box<dyn Child + Send + Sync>,
    size: Size,
    /// None where images cannot be shown.
    images: Option<Images>,
    is_paused: bool,
}

struct Images {
    gallery: Gallery,
    /// How large the program believes that a cell is: it only asks once.
    cell: pictures::Size,
    splitter: Splitter,
}

impl Program {
    pub fn open(
        id: Id,
        app: &App,
        size: Size,
        gallery: Option<Gallery>,
        events: SyncSender<Event>,
    ) -> Result<Program, Failure> {
        let size = at_least_one(size);
        let images = gallery.map(Images::new);
        let cell = images.as_ref().map(|images| images.cell);
        let pair = native_pty_system().openpty(pty_size(size, cell))?;
        let child = pair.slave.spawn_command(command(app))?;
        read_output(id, pair.master.try_clone_reader()?, events);
        let keyboard = write_input(pair.master.take_writer()?);
        let parser = Parser::new_with_callbacks(
            non_zero(size.height),
            non_zero(size.width),
            SCROLLBACK,
            Replies { cell, ..Replies::default() },
        );
        let terminal = Some(pair.master);
        Ok(Program {
            id,
            app: app.clone(),
            parser,
            keyboard,
            terminal,
            child,
            size,
            images,
            is_paused: false,
        })
    }

    /// The name that the program gives itself, if it does.
    pub fn title(&self) -> &str {
        &self.parser.callbacks().title
    }

    pub fn screen(&self) -> &Screen {
        self.parser.screen()
    }

    pub fn process(&mut self, output: &[u8]) {
        let parts = match &mut self.images {
            Some(images) => images.splitter.split(output),
            None => vec![Part::Text(output.to_vec())],
        };
        for part in parts {
            match part {
                Part::Text(text) => self.parser.process(&text),
                Part::Image(image) => self.place_image(&image),
            }
        }
        let replies = std::mem::take(&mut self.parser.callbacks_mut().pending);
        self.write(replies);
    }

    /// Where the cursor is, that ends on its last row.
    fn place_image(&mut self, data: &[u8]) {
        let (Some(images), Some(picture)) = (&self.images, decode(data)) else { return };
        let (_, column) = self.screen().cursor_position();
        let column = column.min(self.size.width - 1);
        let rows = images.gallery.add(&picture, images.cell, usize::from(self.size.width - column));
        let to_column = format!("\x1b[{}G", column + 1);
        let text = rows.join(&format!("\n{to_column}"));
        self.parser.process(format!("{to_column}{text}{to_column}").as_bytes());
    }

    /// The pieces of images that are still written, also above.
    pub fn add_pieces_in_use(&mut self, pieces: &mut HashSet<char>) {
        let before = self.screen().scrollback();
        let mut above = 0;
        loop {
            self.parser.screen_mut().set_scrollback(above);
            let is_beyond = self.screen().scrollback() < above;
            let places = (0..self.size.height).flat_map(|row| (0..self.size.width).map(move |x| (row, x)));
            let cells = places.filter_map(|(row, column)| self.parser.screen().cell(row, column));
            pieces.extend(cells.flat_map(|cell| cell.contents().chars()).filter(|&c| pictures::is_piece(c)));
            if is_beyond {
                break;
            }
            above += usize::from(self.size.height);
        }
        self.parser.screen_mut().set_scrollback(before);
    }

    /// What it wants the person to know, since the last time.
    pub fn take_alerts(&mut self) -> Vec<Alert> {
        std::mem::take(&mut self.parser.callbacks_mut().alerts)
    }

    /// Its code, if it has ended.
    pub fn exit_code(&mut self) -> Option<u32> {
        self.child.try_wait().ok().flatten().map(|status| status.exit_code())
    }

    pub fn resize(&mut self, size: Size) {
        let size = at_least_one(size);
        if size == self.size {
            return;
        }
        self.size = size;
        self.parser.set_size(non_zero(size.height), non_zero(size.width));
        if let Some(terminal) = &self.terminal {
            let _ = terminal.resize(pty_size(size, self.images.as_ref().map(|images| images.cell)));
        }
    }

    /// Nobody is looking. A command that is working goes on: only what fills the screen is just to be seen.
    pub fn pause(&mut self) {
        if !self.is_paused && self.screen().alternate_screen() {
            self.is_paused = true;
            #[cfg(target_os = "linux")]
            self.child.process_id().into_iter().for_each(pause::pause);
        }
    }

    pub fn resume(&mut self) {
        if std::mem::take(&mut self.is_paused) {
            #[cfg(target_os = "linux")]
            self.child.process_id().into_iter().for_each(pause::resume);
        }
    }

    pub fn press(&mut self, key: &KeyEvent) {
        let bytes = keys::encode(key, self.screen().application_cursor());
        if !bytes.is_empty() {
            self.parser.screen_mut().set_scrollback(0);
            self.write(bytes);
        }
    }

    pub fn paste(&mut self, text: &str) {
        let text = text.replace("\r\n", "\r").replace('\n', "\r");
        let has_marks = self.screen().bracketed_paste();
        // it could not be told apart from what is typed
        let text = text.replace('\x1b', "");
        self.write(if has_marks { format!("\x1b[200~{text}\x1b[201~") } else { text }.into_bytes());
    }

    /// Whether it wants to know where it is touched.
    pub fn has_mouse(&self) -> bool {
        self.screen().mouse_protocol_mode() != MouseProtocolMode::None
    }

    /// The place is relative to its own corner.
    pub fn touch(&mut self, event: &MouseEvent) {
        let screen = self.screen();
        let bytes = mouse::encode(event, screen.mouse_protocol_mode(), screen.mouse_protocol_encoding());
        self.write(bytes);
    }

    /// Up is positive. What has its own pages gets the arrows.
    pub fn scroll(&mut self, rows: i32) {
        if self.screen().alternate_screen() {
            let arrow = if rows > 0 { "\x1b[A" } else { "\x1b[B" };
            self.write(arrow.repeat(rows.unsigned_abs() as usize).into_bytes());
        } else {
            let above = self.screen().scrollback().saturating_add_signed(rows as isize);
            self.parser.screen_mut().set_scrollback(above);
        }
    }

    fn write(&self, bytes: Vec<u8>) {
        if !bytes.is_empty() {
            let _ = self.keyboard.send(bytes);
        }
    }
}

impl Images {
    fn new(gallery: Gallery) -> Images {
        Images { cell: gallery.cell(), gallery, splitter: Splitter::default() }
    }
}

impl Drop for Program {
    fn drop(&mut self) {
        self.resume();
        let _ = self.child.kill();
        let terminal = self.terminal.take();
        // Windows waits here until its last output has been read
        thread::spawn(move || drop(terminal));
    }
}

fn command(app: &App) -> CommandBuilder {
    let mut command = CommandBuilder::new(&app.program);
    command.args(&app.args);
    command.env("TERM", "xterm-256color");
    command.env("COLORTERM", "truecolor");
    command.env("TERM_PROGRAM", "touch-shell");
    if let Some(home) = std::env::home_dir() {
        command.cwd(home);
    }
    command
}

fn read_output(id: Id, mut output: Box<dyn Read + Send>, events: SyncSender<Event>) {
    thread::spawn(move || {
        let mut buffer = [0; 8192];
        while let Ok(count @ 1..) = output.read(&mut buffer) {
            if events.send(Event::Output(id, buffer[..count].to_vec())).is_err() {
                break;
            }
        }
    });
}

/// Apart, because a program that does not read would stop everything.
fn write_input(mut input: Box<dyn Write + Send>) -> Sender<Vec<u8>> {
    let (keyboard, pending) = channel::<Vec<u8>>();
    thread::spawn(move || {
        for bytes in pending {
            if input.write_all(&bytes).and_then(|()| input.flush()).is_err() {
                break;
            }
        }
    });
    keyboard
}

fn at_least_one(size: Size) -> Size {
    Size::new(size.width.max(1), size.height.max(1))
}

fn non_zero(value: u16) -> NonZeroU16 {
    NonZeroU16::new(value).unwrap_or(NonZeroU16::MIN)
}

/// In pixels it is 0 if nobody knows.
fn pty_size(size: Size, cell: Option<pictures::Size>) -> PtySize {
    let cell = cell.unwrap_or(pictures::Size { width: 0, height: 0 });
    PtySize {
        rows: size.height,
        cols: size.width,
        pixel_width: size.width.saturating_mul(cell.width as u16),
        pixel_height: size.height.saturating_mul(cell.height as u16),
    }
}
