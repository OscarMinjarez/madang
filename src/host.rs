//! The terminal in which all of this is seen. It is left as it was, also after an error.
use crate::shell::{Host, Shell};
use crate::ui;
use ratatui::crossterm::event::{
    DisableBracketedPaste, DisableMouseCapture, EnableBracketedPaste, EnableMouseCapture,
};
use ratatui::crossterm::execute;
use ratatui::layout::{Position, Rect};
use ratatui::DefaultTerminal;
use std::io::{self, stdout};

pub struct HostTerminal {
    terminal: DefaultTerminal,
}

impl HostTerminal {
    pub fn open() -> io::Result<HostTerminal> {
        let terminal = ratatui::try_init()?;
        let host = HostTerminal { terminal };
        execute!(stdout(), EnableMouseCapture)?;
        // the old consoles of Windows do not have it
        let _ = execute!(stdout(), EnableBracketedPaste);
        Ok(host)
    }
}

impl Host for HostTerminal {
    fn area(&self) -> io::Result<Rect> {
        Ok(Rect::from((Position::ORIGIN, self.terminal.size()?)))
    }

    fn draw(&mut self, shell: &mut Shell) -> io::Result<()> {
        self.terminal.draw(|frame| {
            let layers = ui::draw(frame, shell);
            layers.iter().for_each(|layer| layer.merge(frame.buffer_mut()));
        })?;
        Ok(())
    }
}

impl Drop for HostTerminal {
    fn drop(&mut self) {
        let _ = execute!(stdout(), DisableBracketedPaste);
        let _ = execute!(stdout(), DisableMouseCapture);
        ratatui::restore();
    }
}
