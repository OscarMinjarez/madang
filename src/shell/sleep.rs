//! The screen of a device goes off if nobody touches it, or only gets dimmer if what it shows is made for
//! being looked at. It comes back with a touch.
use super::Shell;
use crate::program::Program;
use ratatui::crossterm::event::{Event as Input, MouseEventKind};
use std::time::{Duration, Instant};

#[derive(Clone, Copy, PartialEq, Debug)]
enum Light {
    Full,
    Dim,
    Off,
}

pub struct Sleep {
    light: Light,
    touched_at: Instant,
    /// The touch that wakes it does nothing else, until it is lifted.
    is_waking: bool,
}

impl Sleep {
    pub fn new() -> Sleep {
        Sleep { light: Light::Full, touched_at: Instant::now(), is_waking: false }
    }

    /// Whether this was only for waking.
    fn touch(&mut self, input: &Input) -> bool {
        self.touched_at = Instant::now();
        let is_mouse = matches!(input, Input::Mouse(_));
        // what is dimmed can be seen, and therefore also touched
        if std::mem::replace(&mut self.light, Light::Full) == Light::Off {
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
        let light = self.sleep.light;
        let is_only_waking = self.sleep.touch(input);
        self.light_after(light);
        is_only_waking
    }

    /// light: the one until now.
    fn light_after(&mut self, light: Light) {
        if light == Light::Off {
            self.programs.iter_mut().for_each(Program::resume);
        }
        if light != Light::Full {
            self.device.light();
        }
    }

    pub fn is_asleep(&self) -> bool {
        self.sleep.light == Light::Off
    }

    /// There is something to see.
    pub(super) fn wake(&mut self) {
        self.sleep.touched_at = Instant::now();
        let light = std::mem::replace(&mut self.sleep.light, Light::Full);
        self.light_after(light);
    }

    /// Only where the screen is ours.
    pub(super) fn sleep_if_alone(&mut self) {
        let Some(minutes) = self.settings.sleep_after.filter(|_| self.has_own_screen) else { return };
        let limit = Duration::from_secs(u64::from(minutes) * 60);
        if self.sleep.touched_at.elapsed() >= limit {
            self.rest();
        }
    }

    /// Also when it was already dimmer, and what was seen has ended.
    fn rest(&mut self) {
        let is_always_seen = self.current().is_some_and(|program| program.app.is_always_seen);
        let light = if is_always_seen { Light::Dim } else { Light::Off };
        if self.sleep.light != Light::Off && self.sleep.light != light {
            self.lower(light);
        }
    }

    /// Whatever is on it.
    pub(super) fn turn_screen_off(&mut self) {
        self.lower(Light::Off);
    }

    fn lower(&mut self, light: Light) {
        self.sleep.light = light;
        if light == Light::Dim {
            self.device.dim();
        } else {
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
    let mut sleep = Sleep { light: Light::Off, ..Sleep::new() };
    assert_eq!([down, up, down, up].map(|kind| sleep.touch(&event(kind))), [true, true, false, false]);

    let mut sleep = Sleep { light: Light::Dim, ..Sleep::new() };
    assert!(!sleep.touch(&event(down)) && sleep.light == Light::Full);
}
