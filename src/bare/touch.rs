//! The touch screen, turned into what a mouse would do.
use super::framebuffer::GLASS_SIZE;
use super::painter::Glass;
use crate::event::Event;
use ratatui::crossterm::event::{Event as Input, KeyModifiers, MouseButton, MouseEvent, MouseEventKind};
use std::fs::{self, File};
use std::io::Read;
use std::os::fd::AsRawFd;
use std::path::Path;
use std::sync::mpsc::SyncSender;
use std::thread;
use std::time::Duration;

const EVIOCGPROP: u32 = 0x8004_4509;
const EVIOCGABS: u32 = 0x8018_4540;
/// The bit of a device that is a screen, and not a pad.
const PROP_DIRECT: u8 = 1 << 1;

const EV_SYN: u16 = 0;
const EV_KEY: u16 = 1;
const EV_ABS: u16 = 3;
const SYN_REPORT: u16 = 0;
const BTN_TOUCH: u16 = 0x14a;
const ABS_X: u16 = 0;
const ABS_Y: u16 = 1;

const EVENT_SIZE: usize = size_of::<libc::input_event>();
/// Some disappear for a moment, or are not ready when the device starts.
const LOOK_AGAIN: Duration = Duration::from_secs(2);

/// The least and the most that an axis can be.
type Range = (i64, i64);

struct TouchScreen {
    file: File,
    range_x: Range,
    range_y: Range,
    /// Where the last finger was: the system does not repeat what does not change.
    last: (i64, i64),
}

/// What the finger is doing.
#[derive(Default)]
struct Finger {
    x: i64,
    y: i64,
    is_down: bool,
    /// Where it was, since it touched.
    place: Option<(u16, u16)>,
}

pub fn listen(glass: Glass, events: SyncSender<Event>) {
    thread::spawn(move || loop {
        if let Some(screen) = TouchScreen::find() {
            if screen.read(&glass, &events).is_none() {
                return;
            }
        }
        thread::sleep(LOOK_AGAIN);
    });
}

impl TouchScreen {
    /// The first one there is.
    fn find() -> Option<TouchScreen> {
        let entries = fs::read_dir("/dev/input").ok()?.flatten();
        let mut events = entries.filter(|entry| entry.file_name().as_encoded_bytes().starts_with(b"event"));
        events.find_map(|entry| TouchScreen::open(&entry.path()))
    }

    fn open(path: &Path) -> Option<TouchScreen> {
        let file = File::open(path).ok()?;
        let mut properties = [0u8; 4];
        // SAFETY: the request says that it writes 4 bytes
        unsafe { libc::ioctl(file.as_raw_fd(), EVIOCGPROP as _, properties.as_mut_ptr()) };
        if properties[0] & PROP_DIRECT == 0 {
            return None;
        }
        let ((x, range_x), (y, range_y)) = (read_axis(&file, ABS_X)?, read_axis(&file, ABS_Y)?);
        Some(TouchScreen { file, range_x, range_y, last: (x, y) })
    }

    /// Until the device disappears. None if nobody listens any more.
    fn read(&self, glass: &Glass, events: &SyncSender<Event>) -> Option<()> {
        let mut finger = Finger { x: self.last.0, y: self.last.1, ..Finger::default() };
        let mut buffer = [0u8; EVENT_SIZE * 64];
        while let Ok(count @ 1..) = (&self.file).read(&mut buffer) {
            for event in buffer[..count].as_chunks::<EVENT_SIZE>().0 {
                if self.take(&mut finger, event) {
                    let place =
                        glass.cell(fraction(finger.x, self.range_x), fraction(finger.y, self.range_y));
                    if let Some(mouse) = finger.report(place) {
                        events.send(Event::Input(Input::Mouse(mouse))).ok()?;
                    }
                }
            }
        }
        // it is gone: nothing is touched
        if let Some(mouse) = finger.lift() {
            events.send(Event::Input(Input::Mouse(mouse))).ok()?;
        }
        Some(())
    }

    /// Each touch comes in pieces. True when it is complete.
    fn take(&self, finger: &mut Finger, event: &[u8; EVENT_SIZE]) -> bool {
        // after the time: kind, code and value
        let [.., a, b, c, d, e, f, g, h] = *event;
        let (kind, code) = (u16::from_ne_bytes([a, b]), u16::from_ne_bytes([c, d]));
        let value = i64::from(i32::from_ne_bytes([e, f, g, h]));
        match (kind, code) {
            (EV_ABS, ABS_X) => finger.x = value,
            (EV_ABS, ABS_Y) => finger.y = value,
            (EV_KEY, BTN_TOUCH) => finger.is_down = value != 0,
            _ => {}
        }
        (kind, code) == (EV_SYN, SYN_REPORT)
    }
}

impl Finger {
    /// None if it is still in the same cell.
    fn report(&mut self, place: (u16, u16)) -> Option<MouseEvent> {
        if !self.is_down {
            return self.lift();
        }
        match self.place.replace(place) {
            None => Some(mouse(MouseEventKind::Down(MouseButton::Left), place)),
            Some(before) if before != place => Some(mouse(MouseEventKind::Drag(MouseButton::Left), place)),
            Some(_) => None,
        }
    }

    fn lift(&mut self) -> Option<MouseEvent> {
        self.place.take().map(|place| mouse(MouseEventKind::Up(MouseButton::Left), place))
    }
}

fn mouse(kind: MouseEventKind, (column, row): (u16, u16)) -> MouseEvent {
    MouseEvent { kind, column, row, modifiers: KeyModifiers::NONE }
}

/// Where it is now, and its range.
fn read_axis(file: &File, axis: u16) -> Option<(i64, Range)> {
    let mut info = [0i32; 6]; // value, minimum, maximum...
                              // SAFETY: input_absinfo is six numbers of 32 bits
    let result =
        unsafe { libc::ioctl(file.as_raw_fd(), (EVIOCGABS + u32::from(axis)) as _, info.as_mut_ptr()) };
    let [value, min, max, ..] = info.map(i64::from);
    (result == 0 && max > min).then_some((value, (min, max)))
}

/// Position in the glass, whatever its units are.
fn fraction(value: i64, (min, max): Range) -> i64 {
    (value - min).clamp(0, max - min) * GLASS_SIZE / (max - min + 1)
}

#[test]
fn a_finger() {
    let mut finger = Finger { is_down: true, ..Finger::default() };
    let kinds: Vec<_> = [(1, 1), (1, 1), (2, 1)]
        .into_iter()
        .filter_map(|place| finger.report(place))
        .map(|m| m.kind)
        .collect();
    let left = MouseButton::Left;
    assert_eq!(kinds, [MouseEventKind::Down(left), MouseEventKind::Drag(left)]);
    finger.is_down = false;
    let up = finger.report((9, 9)).unwrap();
    assert_eq!((up.kind, up.column, up.row), (MouseEventKind::Up(left), 2, 1));
    assert!(finger.report((9, 9)).is_none());
}
