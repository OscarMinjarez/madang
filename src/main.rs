//! A touch environment for any device that has a terminal: programs that are opened, changed and
//! closed with a finger, the mouse or the keyboard.
#[cfg(target_os = "linux")]
mod bare;
mod catalog;
mod config;
mod device;
mod event;
mod host;
mod keyboard;
mod lang;
#[cfg(target_os = "linux")]
mod mirror;
mod notify;
mod pictures;
mod program;
mod radio;
mod shell;
mod ui;

use lang::tr;
use std::process::ExitCode;

fn main() -> ExitCode {
    lang::choose(config::Settings::load().language);
    match std::env::args().nth(1).as_deref() {
        None => finish(shell::run_in_terminal()),
        Some("screen") => finish(shell::run_on_screen()),
        Some("mirror") => finish(watch()),
        Some("version" | "--version" | "-V") => {
            println!("madang {}", env!("CARGO_PKG_VERSION"));
            ExitCode::SUCCESS
        }
        Some("notify") => notify::send(&std::env::args().skip(2).collect::<Vec<_>>()),
        Some(_) => {
            println!("{}", tr("help"));
            ExitCode::SUCCESS
        }
    }
}

#[cfg(target_os = "linux")]
fn watch() -> std::io::Result<()> {
    mirror::watch()
}

#[cfg(not(target_os = "linux"))]
fn watch() -> std::io::Result<()> {
    Err(std::io::Error::new(std::io::ErrorKind::Unsupported, tr("no screen")))
}

fn finish(result: std::io::Result<()>) -> ExitCode {
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("madang: {error}");
            ExitCode::FAILURE
        }
    }
}
