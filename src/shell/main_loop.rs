//! Waits for something to happen, and draws it.
use super::Shell;
use crate::catalog;
use crate::config::Settings;
use crate::device::Device;
use crate::event::{listen_to_person, queue, Event};
use crate::host::HostTerminal;
use ratatui::layout::Rect;
use std::io;
use std::sync::mpsc::{Receiver, RecvTimeoutError, SyncSender};
use std::time::{Duration, Instant};

/// How often it is seen whether a program has ended.
const TIDY_EVERY: Duration = Duration::from_millis(200);
/// What arrives together is drawn together.
const FRAME: Duration = Duration::from_millis(16);

/// Where the environment is seen: inside a terminal, or on a screen of its own.
pub trait Host {
    fn area(&self) -> io::Result<Rect>;

    fn draw(&mut self, shell: &mut Shell) -> io::Result<()>;

    /// Whether the screen is off.
    fn set_asleep(&mut self, _is_asleep: bool) {}

    /// Whether the system wants this to end.
    fn is_over(&self) -> bool {
        false
    }
}

pub fn run_in_terminal() -> io::Result<()> {
    let mut host = HostTerminal::open()?;
    let (sender, events) = queue();
    let mut shell = open_shell(&host, Settings::load(), sender)?;
    run(&mut host, &mut shell, &events)
}

#[cfg(target_os = "linux")]
pub fn run_on_screen() -> io::Result<()> {
    let settings = Settings::load();
    let (sender, events) = queue();
    let mut host = crate::bare::Screen::open(&settings, sender.clone())?;
    let mut shell = open_shell(&host, settings, sender)?;
    shell.take_screen(host.gallery());
    run(&mut host, &mut shell, &events)
}

#[cfg(not(target_os = "linux"))]
pub fn run_on_screen() -> io::Result<()> {
    Err(io::Error::new(io::ErrorKind::Unsupported, crate::lang::tr("no screen")))
}

fn open_shell(host: &impl Host, settings: Settings, sender: SyncSender<Event>) -> io::Result<Shell> {
    listen_to_person(sender.clone());
    let device = Device::start(sender.clone());
    Ok(Shell::new(catalog::installed(), settings, host.area()?, sender, device))
}

fn run(host: &mut impl Host, shell: &mut Shell, events: &Receiver<Event>) -> io::Result<()> {
    let mut has_changed = true;
    let mut drawn_at = Instant::now();
    while !shell.is_over && !host.is_over() {
        host.set_asleep(shell.is_asleep());
        // nobody sees it while it is off
        if has_changed && !shell.is_asleep() {
            drawn_at = Instant::now();
            host.draw(shell)?;
        }
        has_changed = match events.recv_timeout(until_next(shell, drawn_at)) {
            Ok(event) => {
                shell.handle(event);
                handle_the_rest(shell, events, drawn_at);
                true
            }
            Err(RecvTimeoutError::Timeout) => false,
            Err(RecvTimeoutError::Disconnected) => break,
        };
        has_changed |= shell.repeat_key();
        has_changed |= shell.attend_buttons();
        has_changed |= shell.tidy();
        has_changed |= shell.move_curtains();
        has_changed |= shell.move_scroll();
    }
    Ok(())
}

fn handle_the_rest(shell: &mut Shell, events: &Receiver<Event>, drawn_at: Instant) {
    let now = Instant::now();
    // a finger is not made to wait: the time of a frame is already gone
    let until = if shell.is_touched() { drawn_at + FRAME } else { now + FRAME };
    // a program that does not stop writing cannot leave the screen as it was
    while now.elapsed() < FRAME {
        let left = until.saturating_duration_since(Instant::now());
        let Ok(event) = events.recv_timeout(left) else { return };
        shell.handle(event);
    }
}

/// Sooner if a key or a button is being held.
fn until_next(shell: &Shell, drawn_at: Instant) -> Duration {
    if shell.curtains.is_moving() || shell.scroll.is_moving() {
        return FRAME.saturating_sub(drawn_at.elapsed());
    }
    let next = shell.repeats_at().into_iter().chain(shell.button_acts_at()).min();
    next.map_or(TIDY_EVERY, |at| at.saturating_duration_since(Instant::now()).min(TIDY_EVERY))
}
