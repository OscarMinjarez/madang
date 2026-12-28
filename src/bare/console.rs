//! A virtual console of Linux, so that its text does not cover the drawing.
use std::fs::{File, OpenOptions};
use std::io;
use std::os::{fd::AsRawFd, unix::fs::OpenOptionsExt};
use std::thread;
use std::time::Duration;

const VT_GETSTATE: u32 = 0x5603;
const VT_ACTIVATE: u32 = 0x5606;
const KDSETMODE: u32 = 0x4B3A;
const KD_TEXT: i32 = 0;
const KD_GRAPHICS: i32 = 1;

/// Another program may be leaving its own at the same time, and would take it away.
const TRIES: usize = 40;
const TRY_AGAIN: Duration = Duration::from_millis(50);

/// Dropping it goes back to the previous one.
pub struct Console {
    terminal: File,
    previous: i32,
}

impl Console {
    pub fn open(number: i32) -> io::Result<Console> {
        let path = format!("/dev/tty{number}");
        let terminal = OpenOptions::new()
            .read(true)
            .write(true)
            .custom_flags(libc::O_NOCTTY)
            .open(&path)
            .map_err(|error| io::Error::new(error.kind(), format!("{path}: {error}")))?;
        let active = active(&terminal);
        let previous = if active == 0 || active == number { 1 } else { active };
        let console = Console { terminal, previous };
        console.show(number);
        console.request(KDSETMODE, KD_GRAPHICS);
        Ok(console)
    }

    /// Waiting for it with the kernel could last forever.
    fn show(&self, number: i32) {
        for _ in 0..TRIES {
            self.request(VT_ACTIVATE, number);
            thread::sleep(TRY_AGAIN);
            if active(&self.terminal) == number {
                return;
            }
        }
    }

    fn request(&self, what: u32, value: i32) {
        // SAFETY: these three take a number, not a pointer
        unsafe { libc::ioctl(self.terminal.as_raw_fd(), what as _, value) };
    }
}

fn active(terminal: &File) -> i32 {
    let mut state = [0u16; 3];
    // SAFETY: vt_stat is three numbers of 16 bits
    unsafe { libc::ioctl(terminal.as_raw_fd(), VT_GETSTATE as _, state.as_mut_ptr()) };
    i32::from(state[0])
}

impl Drop for Console {
    fn drop(&mut self) {
        self.request(KDSETMODE, KD_TEXT);
        self.request(VT_ACTIVATE, self.previous);
    }
}
