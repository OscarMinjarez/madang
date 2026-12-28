//! touch-shell notify: a notification from any program or script. It goes through the terminal, so
//! that it also arrives from another computer, by ssh.
use crate::lang::tr;
use std::io::{stdout, Write};
use std::process::ExitCode;

pub fn send(words: &[String]) -> ExitCode {
    let (title, text) = match words {
        [title, text @ ..] if !text.is_empty() => (clean(title), clean(&text.join(" "))),
        [text] => (String::new(), clean(text)),
        _ => {
            eprintln!("{}", tr("help"));
            return ExitCode::FAILURE;
        }
    };
    // the old consoles of Windows have to be told that this is not text
    #[cfg(windows)]
    let _ = ratatui::crossterm::ansi_support::supports_ansi();
    let mut output = stdout();
    let is_sent = write!(output, "\x1b]777;notify;{title};{text}\x1b\\").and_then(|()| output.flush());
    is_sent.map_or(ExitCode::FAILURE, |()| ExitCode::SUCCESS)
}

/// The ; separates the parts.
fn clean(text: &str) -> String {
    text.chars().filter(|c| !c.is_control()).map(|c| if c == ';' { ',' } else { c }).collect()
}
