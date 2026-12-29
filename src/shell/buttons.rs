//! The buttons on the side of the device, as in a phone: one turns the screen off and on and, if it is held,
//! asks whether to turn the device off; the others change the volume.
use super::{Level, Shell, View};
use crate::device::Power;
use crate::event::Button;
use crate::lang::tr;
use std::time::{Duration, Instant};

const HOLD_TO_ASK: Duration = Duration::from_millis(800);
const HOLD_TO_REPEAT: Duration = Duration::from_millis(450);
const REPEAT_EVERY: Duration = Duration::from_millis(120);
/// How long the volume is seen.
const VOLUME_TIME: Duration = Duration::from_secs(2);

#[derive(Default)]
pub struct Buttons {
    /// The one that is held, and when it does something else.
    held: Option<(Button, Instant)>,
    volume_until: Option<Instant>,
}

impl Shell {
    pub(super) fn press_button(&mut self, button: Button, is_down: bool) {
        match (button, is_down) {
            (Button::Power, true) if self.is_asleep() => self.wake(),
            (Button::Power, true) => self.hold(button, HOLD_TO_ASK),
            // not if it has already asked, or if it was for waking
            (Button::Power, false) if self.is_held(button) => self.turn_screen_off(),
            (Button::VolumeUp | Button::VolumeDown, true) => {
                // what is dimmed is being looked at
                if !self.is_asleep() {
                    self.wake();
                }
                self.hold(button, HOLD_TO_REPEAT);
                self.move_volume(button);
            }
            _ => {}
        }
        if !is_down {
            self.buttons.held = None;
        }
    }

    fn hold(&mut self, button: Button, time: Duration) {
        self.buttons.held = Some((button, Instant::now() + time));
    }

    fn is_held(&self, button: Button) -> bool {
        self.buttons.held.is_some_and(|(held, _)| held == button)
    }

    pub(super) fn button_acts_at(&self) -> Option<Instant> {
        self.buttons.held.map(|(_, at)| at)
    }

    /// True if something has changed.
    pub(super) fn attend_buttons(&mut self) -> bool {
        let is_volume_over = self.buttons.volume_until.is_some_and(|until| Instant::now() >= until);
        if is_volume_over {
            self.buttons.volume_until = None;
        }
        let Some((button, _)) = self.buttons.held.filter(|(_, at)| Instant::now() >= *at) else {
            return is_volume_over;
        };
        if button == Button::Power {
            self.buttons.held = None;
            self.wake();
            self.go(View::Power);
        } else {
            self.hold(button, REPEAT_EVERY);
            self.move_volume(button);
        }
        true
    }

    fn move_volume(&mut self, button: Button) {
        if self.level(Level::Volume).is_none() {
            // it may only be that it was not ready yet
            self.device.look();
            return self.say(tr("no sound").into());
        }
        self.step_level(Level::Volume, if button == Button::VolumeUp { 1 } else { -1 });
        self.buttons.volume_until = Some(Instant::now() + VOLUME_TIME);
    }

    /// Over everything else, for a moment.
    pub fn is_volume_seen(&self) -> bool {
        self.buttons.volume_until.is_some()
    }

    pub(super) fn turn_device(&mut self, power: Power) {
        self.say(tr(if power == Power::Off { "turning off" } else { "restarting" }).into());
        self.device.turn(power);
    }
}
