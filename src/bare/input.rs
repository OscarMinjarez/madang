//! What the system says of each touch and of each key, as it comes from the device.
use std::fs::{self, File};
use std::io::Read;
use std::os::fd::AsRawFd;
use std::path::PathBuf;

pub const EV_SYN: u16 = 0;
pub const EV_KEY: u16 = 1;
pub const EV_ABS: u16 = 3;

const EVENT_SIZE: usize = size_of::<libc::input_event>();
const READ: u32 = 2 << 30;

#[derive(Clone, Copy, Debug)]
pub struct RawEvent {
    pub kind: u16,
    pub code: u16,
    pub value: i32,
}

/// All those that there are now.
pub fn paths() -> Vec<PathBuf> {
    let entries = fs::read_dir("/dev/input").into_iter().flatten().flatten();
    let events = entries.filter(|entry| entry.file_name().as_encoded_bytes().starts_with(b"event"));
    events.map(|entry| entry.path()).collect()
}

/// Asks the device for something that fills these bytes. True if it has answered.
pub fn ask(file: &File, number: u8, answer: &mut [u8]) -> bool {
    let request = READ | (answer.len() as u32) << 16 | u32::from(b'E') << 8 | u32::from(number);
    // SAFETY: the request says how many bytes there are
    unsafe { libc::ioctl(file.as_raw_fd(), request as _, answer.as_mut_ptr()) >= 0 }
}

/// Until the device disappears, or until this returns None.
pub fn read(mut file: &File, mut take: impl FnMut(RawEvent) -> Option<()>) -> Option<()> {
    let mut buffer = [0u8; EVENT_SIZE * 64];
    while let Ok(count @ 1..) = file.read(&mut buffer) {
        for event in buffer[..count].as_chunks::<EVENT_SIZE>().0 {
            take(RawEvent::from(event))?;
        }
    }
    Some(())
}

impl From<&[u8; EVENT_SIZE]> for RawEvent {
    /// After the time: kind, code and value.
    fn from(bytes: &[u8; EVENT_SIZE]) -> RawEvent {
        let [.., a, b, c, d, e, f, g, h] = *bytes;
        RawEvent {
            kind: u16::from_ne_bytes([a, b]),
            code: u16::from_ne_bytes([c, d]),
            value: i32::from_ne_bytes([e, f, g, h]),
        }
    }
}
