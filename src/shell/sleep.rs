//! The screen of a device goes off if nobody touches it, and comes back with a touch.
use super::Shell;
use crate::program::Program;
use ratatui::crossterm::event::{Event as Input, MouseEventKind};
use std::time::{Duration, Instant};

pub struct Sleep {
    is_asleep: bool,
    touched_at: Instant,
    /// The touch that wakes it does nothing else, until it is lifted.
    is_waking: bool,
}

impl Sleep {
    pub fn new() -> Sleep {
        Sleep { is_asleep: false, touched_at: Instant::now(), is_waking: false }
    }

    /// Whether this was only for waking.
    fn touch(&mut self, input: &Input) -> bool {
        self.touched_at = Instant::now();
        let is_mouse = matches!(input, Input::Mouse(_));
        if self.is_asleep {
            self.is_asleep = false;
            self.is_waking = is_mouse;
            return true;
        }
        let was_waking = self.is_waking && is_mouse;
        if matches!(input, Input::Mouse(mouse) if matches!(mouse.kind, MouseEventKind::Up(_))) {
            self.is_waking = false;
        }
        was_waking
    }
}

impl Shell {
    /// Whether this was only for waking the screen.
    pub(super) fn wake_with(&mut self, input: &Input) -> bool {
        let was_asleep = self.sleep.is_asleep;
        let is_only_waking = self.sleep.touch(input);
        if was_asleep {
            self.light();
        }
        is_only_waking
    }

    fn light(&mut self) {
        self.programs.iter_mut().for_each(Program::resume);
        self.device.light();
    }

    pub(super) fn is_asleep(&self) -> bool {
        self.sleep.is_asleep
    }

    /// There is something to see.
    pub(super) fn wake(&mut self) {
        self.sleep.touched_at = Instant::now();
        if std::mem::take(&mut self.sleep.is_asleep) {
            self.light();
        }
    }

    /// Only where the screen is ours.
    pub(super) fn sleep_if_alone(&mut self) {
        let Some(minutes) = self.settings.sleep_after.filter(|_| self.has_own_screen) else { return };
        let limit = Duration::from_secs(u64::from(minutes) * 60);
        if !self.sleep.is_asleep && self.sleep.touched_at.elapsed() >= limit {
            self.sleep.is_asleep = true;
            self.device.dark();
            self.programs.iter_mut().for_each(Program::pause);
        }
    }
}

#[test]
fn the_first_touch_only_wakes() {
    use ratatui::crossterm::event::{KeyModifiers, MouseButton, MouseEvent};
    let event = |kind| Input::Mouse(MouseEvent { kind, column: 0, row: 0, modifiers: KeyModifiers::NONE });
    let (down, up) = (MouseEventKind::Down(MouseButton::Left), MouseEventKind::Up(MouseButton::Left));
    let mut sleep = Sleep { is_asleep: true, ..Sleep::new() };
    assert_eq!([down, up, down, up].map(|kind| sleep.touch(&event(kind))), [true, true, false, false]);
}
