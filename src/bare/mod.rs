//! The screen of a device without a desktop: it is drawn here, and the touches are read here.
mod canvas;
mod console;
mod font;
mod framebuffer;
mod painter;
mod palette;
mod shapes;
mod sheets;
mod stop;
mod touch;

use crate::config::{Settings, TextSize};
use crate::event::Event;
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

/// One that nobody uses.
const CONSOLE: i32 = 8;

pub struct Screen {
    terminal: Terminal<Painter>,
    text: TextSize,
    /// Whether a real keyboard is read.
    has_keyboard: bool,
    _console: Console,
}

impl Screen {
    pub fn open(settings: &Settings, events: SyncSender<Event>) -> io::Result<Screen> {
        stop::listen();
        let framebuffer = Framebuffer::open(settings.rotation)?;
        let console = Console::open(CONSOLE)?;
        let painter = Painter::new(framebuffer, settings.text);
        touch::listen(painter.glass(), events);
        // without a terminal behind there are only touches
        let has_keyboard = enable_raw_mode().is_ok();
        Ok(Screen { terminal: Terminal::new(painter)?, text: settings.text, has_keyboard, _console: console })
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
        self.terminal.backend_mut().show_layers(layers)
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
