//! The screen of a device without a desktop: it is drawn here, and the touches are read here.
mod buttons;
mod canvas;
mod console;
mod font;
mod framebuffer;
mod geometry;
mod input;
mod memory;
mod painter;
mod palette;
mod session;
mod shapes;
mod sheets;
mod stop;
mod touch;

use crate::config::{Settings, TextSize};
use crate::event::Event;
use crate::mirror::{self, Shared};
use crate::pictures::Gallery;
use crate::shell::{Host, Shell};
use crate::ui;
use console::Console;
use framebuffer::Framebuffer;
use painter::Painter;
use ratatui::crossterm::terminal::{disable_raw_mode, enable_raw_mode};
use ratatui::layout::{Position, Rect};
use ratatui::Terminal;
use std::io;
use std::sync::mpsc::SyncSender;
use std::sync::Arc;

pub use geometry::{Area, Geometry};
pub use painter::Glass;
pub use palette::blend;

/// One that nobody uses.
const CONSOLE: i32 = 8;

pub struct Screen {
    terminal: Terminal<Painter>,
    text: TextSize,
    /// Whether a real keyboard is read.
    has_keyboard: bool,
    /// For whoever looks at it from a terminal.
    shared: Arc<Shared>,
    _console: Console,
}

impl Screen {
    pub fn open(settings: &Settings, events: SyncSender<Event>) -> io::Result<Screen> {
        stop::listen();
        session::find();
        let framebuffer = Framebuffer::open(settings.rotation)?;
        let console = Console::open(CONSOLE)?;
        let shared = Arc::new(Shared::new(framebuffer.geometry));
        let painter = Painter::new(framebuffer, shared.clone(), settings.text);
        // without it there is still a screen
        if let Err(error) = mirror::open(shared.clone(), painter.glass(), events.clone()) {
            eprintln!("madang mirror: {error}");
        }
        buttons::listen(events.clone());
        touch::listen(painter.glass(), events);
        // without a terminal behind there are only touches
        let has_keyboard = enable_raw_mode().is_ok();
        let terminal = Terminal::new(painter)?;
        Ok(Screen { terminal, text: settings.text, has_keyboard, shared, _console: console })
    }
}

impl Screen {
    pub fn gallery(&self) -> Gallery {
        self.terminal.backend().gallery()
    }
}

impl Host for Screen {
    fn area(&self) -> io::Result<Rect> {
        Ok(Rect::from((Position::ORIGIN, self.terminal.size()?)))
    }

    fn draw(&mut self, shell: &mut Shell) -> io::Result<()> {
        if self.text != shell.settings.text {
            self.text = shell.settings.text;
            self.terminal.backend_mut().set_text_size(self.text);
        }
        let mut layers = vec![];
        self.terminal.draw(|frame| layers = ui::draw(frame, shell))?;
        self.terminal.backend_mut().show(layers);
        Ok(())
    }

    fn set_asleep(&mut self, is_asleep: bool) {
        self.shared.set_dark(is_asleep);
    }

    fn is_over(&self) -> bool {
        stop::is_asked()
    }
}

impl Drop for Screen {
    fn drop(&mut self) {
        if self.has_keyboard {
            let _ = disable_raw_mode();
        }
    }
}
